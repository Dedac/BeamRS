#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
use serde::{de::DeserializeOwned, Serialize};

use crate::domain::{FeedPage, Frequency, PrismResult, Ray, User};
#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
use crate::domain::{FrequencyInput, PrismInput, RayInput, UsernameInput, DEFAULT_FEED_PAGE_SIZE};

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
const STORAGE_KEY: &str = "beamrs.identity";

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
fn messages() -> &'static crate::messages::ClientMessages {
    crate::locale::current_locale().client_messages()
}

#[cfg(any(all(feature = "hydrate", target_arch = "wasm32"), test))]
#[derive(Debug, serde::Deserialize)]
struct ErrorBody {
    error: String,
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
async fn parse_response<T: DeserializeOwned>(
    response: gloo_net::http::Response,
) -> Result<T, String> {
    let locale = crate::locale::current_locale();
    let m = locale.client_messages();
    if response.ok() {
        return response
            .json::<T>()
            .await
            .map_err(|error| format!("{}: {error}", m.invalid_response));
    }

    let status = response.status();
    let message = response
        .json::<ErrorBody>()
        .await
        .map(|body| crate::messages::api_error(locale, body.error))
        .unwrap_or_else(|_| format!("{} {status}", m.failed_status));
    Err(message)
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
async fn get<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let response = gloo_net::http::Request::get(path)
        .send()
        .await
        .map_err(|error| format!("{}: {error}", messages().network_failed))?;
    parse_response(response).await
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
fn feed_path(path: String, cursor: Option<String>) -> String {
    let cursor = cursor
        .map(|cursor| format!("&cursor={}", js_sys::encode_uri_component(&cursor)))
        .unwrap_or_default();
    format!("{path}?limit={DEFAULT_FEED_PAGE_SIZE}{cursor}")
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
async fn send<B: Serialize + ?Sized, T: DeserializeOwned>(
    method: &str,
    path: &str,
    body: &B,
) -> Result<T, String> {
    let request = match method {
        "POST" => gloo_net::http::Request::post(path),
        "PATCH" => gloo_net::http::Request::patch(path),
        _ => return Err(format!("{}: {method}", messages().unsupported_method)),
    };
    let response = request
        .json(body)
        .map_err(|error| format!("{}: {error}", messages().encode_request))?
        .send()
        .await
        .map_err(|error| format!("{}: {error}", messages().network_failed))?;
    parse_response(response).await
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
async fn delete<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let response = gloo_net::http::Request::delete(path)
        .send()
        .await
        .map_err(|error| format!("{}: {error}", messages().network_failed))?;
    parse_response(response).await
}

#[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
async fn unavailable<T>() -> Result<T, String> {
    Err("browser API is unavailable during server rendering".to_string())
}

pub async fn list_frequencies() -> Result<Vec<Frequency>, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return get("/api/frequencies").await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    unavailable().await
}

pub async fn create_frequency(name: String) -> Result<Frequency, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return send("POST", "/api/frequencies", &FrequencyInput { name }).await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = name;
        unavailable().await
    }
}

pub async fn list_frequency_rays(
    frequency_id: i32,
    cursor: Option<String>,
) -> Result<FeedPage, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return get(&feed_path(
        format!("/api/frequencies/{frequency_id}/rays"),
        cursor,
    ))
    .await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = (frequency_id, cursor);
        unavailable().await
    }
}

pub async fn list_authored_rays(
    username: &str,
    cursor: Option<String>,
) -> Result<FeedPage, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return get(&feed_path(
        format!("/api/users/{}/rays", js_sys::encode_uri_component(username)),
        cursor,
    ))
    .await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = (username, cursor);
        unavailable().await
    }
}

pub async fn list_prismed_rays(username: &str, cursor: Option<String>) -> Result<FeedPage, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return get(&feed_path(
        format!(
            "/api/users/{}/prisms",
            js_sys::encode_uri_component(username)
        ),
        cursor,
    ))
    .await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = (username, cursor);
        unavailable().await
    }
}

pub async fn create_ray(frequency_id: i32, user_id: i32, text: String) -> Result<Ray, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return send(
        "POST",
        "/api/rays",
        &RayInput {
            frequency_id,
            user_id,
            text,
        },
    )
    .await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = (frequency_id, user_id, text);
        unavailable().await
    }
}

pub async fn set_prism(user_id: i32, ray_id: i32, prismed: bool) -> Result<PrismResult, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    {
        if prismed {
            send("POST", "/api/prisms", &PrismInput { user_id, ray_id }).await
        } else {
            delete(&format!("/api/prisms/{user_id}/{ray_id}")).await
        }
    }
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = (user_id, ray_id, prismed);
        unavailable().await
    }
}

pub async fn update_username(user_id: i32, username: String) -> Result<User, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    return send(
        "PATCH",
        &format!("/api/users/{user_id}"),
        &UsernameInput { username },
    )
    .await;
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = (user_id, username);
        unavailable().await
    }
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
fn browser_storage() -> Result<web_sys::Storage, String> {
    let m = messages();
    web_sys::window()
        .ok_or_else(|| m.window_missing.to_string())?
        .local_storage()
        .map_err(|_| m.storage_access.to_string())?
        .ok_or_else(|| m.storage_missing.to_string())
}

pub async fn load_identity() -> Result<User, String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    {
        let saved = browser_storage()?
            .get_item(STORAGE_KEY)
            .map_err(|_| messages().identity_read.to_string())?
            .and_then(|value| serde_json::from_str::<User>(&value).ok());
        let username = saved
            .map(|user| user.username)
            .unwrap_or_else(random_anonymous_name);
        let user: User = send("POST", "/api/users", &UsernameInput { username }).await?;
        store_identity(&user)?;
        Ok(user)
    }
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    unavailable().await
}

pub fn store_identity(user: &User) -> Result<(), String> {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    {
        let value = serde_json::to_string(user)
            .map_err(|error| format!("{}: {error}", messages().identity_encode))?;
        browser_storage()?
            .set_item(STORAGE_KEY, &value)
            .map_err(|_| messages().identity_save.to_string())
    }
    #[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
    {
        let _ = user;
        Err("browser storage is unavailable during server rendering".to_string())
    }
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
fn random_anonymous_name() -> String {
    let suffix = (js_sys::Math::random() * 900_000.0) as u32 + 100_000;
    format!("Anon{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_body_matches_server_contract() {
        let body: ErrorBody = serde_json::from_str(r#"{"error":"bad wavelength"}"#).unwrap();
        assert_eq!(body.error, "bad wavelength");
    }
}
