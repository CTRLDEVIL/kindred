use kindred_panel_wire::ItemKind;

#[derive(Debug, Clone, PartialEq)]
pub enum PanelItemKind {
    Heading,
    Button,
    Toggle(bool),
    Slider { min: f32, max: f32, step: f32 },
    Choice { options: Vec<String> },
    List { searchable: bool },
    Text { max_len: u32 },
    Readout,
    Separator,
}

impl PanelItemKind {
    pub fn from_wire(kind: &ItemKind<'_>) -> Self {
        match kind {
            ItemKind::Heading => Self::Heading,
            ItemKind::Button => Self::Button,
            ItemKind::Toggle(on) => Self::Toggle(*on),
            ItemKind::Slider { min, max, step } => Self::Slider {
                min: *min,
                max: *max,
                step: *step,
            },
            ItemKind::Choice { options } => Self::Choice {
                options: options.iter().map(|option| (*option).to_owned()).collect(),
            },
            ItemKind::List { searchable } => Self::List {
                searchable: *searchable,
            },
            ItemKind::Text { max_len } => Self::Text { max_len: *max_len },
            ItemKind::Readout => Self::Readout,
            ItemKind::Separator => Self::Separator,
        }
    }

    pub fn takes_input(&self) -> bool {
        !matches!(self, Self::Heading | Self::Readout | Self::Separator)
    }
}
