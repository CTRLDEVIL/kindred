use kindred_panel_wire::{Item, PROTOCOL_VERSION, Page, Schema};

use crate::panels::PanelItemKind;

#[derive(Debug, Clone, PartialEq)]
pub struct PanelItem {
    pub id: u32,
    pub label: String,
    pub kind: PanelItemKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PanelPage {
    pub id: u32,
    pub title: String,
    pub items: Vec<PanelItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PanelSchema {
    pub revision: u32,
    pub pages: Vec<PanelPage>,
}

impl PanelItem {
    pub fn new(id: u32, label: impl Into<String>, kind: PanelItemKind) -> Self {
        Self {
            id,
            label: label.into(),
            kind,
        }
    }

    pub fn heading(id: u32, label: impl Into<String>) -> Self {
        Self::new(id, label, PanelItemKind::Heading)
    }

    pub fn button(id: u32, label: impl Into<String>) -> Self {
        Self::new(id, label, PanelItemKind::Button)
    }

    pub fn toggle(id: u32, label: impl Into<String>, on: bool) -> Self {
        Self::new(id, label, PanelItemKind::Toggle(on))
    }

    pub fn slider(id: u32, label: impl Into<String>, min: f32, max: f32, step: f32) -> Self {
        Self::new(id, label, PanelItemKind::Slider { min, max, step })
    }

    pub fn choice(id: u32, label: impl Into<String>, options: &[&str]) -> Self {
        let options = options.iter().map(|option| (*option).to_owned()).collect();
        Self::new(id, label, PanelItemKind::Choice { options })
    }

    pub fn list(id: u32, label: impl Into<String>, searchable: bool) -> Self {
        Self::new(id, label, PanelItemKind::List { searchable })
    }

    pub fn text(id: u32, label: impl Into<String>, max_len: u32) -> Self {
        Self::new(id, label, PanelItemKind::Text { max_len })
    }

    pub fn readout(id: u32, label: impl Into<String>) -> Self {
        Self::new(id, label, PanelItemKind::Readout)
    }

    pub fn separator(id: u32) -> Self {
        Self::new(id, "", PanelItemKind::Separator)
    }

    fn from_wire(item: &Item<'_>) -> Self {
        Self {
            id: item.id,
            label: item.label.to_owned(),
            kind: PanelItemKind::from_wire(&item.kind),
        }
    }
}

impl PanelPage {
    pub fn new(id: u32, title: impl Into<String>, items: Vec<PanelItem>) -> Self {
        Self {
            id,
            title: title.into(),
            items,
        }
    }

    fn from_wire(page: &Page<'_>) -> Self {
        Self {
            id: page.id,
            title: page.title.to_owned(),
            items: page.items.iter().map(PanelItem::from_wire).collect(),
        }
    }
}

impl PanelSchema {
    pub fn new(revision: u32, pages: Vec<PanelPage>) -> Self {
        Self { revision, pages }
    }

    pub fn from_wire(schema: &Schema<'_>) -> Result<Self, u16> {
        if schema.protocol != PROTOCOL_VERSION {
            return Err(schema.protocol);
        }
        Ok(Self {
            revision: schema.revision,
            pages: schema.pages.iter().map(PanelPage::from_wire).collect(),
        })
    }

    pub fn find_item(&self, item_id: u32) -> Option<&PanelItem> {
        self.pages
            .iter()
            .flat_map(|page| page.items.iter())
            .find(|item| item.id == item_id)
    }
}
