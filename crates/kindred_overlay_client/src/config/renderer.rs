#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Renderer {
    #[default]
    Auto,
    Dx11,
    Dx12,
}

impl Renderer {
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Dx11 => "dx11",
            Self::Dx12 => "dx12",
        }
    }
}
