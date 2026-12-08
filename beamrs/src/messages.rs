use crate::locale::Locale;

// One entry per message; adding a message requires supplying all four translations.
macro_rules! catalog {
    ($ty:ident, $method:ident; $($key:ident: [$en:literal, $fr:literal, $es:literal, $ru:literal]),+ $(,)?) => {
        pub struct $ty { $(pub $key: &'static str),+ }
        impl Locale {
            pub fn $method(self) -> &'static $ty {
                match self {
                    Self::En => &$ty { $($key: $en),+ },
                    Self::Fr => &$ty { $($key: $fr),+ },
                    Self::Es => &$ty { $($key: $es),+ },
                    Self::Ru => &$ty { $($key: $ru),+ },
                }
            }
        }
    };
}

catalog! {
    Messages, messages;
    description: ["BeamRS, a pun-powered social feed built with Rust", "BeamRS, un fil social plein de jeux de mots, écrit en Rust", "BeamRS, una red social con juegos de palabras escrita en Rust", "BeamRS — социальная лента с игрой слов, написанная на Rust"],
    skip: ["Skip to content", "Aller au contenu", "Saltar al contenido", "Перейти к содержимому"],
    brand_home: ["BeamRS home", "Accueil de BeamRS", "Inicio de BeamRS", "Главная страница BeamRS"],
    tagline: ["A social network with a focused wavelength.", "Un réseau social sur votre longueur d’onde.", "Una red social en tu misma onda.", "Социальная сеть на вашей волне."],
    nav: ["Primary navigation", "Navigation principale", "Navegación principal", "Основная навигация"],
    home: ["Home", "Accueil", "Inicio", "Главная"],
    settings: ["Settings", "Paramètres", "Ajustes", "Настройки"],
    profile: ["See Myself", "Mon profil", "Mi perfil", "Мой профиль"],
    frequency_nav: ["Frequency navigation", "Navigation par fréquence", "Navegación por frecuencias", "Навигация по частотам"],
    frequencies: ["Frequencies", "Fréquences", "Frecuencias", "Частоты"],
    creating: ["Creating frequency…", "Création de la fréquence…", "Creando frecuencia…", "Создание частоты…"],
    tuning: ["Tuning…", "Syntonisation…", "Sintonizando…", "Настройка частоты…"],
    no_frequencies: ["No frequencies yet.", "Aucune fréquence pour le moment.", "Aún no hay frecuencias.", "Частот пока нет."],
    new_frequency: ["New frequency", "Nouvelle fréquence", "Nueva frecuencia", "Новая частота"],
    frequency_hint: ["rustaceans", "passionnés-de-rust", "amantes-de-rust", "любители-rust"],
    create_frequency: ["Create a frequency", "Créer une fréquence", "Crear una frecuencia", "Создать частоту"],
    transmitting_as: ["Transmitting as", "En émission sous le nom", "Transmitiendo como", "В эфире"],
    connecting: ["Connecting…", "Connexion…", "Conectando…", "Подключение…"],
    offline: ["Offline", "Hors ligne", "Sin conexión", "Не в сети"],
    rust_powered: ["Rust-powered transmission", "Émission propulsée par Rust", "Transmisión con Rust", "Вещание на Rust"],
    welcome: ["Welcome to ", "Bienvenue sur ", "Te damos la bienvenida a ", "Добро пожаловать в "],
    welcome_intro: ["Pick a frequency, send a ray, and prism the signals that deserve a wider spectrum.", "Choisissez une fréquence, envoyez un rayon et réfractez les signaux qui méritent de se propager.", "Elige una frecuencia, envía un rayo y refracta las señales que merecen llegar más lejos.", "Выберите частоту, отправьте луч и преломляйте сигналы, которые стоит передать дальше."],
    tune_identity: ["Tune your identity →", "Régler votre identité →", "Ajusta tu identidad →", "Настроить профиль →"],
    how_it_works: ["How BeamRS works", "Comment fonctionne BeamRS", "Cómo funciona BeamRS", "Как работает BeamRS"],
    tune_in: ["Tune in", "Se mettre à l’écoute", "Sintoniza", "Настройтесь на волну"],
    tune_in_info: ["Frequencies keep every conversation on wavelength.", "À chaque conversation sa fréquence.", "Cada conversación tiene su frecuencia.", "У каждого разговора своя частота."],
    send_ray: ["Send a ray", "Envoyer un rayon", "Envía un rayo", "Отправьте луч"],
    send_ray_info: ["Share a focused thought in 300 characters or fewer.", "Partagez une idée en 300 caractères maximum.", "Comparte una idea en 300 caracteres o menos.", "Поделитесь мыслью, уложившись в 300 символов."],
    prism_it: ["Prism it", "Réfracter un rayon", "Refracta un rayo", "Преломите луч"],
    prism_info: ["Refract a great ray to show that it resonated.", "Réfractez un rayon pour montrer qu’il vous a touché.", "Refracta un rayo para mostrar que te ha gustado.", "Преломите луч, если он вам понравился."],
    bad_frequency_id: ["Invalid frequency ID.", "Identifiant de fréquence invalide.", "Identificador de frecuencia no válido.", "Некорректный идентификатор частоты."],
    missing_frequency: ["Frequency {id} not found.", "Fréquence {id} introuvable.", "No se encontró la frecuencia {id}.", "Частота {id} не найдена."],
    loading_frequency: ["Loading frequency…", "Chargement de la fréquence…", "Cargando frecuencia…", "Загрузка частоты…"],
    frequency_number: ["Frequency {id}", "Fréquence {id}", "Frecuencia {id}", "Частота {id}"],
    frequency_intro: ["Browse the latest rays on this wavelength.", "Découvrez les derniers rayons sur cette fréquence.", "Explora los últimos rayos de esta frecuencia.", "Последние лучи на этой частоте."],
    latest: ["Latest rays", "Derniers rayons", "Últimos rayos", "Последние лучи"],
    quiet: ["This frequency is quiet. Send the first ray.", "Cette fréquence est silencieuse. Envoyez le premier rayon.", "Esta frecuencia está en silencio. Envía el primer rayo.", "На этой частоте пока тихо. Отправьте первый луч."],
    identity_pending: ["Identity is still connecting.", "Connexion de votre profil en cours.", "Tu perfil aún se está conectando.", "Профиль ещё подключается."],
    identity_unavailable: ["Identity unavailable", "Profil indisponible", "Perfil no disponible", "Профиль недоступен"],
    transmitting: ["Transmitting…", "Émission en cours…", "Transmitiendo…", "Передача…"],
    send_to: ["Send a ray to #{name}", "Envoyer un rayon sur #{name}", "Enviar un rayo a #{name}", "Отправить луч на частоту #{name}"],
    ray_hint: ["What is on your wavelength?", "Qu’y a-t-il sur votre longueur d’onde ?", "¿Qué hay en tu onda?", "Что у вас на волне?"],
    transmit: ["Transmit ray", "Émettre le rayon", "Transmitir rayo", "Передать луч"],
    missing_username: ["Missing username.", "Nom d’utilisateur manquant.", "Falta el nombre de usuario.", "Не указано имя пользователя."],
    loading_profile: ["Loading profile…", "Chargement du profil…", "Cargando perfil…", "Загрузка профиля…"],
    beam_profile: ["Beam profile", "Profil Beam", "Perfil de Beam", "Профиль Beam"],
    profile_intro: ["Browse the newest authored and prismed rays.", "Découvrez les derniers rayons émis et réfractés.", "Explora los últimos rayos publicados y refractados.", "Последние отправленные и преломлённые лучи."],
    authored: ["Authored rays", "Rayons émis", "Rayos publicados", "Отправленные лучи"],
    no_authored: ["No rays transmitted by this user yet.", "Ce profil n’a pas encore émis de rayon.", "Este usuario aún no ha transmitido rayos.", "Пользователь ещё не отправлял лучей."],
    prismed: ["Prismed rays", "Rayons réfractés", "Rayos refractados", "Преломлённые лучи"],
    no_prismed: ["No rays prismed by this user yet.", "Ce profil n’a pas encore réfracté de rayon.", "Este usuario aún no ha refractado rayos.", "Пользователь ещё не преломлял лучей."],
    retuning: ["Retuning identity…", "Mise à jour du profil…", "Actualizando perfil…", "Обновление профиля…"],
    identity_updated: ["Identity updated.", "Profil mis à jour.", "Perfil actualizado.", "Профиль обновлён."],
    now_transmitting: ["Now transmitting as {name}", "Vous émettez désormais sous le nom {name}", "Ahora transmites como {name}", "Теперь вы в эфире под именем {name}"],
    controls: ["Signal controls", "Réglages du signal", "Controles de señal", "Управление сигналом"],
    settings_intro: ["Your identity is stored in this browser. BeamRS has no authentication, matching the original Beam experience.", "Votre identité est enregistrée dans ce navigateur. Comme le Beam d’origine, BeamRS n’utilise pas d’authentification.", "Tu identidad se guarda en este navegador. Al igual que el Beam original, BeamRS no usa autenticación.", "Ваш профиль хранится в этом браузере. Как и в оригинальном Beam, в BeamRS нет аутентификации."],
    display_name: ["Display name", "Nom affiché", "Nombre visible", "Отображаемое имя"],
    username_help: ["Use Latin letters (A–Z), numbers, dashes, or underscores. Changing this name updates your existing profile.", "Utilisez des lettres latines (A–Z), des chiffres, des tirets ou des tirets bas. Ce nom sera aussi modifié sur votre profil.", "Usa letras latinas (A–Z), números, guiones o guiones bajos. El cambio se reflejará en tu perfil.", "Используйте латинские буквы (A–Z), цифры, дефисы или подчёркивания. Имя изменится и в вашем профиле."],
    username: ["Username", "Nom d’utilisateur", "Nombre de usuario", "Имя пользователя"],
    update_identity: ["Update identity", "Mettre à jour le profil", "Actualizar perfil", "Обновить профиль"],
    language: ["Language", "Langue", "Idioma", "Язык"],
    save_language: ["Apply language", "Appliquer la langue", "Aplicar idioma", "Применить язык"],
    optics_lab: ["Optics lab", "Laboratoire d’optique", "Laboratorio de óptica", "Оптическая лаборатория"],
    pass_counter: ["Beam pass counter", "Compteur de passages du faisceau", "Contador de pasadas del haz", "Счётчик проходов луча"],
    canvas_info: ["A tiny Rust/WASM signal rendered directly with the browser Canvas API.", "Un petit signal Rust/WASM dessiné directement avec l’API Canvas du navigateur.", "Una pequeña señal de Rust/WASM dibujada con la API Canvas del navegador.", "Небольшой сигнал на Rust/WASM, нарисованный с помощью Canvas API браузера."],
    canvas_label: ["Animated red beam traveling across an optics track", "Faisceau rouge animé parcourant un banc d’optique", "Haz rojo animado que recorre un banco óptico", "Анимация красного луча, движущегося по оптической скамье"],
    passes: ["completed passes", "passages effectués", "pasadas completadas", "всего проходов"],
    loading: ["Loading…", "Chargement…", "Cargando…", "Загрузка…"],
    load_more: ["Load more rays", "Charger plus de rayons", "Cargar más rayos", "Загрузить ещё лучи"],
    unknown: ["Unknown", "Inconnu", "Desconocido", "Неизвестно"],
    ray_number: ["Ray #{id}", "Rayon nº {id}", "Rayo n.º {id}", "Луч № {id}"],
    signal_lost: ["Signal lost", "Signal perdu", "Se perdió la señal", "Сигнал потерян"],
    return_home: ["Return home", "Retour à l’accueil", "Volver al inicio", "На главную"],
    not_found: ["Not found", "Introuvable", "No se encontró la página", "Не найдено"],
    frequency_not_found: ["Frequency not found", "Fréquence introuvable", "Frecuencia no encontrada", "Частота не найдена"],
    route_unknown: ["The requested route is outside the known spectrum.", "La page demandée est hors du spectre connu.", "La página solicitada está fuera del espectro conocido.", "Запрошенная страница вне известного спектра."],
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
catalog! {
    ClientMessages, client_messages;
    invalid_response: ["Invalid server response", "Réponse du serveur invalide", "Respuesta del servidor no válida", "Некорректный ответ сервера"],
    failed_status: ["Request failed with status", "Échec de la requête avec le code", "La solicitud falló con el código", "Запрос завершился с кодом"],
    network_failed: ["Network request failed", "Échec de la requête réseau", "Falló la solicitud de red", "Ошибка сетевого запроса"],
    unsupported_method: ["Unsupported client method", "Méthode cliente non prise en charge", "Método de cliente no compatible", "Неподдерживаемый метод запроса"],
    encode_request: ["Could not encode request", "Impossible d’encoder la requête", "No se pudo codificar la solicitud", "Не удалось закодировать запрос"],
    window_missing: ["Browser window is unavailable", "La fenêtre du navigateur est indisponible", "La ventana del navegador no está disponible", "Окно браузера недоступно"],
    storage_access: ["Could not access browser storage", "Impossible d’accéder au stockage du navigateur", "No se pudo acceder al almacenamiento del navegador", "Не удалось получить доступ к хранилищу браузера"],
    storage_missing: ["Browser storage is unavailable", "Le stockage du navigateur est indisponible", "El almacenamiento del navegador no está disponible", "Хранилище браузера недоступно"],
    identity_read: ["Could not read browser identity", "Impossible de lire le profil dans le navigateur", "No se pudo leer el perfil del navegador", "Не удалось прочитать профиль из браузера"],
    identity_encode: ["Could not encode browser identity", "Impossible d’encoder le profil", "No se pudo codificar el perfil", "Не удалось закодировать профиль"],
    identity_save: ["Could not save browser identity", "Impossible d’enregistrer le profil dans le navigateur", "No se pudo guardar el perfil en el navegador", "Не удалось сохранить профиль в браузере"],
}

// The REST API's existing English diagnostics are part of its wire contract.
// Translate known messages at the UI boundary; preserve unexpected diagnostics.
#[cfg(any(all(feature = "hydrate", target_arch = "wasm32"), test))]
pub fn api_error(locale: Locale, message: String) -> String {
    use crate::domain::{MAX_FREQUENCY_NAME_LEN, MAX_RAY_TEXT_LEN, MAX_USERNAME_LEN};

    macro_rules! translate {
        ($($en:literal => [$fr:literal, $es:literal, $ru:literal]),+ $(,)?) => {
            match (message.as_str(), locale) {
                $(
                    ($en, Locale::Fr) => return $fr.into(),
                    ($en, Locale::Es) => return $es.into(),
                    ($en, Locale::Ru) => return $ru.into(),
                )+
                _ => {}
            }
        };
    }
    if locale == Locale::En {
        return message;
    }
    translate! {
        "username must not be blank" => ["Le nom d’utilisateur ne doit pas être vide.", "El nombre de usuario no puede estar vacío.", "Имя пользователя не может быть пустым."],
        "username may only contain letters, numbers, underscores, and dashes" => ["Utilisez uniquement des lettres latines (A–Z), des chiffres, des tirets bas et des tirets.", "Usa solo letras latinas (A–Z), números, guiones bajos y guiones.", "Используйте только латинские буквы (A–Z), цифры, подчёркивания и дефисы."],
        "frequency name must not be blank" => ["Le nom de la fréquence ne doit pas être vide.", "El nombre de la frecuencia no puede estar vacío.", "Название частоты не может быть пустым."],
        "ray text must not be blank" => ["Le texte du rayon ne doit pas être vide.", "El texto del rayo no puede estar vacío.", "Текст луча не может быть пустым."],
        "frequency already exists" => ["Cette fréquence existe déjà.", "Esta frecuencia ya existe.", "Такая частота уже существует."],
        "username already exists" => ["Ce nom d’utilisateur est déjà pris.", "Ese nombre de usuario ya está en uso.", "Это имя пользователя уже занято."],
        "an internal database error occurred" => ["Erreur interne de la base de données.", "Se produjo un error interno en la base de datos.", "Внутренняя ошибка базы данных."],
    }
    for (field, max) in [
        ("username", MAX_USERNAME_LEN),
        ("frequency name", MAX_FREQUENCY_NAME_LEN),
        ("ray text", MAX_RAY_TEXT_LEN),
    ] {
        if message == format!("{field} must be at most {max} characters") {
            return match locale {
                Locale::Fr => format!("Ce champ est limité à {max} caractères."),
                Locale::Es => format!("Este campo admite un máximo de {max} caracteres."),
                Locale::Ru => format!("В этом поле допускается не более {max} символов."),
                Locale::En => message,
            };
        }
    }
    message
}

impl Locale {
    pub fn prism_count(self, count: i32) -> String {
        let noun = match self {
            Self::En if count == 1 => "prism",
            Self::En => "prisms",
            Self::Fr if count <= 1 => "prisme",
            Self::Fr => "prismes",
            Self::Es if count == 1 => "prisma",
            Self::Es => "prismas",
            Self::Ru if count % 10 == 1 && count % 100 != 11 => "призма",
            Self::Ru if (2..=4).contains(&(count % 10)) && !(12..=14).contains(&(count % 100)) => {
                "призмы"
            }
            Self::Ru => "призм",
        };
        format!("{count} {noun}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_validation_errors_without_masking_new_diagnostics() {
        let blank = crate::domain::validate_frequency_name(" ").unwrap_err();
        assert_eq!(
            api_error(Locale::Fr, blank),
            "Le nom de la fréquence ne doit pas être vide."
        );
        let long = crate::domain::validate_username(&"x".repeat(41)).unwrap_err();
        assert_eq!(
            api_error(Locale::Es, long),
            "Este campo admite un máximo de 40 caracteres."
        );
        assert_eq!(
            api_error(Locale::Ru, "unexpected detail".into()),
            "unexpected detail"
        );
    }

    #[test]
    fn prism_counts_follow_locale_plural_rules() {
        for (locale, count, expected) in [
            (Locale::En, 0, "0 prisms"),
            (Locale::En, 1, "1 prism"),
            (Locale::Fr, 0, "0 prisme"),
            (Locale::Fr, 2, "2 prismes"),
            (Locale::Es, 1, "1 prisma"),
            (Locale::Es, 2, "2 prismas"),
            (Locale::Ru, 11, "11 призм"),
            (Locale::Ru, 12, "12 призм"),
            (Locale::Ru, 21, "21 призма"),
            (Locale::Ru, 24, "24 призмы"),
            (Locale::Ru, 25, "25 призм"),
        ] {
            assert_eq!(locale.prism_count(count), expected);
        }
    }
}
