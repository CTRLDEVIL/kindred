#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelMark {
    None,
    Square,
    Diamond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowStyle {
    None,
    Offset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelCase {
    SpacedCapitals,
    Sentence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisabledLook {
    Hatched,
    Dimmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleRule {
    Double,
    Single,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarTitleFont {
    Light,
    Serif,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarTitleStyle {
    pub font: BarTitleFont,
    pub case: LabelCase,
    pub spacing_em: f32,
    pub size_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlStyle {
    pub bar_title: BarTitleStyle,
    pub label_mark: LabelMark,
    pub shadow: ShadowStyle,
    pub label_case: LabelCase,
    pub disabled_look: DisabledLook,
    pub title_rule: TitleRule,
    pub filled_buttons: bool,
    pub corner_radius_px: f32,
    pub border_width_px: f32,
    pub padding_scale: f32,
    pub row_height_scale: f32,
}

impl BarTitleStyle {
    pub fn title_text(&self, text: &str) -> String {
        if self.case == LabelCase::SpacedCapitals {
            text.to_uppercase()
        } else {
            text.to_owned()
        }
    }
}

impl ControlStyle {
    pub fn shows_shadow(&self) -> bool {
        self.shadow == ShadowStyle::Offset
    }

    pub fn shows_hatching(&self) -> bool {
        self.disabled_look == DisabledLook::Hatched
    }

    pub fn has_mark(&self) -> bool {
        self.label_mark != LabelMark::None
    }

    pub fn is_spaced_capitals(&self) -> bool {
        self.label_case == LabelCase::SpacedCapitals
    }

    pub fn label_text(&self, text: &str) -> String {
        if self.is_spaced_capitals() {
            text.to_uppercase()
        } else {
            text.to_owned()
        }
    }

    pub fn label_spacing_em(&self, spaced_em: f32) -> f32 {
        if self.is_spaced_capitals() {
            spaced_em
        } else {
            0.0
        }
    }
}
