use kindred_hook::diagnostics::log_line;
use kindred_hook::panels::{PanelValue, ToGameEvent, panel_hub};

use crate::demo_game::DemoGame;
use crate::demo_game::demo_ids::*;

const FRAMES_PER_READOUT: u64 = 30;
const ACTION_OK_MESSAGE: &str = "";

impl DemoGame {
    pub(super) fn pump_panels(&mut self) {
        let hub = panel_hub();
        for event in hub.take_events() {
            let invoke = match event {
                ToGameEvent::Invoke(invoke) => invoke,
                ToGameEvent::PanelOpen(open) => {
                    log_line(&format!("demo game: PanelOpen({open})"));
                    continue;
                }
                _ => continue,
            };
            let action = describe_action(invoke.item_id, &invoke.value);
            hub.reply(invoke.request_id, true, ACTION_OK_MESSAGE);
            hub.push_values(vec![(ITEM_LAST_ACTION, PanelValue::Text(action))]);
        }
        if self.frames.is_multiple_of(FRAMES_PER_READOUT) {
            hub.push_values(vec![(
                ITEM_FRAMES,
                PanelValue::Text(self.frames.to_string()),
            )]);
        }
    }
}

fn describe_action(item_id: u32, value: &PanelValue) -> String {
    let name = match item_id {
        ITEM_GOD_MODE => "god mode",
        ITEM_HEAL => "heal",
        ITEM_SPEED => "speed",
        ITEM_GRAVITY => "gravity",
        ITEM_WEATHER => "weather",
        ITEM_NAME => "name",
        ITEM_VEHICLES => "vehicle",
        _ => "item",
    };
    match value {
        PanelValue::Unit => name.to_owned(),
        other => format!("{name} {}", other.as_display_text()),
    }
}
