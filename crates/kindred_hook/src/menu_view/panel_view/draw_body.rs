use imgui::{MouseButton, Ui};

use crate::menu_view::menu_sizes::{MENU_HEADING_TO_BODY_GAP_PX, MENU_SECTION_GAP_PX};
use crate::menu_view::menu_theme::menu_palette;
use crate::menu_view::panel_view::{
    FAILED_NOTE, NO_REPLY_NOTE, PENDING_NOTE, REPLY_TIMEOUT_SECONDS,
};
use crate::menu_view::parts::{fold_heading, line_buttons, note_line};
use crate::menu_view::{PanelFrame, PanelLayout, PanelView, RequestStatus};
use crate::panels::{PanelPage, PanelValue};

impl PanelView {
    pub fn draw_body(&mut self, ui: &Ui, frame: &mut PanelFrame) {
        let Some(schema) = self.schema.take() else {
            return;
        };
        let now = ui.time();
        self.expire_pending(now);
        self.release_slider_drags(ui, now, frame);
        match self.layout {
            PanelLayout::Sections => self.draw_sections(ui, &schema.pages, now, frame),
            PanelLayout::Tabs => self.draw_tabs(ui, &schema.pages, now, frame),
        }
        self.schema = Some(schema);
    }

    fn draw_sections(&mut self, ui: &Ui, pages: &[PanelPage], now: f64, frame: &mut PanelFrame) {
        for (index, page) in pages.iter().enumerate() {
            if index > 0 {
                ui.dummy([0.0, MENU_SECTION_GAP_PX]);
            }
            let _id = ui.push_id_usize(page.id as usize);
            let mut open = self.open_pages.contains(&page.id);
            if fold_heading(ui, &page.title, &mut open) {
                self.open_page(page.id, open);
            }
            if !open {
                continue;
            }
            ui.dummy([0.0, MENU_HEADING_TO_BODY_GAP_PX]);
            for item in &page.items {
                self.draw_item(ui, item, now, frame);
            }
        }
    }

    fn draw_tabs(&mut self, ui: &Ui, pages: &[PanelPage], now: f64, frame: &mut PanelFrame) {
        let titles: Vec<&str> = pages.iter().map(|page| page.title.as_str()).collect();
        let held: Vec<bool> = pages
            .iter()
            .map(|page| self.active_page == Some(page.id))
            .collect();
        if let Some(index) = line_buttons(ui, &titles, &held)
            && let Some(page) = pages.get(index)
        {
            self.active_page = Some(page.id);
        }
        ui.dummy([0.0, MENU_HEADING_TO_BODY_GAP_PX]);
        let active = pages.iter().find(|page| self.active_page == Some(page.id));
        if let Some(page) = active {
            let _id = ui.push_id_usize(page.id as usize);
            for item in &page.items {
                self.draw_item(ui, item, now, frame);
            }
        }
    }

    fn expire_pending(&mut self, now: f64) {
        let stale: Vec<(u32, u32)> = self
            .statuses
            .iter()
            .filter_map(|(item_id, status)| match status {
                RequestStatus::Pending {
                    request_id,
                    since_seconds,
                } if now - since_seconds > REPLY_TIMEOUT_SECONDS => Some((*item_id, *request_id)),
                _ => None,
            })
            .collect();
        for (item_id, request_id) in stale {
            self.pending.remove(&request_id);
            self.statuses
                .insert(item_id, RequestStatus::Failed(NO_REPLY_NOTE.to_owned()));
        }
    }

    fn release_slider_drags(&mut self, ui: &Ui, now: f64, frame: &mut PanelFrame) {
        if ui.is_mouse_down(MouseButton::Left) {
            return;
        }
        let released: Vec<(u32, f32)> = self.slider_drags.drain().collect();
        for (item_id, value) in released {
            self.values.insert(item_id, PanelValue::Number(value));
            self.invoke(item_id, PanelValue::Number(value), now, frame);
        }
    }

    pub(super) fn draw_status(&self, ui: &Ui, item_id: u32, failures_only: bool) {
        let Some(status) = self.statuses.get(&item_id) else {
            return;
        };
        if failures_only && !matches!(status, RequestStatus::Failed(_)) {
            return;
        }
        match status {
            RequestStatus::Pending { .. } => {
                note_line(ui, PENDING_NOTE, menu_palette().ink_muted);
            }
            RequestStatus::Done(message) if message.is_empty() => {}
            RequestStatus::Done(message) => note_line(ui, message, menu_palette().ink_muted),
            RequestStatus::Failed(message) if message.is_empty() => {
                note_line(ui, FAILED_NOTE, menu_palette().not_ready);
            }
            RequestStatus::Failed(message) => note_line(ui, message, menu_palette().not_ready),
        }
    }

    pub(super) fn invoke(
        &mut self,
        item_id: u32,
        value: PanelValue,
        now: f64,
        frame: &mut PanelFrame,
    ) {
        let request_id = self.next_request_id;
        self.next_request_id = self.next_request_id.wrapping_add(1).max(1);
        if let Some(RequestStatus::Pending {
            request_id: superseded,
            ..
        }) = self.statuses.get(&item_id)
        {
            self.pending.remove(superseded);
        }
        self.statuses.insert(
            item_id,
            RequestStatus::Pending {
                request_id,
                since_seconds: now,
            },
        );
        self.pending.insert(request_id, item_id);
        frame.invokes.push(crate::panels::PanelInvoke {
            request_id,
            item_id,
            value,
        });
    }
}
