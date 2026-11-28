use std::collections::{HashMap, HashSet};

use crate::menu_view::PanelLayout;
use crate::menu_view::RequestStatus;
use crate::menu_view::parts::SearchRows;
use crate::panels::{PanelSchema, PanelValue};

#[derive(Debug, Default)]
pub struct PanelView {
    pub(super) schema: Option<PanelSchema>,
    pub(super) values: HashMap<u32, PanelValue>,
    pub(super) lists: HashMap<u32, SearchRows>,
    pub(super) filters: HashMap<u32, String>,
    pub(super) drafts: HashMap<u32, String>,
    pub(super) statuses: HashMap<u32, RequestStatus>,
    pub(super) pending: HashMap<u32, u32>,
    pub(super) slider_drags: HashMap<u32, f32>,
    pub(super) open_pages: HashSet<u32>,
    pub(super) active_page: Option<u32>,
    pub(super) layout: PanelLayout,
    pub(super) next_request_id: u32,
}

impl PanelView {
    pub fn new(layout: PanelLayout) -> Self {
        Self {
            layout,
            next_request_id: 1,
            ..Self::default()
        }
    }

    pub fn set_layout(&mut self, layout: PanelLayout) {
        self.layout = layout;
    }

    pub fn has_schema(&self) -> bool {
        self.schema.is_some()
    }

    pub fn schema(&self) -> Option<&PanelSchema> {
        self.schema.as_ref()
    }

    pub fn value_of(&self, item_id: u32) -> Option<&PanelValue> {
        self.values.get(&item_id)
    }

    pub fn status_of(&self, item_id: u32) -> Option<&RequestStatus> {
        self.statuses.get(&item_id)
    }

    pub fn list_len(&self, item_id: u32) -> usize {
        self.lists.get(&item_id).map_or(0, SearchRows::len)
    }

    pub fn open_page(&mut self, page_id: u32, open: bool) {
        if open {
            self.open_pages.insert(page_id);
        } else {
            self.open_pages.remove(&page_id);
        }
    }

    pub fn show_page(&mut self, page_id: u32) {
        self.active_page = Some(page_id);
    }

    pub(super) fn is_pending(&self, item_id: u32) -> bool {
        matches!(
            self.statuses.get(&item_id),
            Some(RequestStatus::Pending { .. })
        )
    }
}
