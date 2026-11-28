#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelLayout {
    #[default]
    Sections,
    Tabs,
}
