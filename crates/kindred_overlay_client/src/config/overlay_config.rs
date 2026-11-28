use super::{Hotkey, Renderer};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OverlayConfig {
    renderer: Option<Renderer>,
    log: Option<String>,
    hotkey: Option<Hotkey>,
    mute_xinput: Option<bool>,
}

impl OverlayConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn renderer(mut self, renderer: Renderer) -> Self {
        self.renderer = Some(renderer);
        self
    }

    pub fn log(mut self, path: impl Into<String>) -> Self {
        self.log = Some(path.into());
        self
    }

    pub fn hotkey(mut self, hotkey: Hotkey) -> Self {
        self.hotkey = Some(hotkey);
        self
    }

    pub fn mute_xinput(mut self, mute: bool) -> Self {
        self.mute_xinput = Some(mute);
        self
    }

    pub fn render(&self) -> String {
        let mut text = String::new();
        if let Some(renderer) = self.renderer {
            text.push_str(&format!("renderer={}\n", renderer.name()));
        }
        if let Some(path) = &self.log {
            let single_line: String = path.chars().filter(|c| !matches!(c, '\n' | '\r')).collect();
            text.push_str(&format!("log={single_line}\n"));
        }
        if let Some(hotkey) = self.hotkey {
            text.push_str(&format!("hotkey={}\n", hotkey.name()));
        }
        if let Some(mute) = self.mute_xinput {
            text.push_str(&format!("mute_xinput={}\n", u8::from(mute)));
        }
        text
    }
}
