use imgui::Ui;

use crate::menu_view::menu_theme::menu_palette;
use crate::menu_view::parts::{
    choice_line, double_rule, fact_line, line_button, sub_heading, switch_line,
};
use crate::menu_view::{DrawnItem, PanelFrame, PanelView};
use crate::panels::{PanelItem, PanelItemKind, PanelValue};

impl PanelView {
    pub(super) fn draw_item(
        &mut self,
        ui: &Ui,
        item: &PanelItem,
        now: f64,
        frame: &mut PanelFrame,
    ) {
        let _id = ui.push_id_usize(item.id as usize);
        let min = ui.cursor_screen_pos();
        let width = ui.content_region_avail()[0];
        match &item.kind {
            PanelItemKind::Heading => sub_heading(ui, &item.label),
            PanelItemKind::Separator => double_rule(ui),
            PanelItemKind::Readout => {
                let text = self
                    .values
                    .get(&item.id)
                    .map(PanelValue::as_display_text)
                    .unwrap_or_default();
                fact_line(ui, &item.label, &text, menu_palette().ink);
            }
            PanelItemKind::Button => {
                let enabled = !self.is_pending(item.id);
                if line_button(ui, &item.label, false, enabled) {
                    self.invoke(item.id, PanelValue::Unit, now, frame);
                }
            }
            PanelItemKind::Toggle(initial) => {
                let mut on = match self.values.get(&item.id) {
                    Some(PanelValue::Bool(current)) => *current,
                    _ => *initial,
                };
                if switch_line(ui, &item.label, &mut on) {
                    self.values.insert(item.id, PanelValue::Bool(on));
                    self.invoke(item.id, PanelValue::Bool(on), now, frame);
                }
            }
            PanelItemKind::Choice { options } => {
                let current = match self.values.get(&item.id) {
                    Some(PanelValue::Index(index)) => Some(*index as usize),
                    _ => None,
                };
                let words: Vec<&str> = options.iter().map(String::as_str).collect();
                if let Some(index) = choice_line(ui, &item.label, &words, current) {
                    let index = u32::try_from(index).unwrap_or(u32::MAX);
                    self.values.insert(item.id, PanelValue::Index(index));
                    self.invoke(item.id, PanelValue::Index(index), now, frame);
                }
            }
            PanelItemKind::Slider { min, max, step } => {
                self.draw_slider(ui, item, (*min, *max, *step));
            }
            PanelItemKind::List { searchable } => {
                self.draw_list(ui, item, *searchable, now, frame);
            }
            PanelItemKind::Text { max_len } => self.draw_text(ui, item, *max_len, now, frame),
        }
        if item.kind.takes_input() {
            let toggle = matches!(item.kind, PanelItemKind::Toggle(_));
            self.draw_status(ui, item.id, toggle);
        }
        frame.drawn.push(DrawnItem {
            item_id: item.id,
            min,
            max: [min[0] + width, ui.cursor_screen_pos()[1]],
        });
    }
}
