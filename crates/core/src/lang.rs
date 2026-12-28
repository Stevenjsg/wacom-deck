//! Idioma de los mensajes. El texto original está en español y su traducción al
//! inglés se escribe al lado, para que el compilador compruebe los argumentos.
use std::{env, fs, sync::OnceLock};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    /// Sigue el idioma de la sesión.
    #[default]
    Auto,
    Es,
    En,
}

impl Language {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "es" => Some(Self::Es),
            "en" => Some(Self::En),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Es => "es",
            Self::En => "en",
        }
    }
    /// Idioma que se muestra. `WACOM_DECK_LANG` tiene prioridad sobre el ajuste.
    pub fn code(self) -> &'static str {
        let forced = env::var("WACOM_DECK_LANG").ok();
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|key| env::var(key).ok().filter(|value| !value.is_empty()));
        resolve(forced.as_deref(), self, locale.as_deref())
    }
}

fn resolve(forced: Option<&str>, setting: Language, locale: Option<&str>) -> &'static str {
    match forced.and_then(Language::parse) {
        Some(Language::Es) => return "es",
        Some(Language::En) => return "en",
        _ => (),
    }
    match setting {
        Language::Es => "es",
        Language::En => "en",
        Language::Auto => {
            let spanish =
                locale.is_some_and(|l| l == "es" || l.starts_with("es_") || l.starts_with("es."));
            if spanish { "es" } else { "en" }
        }
    }
}

/// Busca `[ui] language` sin validar el archivo. Así los errores de lectura de
/// los propios ajustes también aparecen en el idioma elegido.
fn scan(text: &str) -> Language {
    let mut section = "";
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            section = line;
        } else if section == "[ui]"
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "language"
        {
            let value = value.trim().trim_matches(['"', '\'']);
            return Language::parse(value).unwrap_or_default();
        }
    }
    Language::Auto
}

/// Idioma de este proceso. Se fija en el primer mensaje.
pub fn code() -> &'static str {
    static CODE: OnceLock<&str> = OnceLock::new();
    CODE.get_or_init(|| {
        crate::profile_dir_path()
            .and_then(|dir| fs::read_to_string(dir.with_file_name("settings.toml")).ok())
            .map(|text| scan(&text))
            .unwrap_or_default()
            .code()
    })
}

pub fn english() -> bool {
    code() == "en"
}

pub fn tr(es: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { es }
}

/// `format!` con el texto en español y en inglés.
#[macro_export]
macro_rules! say {
    ($es:literal, $en:literal $($args:tt)*) => {
        if $crate::lang::english() { format!($en $($args)*) } else { format!($es $($args)*) }
    };
}
/// `println!` en los dos idiomas.
#[macro_export]
macro_rules! tell {
    ($($args:tt)*) => { println!("{}", $crate::say!($($args)*)) };
}
/// `eprintln!` en los dos idiomas.
#[macro_export]
macro_rules! warn {
    ($($args:tt)*) => { eprintln!("{}", $crate::say!($($args)*)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_wins_over_locale_and_environment_over_both() {
        for (forced, setting, locale, expected) in [
            (None, Language::Auto, Some("es_ES.UTF-8"), "es"),
            (None, Language::Auto, Some("es"), "es"),
            (None, Language::Auto, Some("en_US.UTF-8"), "en"),
            (None, Language::Auto, Some("est_EE"), "en"),
            (None, Language::Auto, Some("C"), "en"),
            (None, Language::Auto, None, "en"),
            (None, Language::Es, Some("en_US.UTF-8"), "es"),
            (None, Language::En, Some("es_ES.UTF-8"), "en"),
            (Some("en"), Language::Es, Some("es_ES.UTF-8"), "en"),
            (Some("auto"), Language::Es, None, "es"),
            (Some("xx"), Language::Auto, Some("es_MX"), "es"),
        ] {
            assert_eq!(resolve(forced, setting, locale), expected);
        }
    }

    #[test]
    fn scan_reads_only_the_ui_section() {
        assert_eq!(scan("[ui]\nlanguage = \"es\" # nota\n"), Language::Es);
        assert_eq!(
            scan("[pen]\nenabled=true\n[ui]\n language='en'"),
            Language::En
        );
        assert_eq!(scan("[pen]\nlanguage = \"es\"\n"), Language::Auto);
        assert_eq!(scan("[ui]\nlanguage = \"fr\"\n"), Language::Auto);
        assert_eq!(scan(""), Language::Auto);
    }
}
