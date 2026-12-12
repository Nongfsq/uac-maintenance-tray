//! User-visible text. Every string comes from `locales/`, compiled into the exe so the
//! elevated process never reads a file a standard user could change.
use serde::Deserialize;

macro_rules! strings {
    ($($key:ident),* $(,)?) => {
        /// All interface text for one language; a missing or extra key fails to parse.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Strings { $(pub $key: String),* }
    };
}

strings!(
    app_name,
    state_silent,
    state_ask,
    state_changed,
    state_uac_off,
    state_error,
    status_silent,
    status_prompt,
    status_changed,
    status_uac_off,
    about_silent,
    about_ask,
    about_changed,
    about_uac_off,
    about_error,
    settings,
    back,
    row_silent,
    row_autostart,
    row_theme,
    row_language,
    row_states,
    theme_system,
    theme_light,
    theme_dark,
    lang_auto,
    lang_en,
    lang_zh,
    chip_auto,
    chip_en,
    chip_zh,
    uninstall,
    uninstall_confirm,
    quit,
    cancel,
    menu_open,
    notify_changed,
    notify_removed,
    setup_title,
    update_title,
    setup_tile_folder,
    setup_tile_logon,
    setup_item_folder,
    setup_item_logon,
    setup_switch,
    setup_warning,
    setup_install,
    setup_update,
    setup_done,
    setup_declined,
    setup_failed,
    setup_not_admin,
);

const EN: &str = include_str!("../locales/en.toml");
const ZH: &str = include_str!("../locales/zh-CN.toml");

/// The language setting as stored: empty for automatic, else `en` or `zh-CN`.
pub fn resolve(setting: &str, system_chinese: bool) -> &'static str {
    match setting {
        "en" => "en",
        "zh-CN" => "zh-CN",
        _ if system_chinese => "zh-CN",
        _ => "en",
    }
}

pub fn load(lang: &str) -> Strings {
    toml::from_str(if lang == "zh-CN" { ZH } else { EN }).expect("locale keys match Strings")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_have_identical_keys() {
        toml::from_str::<Strings>(EN).unwrap();
        toml::from_str::<Strings>(ZH).unwrap();
    }

    #[test]
    fn placeholders_match_across_locales() {
        let (en, zh) = (load("en"), load("zh-CN"));
        assert!(en.setup_failed.contains("{code}"));
        assert!(zh.setup_failed.contains("{code}"));
    }

    #[test]
    fn automatic_language_follows_the_system() {
        assert_eq!(resolve("", true), "zh-CN");
        assert_eq!(resolve("", false), "en");
        assert_eq!(resolve("en", true), "en");
        assert_eq!(resolve("zh-CN", false), "zh-CN");
        assert_eq!(resolve("fr", false), "en");
    }
}
