use crate::panels::PanelInvoke;

#[derive(Debug, Clone, PartialEq)]
pub struct DrawnItem {
    pub item_id: u32,
    pub min: [f32; 2],
    pub max: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PanelFrame {
    pub invokes: Vec<PanelInvoke>,
    pub drawn: Vec<DrawnItem>,
}
