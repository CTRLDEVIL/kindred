use imgui::Ui;
use kindred_ui_style::ControlLook;

use crate::menu_view::menu_sizes::PANEL_LIST_HEIGHT_PX;
use crate::menu_view::panel_view::slider_scale::SliderScale;
use crate::menu_view::panel_view::{SLIDER_CELLS, TEXT_ITEM_MAX_CHARS};
use crate::menu_view::parts::{
    MeterStep, meter_line, searchable_list, sub_heading, text_input_line,
};
use crate::menu_view::{PanelFrame, PanelView};
use crate::panels::{PanelItem, PanelValue};

const LIST_FILTER_KEY: &str = "filter";

impl PanelView {
    pub(super) fn draw_slider(&mut self, ui: &Ui, item: &PanelItem, range: (f32, f32, f32)) {
        let scale = SliderScale::new(range.0, range.1, range.2);
        let value = self
            .slider_drags
            .get(&item.id)
            .copied()
            .or(match self.values.get(&item.id) {
                Some(PanelValue::Number(number)) => Some(*number),
                _ => None,
            })
            .unwrap_or(range.0);
        let mut tick = scale.tick_for(value);
        let label = if scale.is_whole() {
            item.label.clone()
        } else {
            format!("{}  {}", item.label, scale.describe(scale.value_at(tick)))
        };
        let (low, high) = scale.tick_range();
        let cells = u32::try_from(high - low)
            .unwrap_or(1)
            .clamp(1, SLIDER_CELLS);
        let changed = meter_line(
            ui,
            &label,
            &mut tick,
            (low, high),
            cells,
            MeterStep::Exact,
            "",
            ControlLook::Editable,
        );
        if changed {
            self.slider_drags.insert(item.id, scale.value_at(tick));
        }
    }

    pub(super) fn draw_list(
        &mut self,
        ui: &Ui,
        item: &PanelItem,
        searchable: bool,
        now: f64,
        frame: &mut PanelFrame,
    ) {
        sub_heading(ui, &item.label);
        let selected = match self.values.get(&item.id) {
            Some(PanelValue::Index(entry)) => Some(*entry),
            _ => None,
        };
        let rows = self.lists.entry(item.id).or_default();
        let filter = self.filters.entry(item.id).or_default();
        let picked = searchable_list(
            ui,
            LIST_FILTER_KEY,
            searchable,
            filter,
            rows,
            selected,
            PANEL_LIST_HEIGHT_PX,
        );
        if let Some(entry) = picked {
            self.values.insert(item.id, PanelValue::Index(entry));
            self.invoke(item.id, PanelValue::Index(entry), now, frame);
        }
    }

    pub(super) fn draw_text(
        &mut self,
        ui: &Ui,
        item: &PanelItem,
        max_len: u32,
        now: f64,
        frame: &mut PanelFrame,
    ) {
        let limit = max_len.clamp(1, TEXT_ITEM_MAX_CHARS) as usize;
        let initial = match self.values.get(&item.id) {
            Some(PanelValue::Text(text)) => text.clone(),
            _ => String::new(),
        };
        let draft = self.drafts.entry(item.id).or_insert(initial);
        let submitted = text_input_line(ui, &item.label, draft);
        if let Some((cut, _)) = draft.char_indices().nth(limit) {
            draft.truncate(cut);
        }
        if submitted {
            let text = draft.clone();
            self.values.insert(item.id, PanelValue::Text(text.clone()));
            self.invoke(item.id, PanelValue::Text(text), now, frame);
        }
    }
}
