use imgui::{ListClipper, Ui};

use crate::menu_view::menu_theme::menu_palette;
use crate::menu_view::parts::{field_line, menu_row, note_line};

const NO_ENTRIES_NOTE: &str = "nothing here";

#[derive(Debug)]
struct SearchRow {
    id: u32,
    label: String,
    lower: String,
}

/// The entries of a list that can be searched, with the matches for the last filter kept so a long list is
/// not scanned again every frame.
#[derive(Debug, Default)]
pub struct SearchRows {
    rows: Vec<SearchRow>,
    shown: Vec<usize>,
    shown_for: Option<String>,
}

impl SearchRows {
    pub fn replace(&mut self, entries: Vec<(u32, String)>) {
        self.rows = entries
            .into_iter()
            .map(|(id, label)| SearchRow {
                lower: label.to_lowercase(),
                id,
                label,
            })
            .collect();
        self.shown_for = None;
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn shown_count(&self) -> usize {
        self.shown.len()
    }

    pub fn refilter(&mut self, filter: &str) {
        let lower = filter.to_lowercase();
        if self.shown_for.as_deref() == Some(lower.as_str()) {
            return;
        }
        self.shown = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.lower.contains(&lower))
            .map(|(index, _)| index)
            .collect();
        self.shown_for = Some(lower);
    }
}

/// A list of entries in a scrolling box, with a filter field above it when `searchable`. Only the rows in view
/// are drawn, so a list of thousands stays cheap. Returns the id of the entry clicked, if any.
pub fn searchable_list(
    ui: &Ui,
    key: &str,
    searchable: bool,
    filter: &mut String,
    rows: &mut SearchRows,
    selected: Option<u32>,
    height: f32,
) -> Option<u32> {
    if searchable {
        field_line(ui, key, filter);
        rows.refilter(filter);
    } else {
        rows.refilter("");
    }
    if rows.shown.is_empty() {
        note_line(ui, NO_ENTRIES_NOTE, menu_palette().ink_muted);
        return None;
    }
    let mut picked = None;
    ui.child_window("##entries")
        .size([0.0, height])
        .border(false)
        .build(|| {
            let count = i32::try_from(rows.shown.len()).unwrap_or(i32::MAX);
            let mut clipper = ListClipper::new(count).begin(ui);
            while clipper.step() {
                for position in clipper.display_start()..clipper.display_end() {
                    let Some(row) = usize::try_from(position)
                        .ok()
                        .and_then(|at| rows.shown.get(at))
                        .and_then(|index| rows.rows.get(*index))
                    else {
                        continue;
                    };
                    let _id = ui.push_id_usize(row.id as usize);
                    if menu_row(ui, &row.label, None, selected == Some(row.id), true) {
                        picked = Some(row.id);
                    }
                }
            }
        });
    picked
}
