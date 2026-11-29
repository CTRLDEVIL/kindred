use std::ffi::OsString;

use kindred_launcher_core::config::config_dir_override_from;
use kindred_wire::EnvPrefixes;

const PREFIXES: EnvPrefixes = EnvPrefixes {
    current: "NEWAPP_",
    legacy: "OLDAPP_",
};

fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
    move |name| {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| OsString::from(value))
    }
}

#[test]
fn the_config_dir_variable_carries_the_app_prefix() {
    assert_eq!(
        config_dir_override_from(&PREFIXES, env(&[("NEWAPP_CONFIG_DIR", "/x/cfg")])),
        Some(OsString::from("/x/cfg"))
    );
}

#[test]
fn the_bare_config_dir_name_and_other_apps_are_ignored() {
    assert_eq!(
        config_dir_override_from(&PREFIXES, env(&[("CONFIG_DIR", "/x/cfg")])),
        None
    );
    assert_eq!(
        config_dir_override_from(&PREFIXES, env(&[("OTHER_CONFIG_DIR", "/x/cfg")])),
        None
    );
}

#[test]
fn the_old_prefixed_name_and_an_empty_value() {
    assert_eq!(
        config_dir_override_from(&PREFIXES, env(&[("OLDAPP_CONFIG_DIR", "/old")])),
        Some(OsString::from("/old"))
    );
    assert_eq!(
        config_dir_override_from(&PREFIXES, env(&[("NEWAPP_CONFIG_DIR", "")])),
        None
    );
}
