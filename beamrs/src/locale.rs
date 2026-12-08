#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Fr,
    Es,
    Ru,
}

impl Locale {
    pub const SUPPORTED: [Self; 4] = [Self::En, Self::Fr, Self::Es, Self::Ru];

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Ru => "Русский",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Ru => "ru",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::SUPPORTED.into_iter().find(|lang| lang.code() == code)
    }
}

pub fn current_locale() -> Locale {
    #[cfg(feature = "ssr")]
    if let Some(parts) = leptos::prelude::use_context::<axum::http::request::Parts>() {
        return request_locale(&parts.headers);
    }
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    if let Some(lang) = leptos::prelude::document()
        .document_element()
        .and_then(|html| html.get_attribute("lang"))
        .and_then(|code| Locale::from_code(&code))
    {
        return lang;
    }
    Locale::En
}

#[cfg(feature = "ssr")]
pub(crate) const LOCALE_COOKIE: &str = "beamrs_lang";

#[cfg(feature = "ssr")]
fn request_locale(headers: &axum::http::HeaderMap) -> Locale {
    use axum::http::header::{ACCEPT_LANGUAGE, COOKIE};

    for cookie in headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
    {
        if let Some((LOCALE_COOKIE, code)) = cookie.trim().split_once('=') {
            if let Some(locale) = Locale::from_code(code) {
                return locale;
            }
        }
    }

    // Explicit language ranges override wildcard ranges, even when explicitly refused (q=0).
    let mut preferences = [None; Locale::SUPPORTED.len()];
    let mut wildcard = None;
    for (index, item) in headers
        .get_all(ACCEPT_LANGUAGE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(','))
        .enumerate()
    {
        let (range, weight) = match item.split_once(';') {
            None => (item.trim(), 1000),
            Some((range, parameter)) => match quality(parameter) {
                Some(weight) => (range.trim(), weight),
                None => continue,
            },
        };
        let slot = if range == "*" {
            &mut wildcard
        } else {
            let mut subtags = range.split('-');
            let primary = subtags.next().unwrap_or_default();
            let Some(i) = Locale::SUPPORTED
                .iter()
                .position(|lang| primary.eq_ignore_ascii_case(lang.code()))
            else {
                continue;
            };
            if !subtags
                .all(|s| (1..=8).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphanumeric()))
            {
                continue;
            }
            &mut preferences[i]
        };

        // Prefer each locale's exact range over regional fallbacks.
        let exact = range != "*" && !range.contains('-');
        let rank = (exact, weight, std::cmp::Reverse(index));
        *slot = Some(slot.map_or(rank, |previous| rank.max(previous)));
    }

    Locale::SUPPORTED
        .into_iter()
        .zip(preferences)
        .rev() // For a wildcard tie, prefer the first supported locale (English).
        .filter_map(|(lang, rank)| {
            rank.or(wildcard)
                .map(|(_, weight, order)| (lang, (weight, order)))
        })
        .filter(|(_, (weight, _))| *weight > 0)
        .max_by_key(|(_, rank)| *rank)
        .map_or(Locale::En, |(lang, _)| lang)
}

#[cfg(feature = "ssr")]
fn quality(parameter: &str) -> Option<u16> {
    let (name, value) = parameter.trim().split_once('=')?;
    if !name.trim().eq_ignore_ascii_case("q") {
        return None;
    }
    let value = value.trim();
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > 3 || !fraction.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    match whole {
        "0" => Some(
            fraction
                .bytes()
                .zip([100, 10, 1])
                .map(|(c, place)| u16::from(c - b'0') * place)
                .sum(),
        ),
        "1" if fraction.bytes().all(|c| c == b'0') => Some(1000),
        _ => None,
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use axum::http::{
        header::{ACCEPT_LANGUAGE, COOKIE},
        HeaderMap, HeaderValue,
    };

    #[test]
    fn negotiates_supported_languages_across_headers_in_preference_order() {
        for (first, second, expected) in [
            ("de, ru;q=0.5", "ES-mx;q=0.9, fr;q=0.9", Locale::Es),
            ("de, ru;q=0", "FR-ca, es;q=bad", Locale::Fr),
            ("en;q=0, *;q=0.4", "es;q=0.3", Locale::Fr),
            ("de, es;q=1.5", "fr;q=0, ru;q=0", Locale::En),
        ] {
            let mut headers = HeaderMap::new();
            headers.append(ACCEPT_LANGUAGE, HeaderValue::from_static(first));
            headers.append(ACCEPT_LANGUAGE, HeaderValue::from_static(second));
            assert_eq!(request_locale(&headers), expected);
        }
    }

    #[test]
    fn only_a_valid_locale_cookie_overrides_the_browser() {
        let mut headers = HeaderMap::new();
        assert_eq!(request_locale(&headers), Locale::En);
        headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("es"));
        headers.append(COOKIE, HeaderValue::from_static("beamrs_lang=de"));
        assert_eq!(request_locale(&headers), Locale::Es);
        headers.append(COOKIE, HeaderValue::from_static("user=me; beamrs_lang=ru"));
        assert_eq!(request_locale(&headers), Locale::Ru);
    }
}
