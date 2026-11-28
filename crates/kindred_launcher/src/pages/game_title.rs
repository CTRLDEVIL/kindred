use eframe::egui::text::LayoutJob;
use eframe::egui::{Color32, FontId};

use kindred_ui_style::TitleFace;

use crate::parts::spaced_job;
use crate::style::{light_family, serif_family, title_family_or};

const SPACED_TITLE_LETTER_SPACING_EM: f32 = 0.26;

pub fn game_title_job(
    name: &str,
    face: TitleFace,
    serif_size: f32,
    caps_size: f32,
    color: Color32,
    extra_letter_spacing: f32,
) -> LayoutJob {
    let mut job = match face {
        TitleFace::Serif => spaced_job(
            name,
            FontId::new(serif_size, title_family_or(serif_family())),
            color,
            0.0,
        ),
        TitleFace::SpacedCapitals => spaced_job(
            &name.to_uppercase(),
            FontId::new(caps_size, title_family_or(light_family())),
            color,
            SPACED_TITLE_LETTER_SPACING_EM,
        ),
    };
    for section in &mut job.sections {
        section.format.extra_letter_spacing += extra_letter_spacing;
    }
    job
}
