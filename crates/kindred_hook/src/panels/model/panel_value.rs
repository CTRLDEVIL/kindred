use kindred_panel_wire::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum PanelValue {
    Unit,
    Bool(bool),
    Number(f32),
    Index(u32),
    Text(String),
}

impl PanelValue {
    pub fn from_wire(value: &Value<'_>) -> Self {
        match value {
            Value::Unit => Self::Unit,
            Value::Bool(flag) => Self::Bool(*flag),
            Value::Number(number) => Self::Number(*number),
            Value::Index(index) => Self::Index(*index),
            Value::Text(text) => Self::Text((*text).to_owned()),
        }
    }

    pub fn as_wire(&self) -> Value<'_> {
        match self {
            Self::Unit => Value::Unit,
            Self::Bool(flag) => Value::Bool(*flag),
            Self::Number(number) => Value::Number(*number),
            Self::Index(index) => Value::Index(*index),
            Self::Text(text) => Value::Text(text),
        }
    }

    pub fn as_display_text(&self) -> String {
        match self {
            Self::Unit => String::new(),
            Self::Bool(true) => "on".to_owned(),
            Self::Bool(false) => "off".to_owned(),
            Self::Number(number) => format!("{number}"),
            Self::Index(index) => index.to_string(),
            Self::Text(text) => text.clone(),
        }
    }
}
