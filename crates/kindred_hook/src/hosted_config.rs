#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RendererChoice {
    #[default]
    Auto,
    Dx11,
    Dx12,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HostedSettings {
    pub renderer: RendererChoice,
    pub log_path: Option<String>,
}

impl HostedSettings {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let text = core::str::from_utf8(bytes).map_err(|_| "config is not UTF-8".to_owned())?;
        let mut settings = Self::default();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("config line has no '=': {line}"))?;
            match key.trim() {
                "renderer" => settings.renderer = parse_renderer(value.trim())?,
                "log" => settings.log_path = Some(value.trim().to_owned()),
                other => return Err(format!("unknown config key: {other}")),
            }
        }
        Ok(settings)
    }
}

fn parse_renderer(value: &str) -> Result<RendererChoice, String> {
    match value {
        "auto" => Ok(RendererChoice::Auto),
        "dx11" => Ok(RendererChoice::Dx11),
        "dx12" => Ok(RendererChoice::Dx12),
        other => Err(format!("unknown renderer: {other}")),
    }
}
