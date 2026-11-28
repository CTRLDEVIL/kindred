use std::collections::HashSet;

use crate::menu_view::{PanelView, RequestStatus};
use crate::panels::{PanelItemKind, PanelReply, PanelSchema, PanelValue, ToOverlayEvent};

impl PanelView {
    pub fn apply(&mut self, events: Vec<ToOverlayEvent>) {
        for event in events {
            match event {
                ToOverlayEvent::Schema(schema) => self.apply_schema(schema),
                ToOverlayEvent::Values(values) => {
                    for (item_id, value) in values {
                        self.apply_value(item_id, value);
                    }
                }
                ToOverlayEvent::ListEntries { item_id, entries } => {
                    self.lists.entry(item_id).or_default().replace(entries);
                }
                ToOverlayEvent::Reply(reply) => self.apply_reply(reply),
            }
        }
    }

    fn apply_schema(&mut self, schema: PanelSchema) {
        let page_ids: HashSet<u32> = schema.pages.iter().map(|page| page.id).collect();
        let item_ids: HashSet<u32> = schema
            .pages
            .iter()
            .flat_map(|page| page.items.iter().map(|item| item.id))
            .collect();
        self.open_pages.retain(|id| page_ids.contains(id));
        if self.open_pages.is_empty()
            && let Some(first) = schema.pages.first()
        {
            self.open_pages.insert(first.id);
        }
        if !self.active_page.is_some_and(|id| page_ids.contains(&id)) {
            self.active_page = schema.pages.first().map(|page| page.id);
        }
        self.values.retain(|id, _| item_ids.contains(id));
        self.lists.retain(|id, _| item_ids.contains(id));
        self.filters.retain(|id, _| item_ids.contains(id));
        self.drafts.retain(|id, _| item_ids.contains(id));
        self.statuses.retain(|id, _| item_ids.contains(id));
        self.slider_drags.retain(|id, _| item_ids.contains(id));
        self.pending.retain(|_, item| item_ids.contains(item));
        self.schema = Some(schema);
    }

    fn apply_value(&mut self, item_id: u32, value: PanelValue) {
        let is_text_field = self
            .schema
            .as_ref()
            .and_then(|schema| schema.find_item(item_id))
            .is_some_and(|item| matches!(item.kind, PanelItemKind::Text { .. }));
        if is_text_field && let PanelValue::Text(text) = &value {
            self.drafts.insert(item_id, text.clone());
        }
        self.slider_drags.remove(&item_id);
        self.values.insert(item_id, value);
    }

    fn apply_reply(&mut self, reply: PanelReply) {
        let Some(item_id) = self.pending.remove(&reply.request_id) else {
            return;
        };
        let status = if reply.ok {
            RequestStatus::Done(reply.message)
        } else {
            RequestStatus::Failed(reply.message)
        };
        self.statuses.insert(item_id, status);
    }
}
