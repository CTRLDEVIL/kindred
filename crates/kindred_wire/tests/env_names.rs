use std::collections::HashMap;

use kindred_wire::EnvPrefixes;

const PREFIXES: EnvPrefixes = EnvPrefixes {
    current: "TOGETHER_",
    legacy: "COOP_",
};

fn getter(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn the_old_name_swaps_the_prefix() {
    assert_eq!(
        PREFIXES.old_env_name("TOGETHER_BOOT_SLOT").as_deref(),
        Some("COOP_BOOT_SLOT")
    );
    assert_eq!(PREFIXES.old_env_name("WINEPREFIX"), None);
}

#[test]
fn the_new_name_wins_over_the_old_one() {
    let read = PREFIXES.read_env_with_old_name(
        "TOGETHER_LINK",
        getter(&[("TOGETHER_LINK", "1"), ("COOP_LINK", "2")]),
    );
    assert_eq!(read.value.as_deref(), Some("1"));
    assert_eq!(read.old_name_used, None);
}

#[test]
fn the_old_name_is_read_and_named_when_the_new_one_is_unset() {
    let read = PREFIXES.read_env_with_old_name("TOGETHER_LINK", getter(&[("COOP_LINK", "2")]));
    assert_eq!(read.value.as_deref(), Some("2"));
    assert_eq!(read.old_name_used.as_deref(), Some("COOP_LINK"));
}

#[test]
fn nothing_set_reads_nothing() {
    let read = PREFIXES.read_env_with_old_name("TOGETHER_LINK", getter(&[]));
    assert_eq!(read.value, None);
    assert_eq!(read.old_name_used, None);
}

#[test]
fn a_name_without_the_prefix_has_no_old_name() {
    let read = PREFIXES.read_env_with_old_name("OTHER_LINK", getter(&[("COOP_LINK", "2")]));
    assert_eq!(read.value, None);
}
