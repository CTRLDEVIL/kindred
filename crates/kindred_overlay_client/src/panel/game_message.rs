use kindred_panel_wire::{Hello, Invoke, ToGame, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum GameValue {
    Unit,
    Bool(bool),
    Number(f32),
    Index(u32),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameMessage {
    Hello(Hello),
    Invoke {
        request_id: u32,
        item_id: u32,
        value: GameValue,
    },
    PanelOpen(bool),
}

impl From<Value<'_>> for GameValue {
    fn from(value: Value<'_>) -> Self {
        match value {
            Value::Unit => Self::Unit,
            Value::Bool(flag) => Self::Bool(flag),
            Value::Number(number) => Self::Number(number),
            Value::Index(index) => Self::Index(index),
            Value::Text(text) => Self::Text(text.to_owned()),
        }
    }
}

impl From<ToGame<'_>> for GameMessage {
    fn from(message: ToGame<'_>) -> Self {
        match message {
            ToGame::Hello(hello) => Self::Hello(hello),
            ToGame::Invoke(Invoke {
                request_id,
                item_id,
                value,
            }) => Self::Invoke {
                request_id,
                item_id,
                value: value.into(),
            },
            ToGame::PanelOpen(open) => Self::PanelOpen(open.0),
        }
    }
}
