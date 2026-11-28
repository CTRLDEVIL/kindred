use imgui::Key;

const HOTKEY_NAMES: [(&str, Key); 19] = [
    ("F1", Key::F1),
    ("F2", Key::F2),
    ("F3", Key::F3),
    ("F4", Key::F4),
    ("F5", Key::F5),
    ("F6", Key::F6),
    ("F7", Key::F7),
    ("F8", Key::F8),
    ("F9", Key::F9),
    ("F10", Key::F10),
    ("F11", Key::F11),
    ("F12", Key::F12),
    ("Insert", Key::Insert),
    ("Home", Key::Home),
    ("End", Key::End),
    ("PageUp", Key::PageUp),
    ("PageDown", Key::PageDown),
    ("Pause", Key::Pause),
    ("Tilde", Key::GraveAccent),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayHotkey(Key);

impl OverlayHotkey {
    pub const INSERT: Self = Self(Key::Insert);

    pub fn parse(name: &str) -> Result<Self, String> {
        HOTKEY_NAMES
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|&(_, key)| Self(key))
            .ok_or_else(|| format!("unknown hotkey: {name}"))
    }

    pub fn key(self) -> Key {
        self.0
    }

    pub fn name(self) -> &'static str {
        HOTKEY_NAMES
            .iter()
            .find(|&&(_, key)| key == self.0)
            .map_or("Insert", |&(name, _)| name)
    }
}

impl Default for OverlayHotkey {
    fn default() -> Self {
        Self::INSERT
    }
}
