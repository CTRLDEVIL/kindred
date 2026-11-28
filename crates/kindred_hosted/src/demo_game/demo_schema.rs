use kindred_hook::panels::{PanelHub, PanelItem, PanelPage, PanelSchema, PanelValue};

use crate::demo_game::demo_ids::*;

const NAME_MAX_LEN: u32 = 24;
const SPEED_MAX: f32 = 10.0;
const GRAVITY_MAX: f32 = 2.0;
const GRAVITY_STEP: f32 = 0.1;
const WEATHERS: [&str; 3] = ["Clear", "Rain", "Fog"];

pub(super) fn register_demo_schema(hub: &PanelHub) {
    let basics = PanelPage::new(
        PAGE_BASICS,
        "Basics",
        vec![
            PanelItem::heading(ITEM_BASICS_HEADING, "Player"),
            PanelItem::toggle(ITEM_GOD_MODE, "God mode", false),
            PanelItem::button(ITEM_HEAL, "Heal"),
            PanelItem::slider(ITEM_SPEED, "Speed", 0.0, SPEED_MAX, 1.0),
            PanelItem::slider(ITEM_GRAVITY, "Gravity", 0.0, GRAVITY_MAX, GRAVITY_STEP),
            PanelItem::choice(ITEM_WEATHER, "Weather", &WEATHERS),
            PanelItem::text(ITEM_NAME, "Name", NAME_MAX_LEN),
            PanelItem::separator(ITEM_SEPARATOR),
            PanelItem::readout(ITEM_FRAMES, "Frames"),
            PanelItem::readout(ITEM_LAST_ACTION, "Last"),
        ],
    );
    let vehicles = PanelPage::new(
        PAGE_VEHICLES,
        "Cars",
        vec![PanelItem::list(ITEM_VEHICLES, "Vehicles", true)],
    );
    hub.set_schema(PanelSchema::new(SCHEMA_REVISION, vec![basics, vehicles]));
    hub.push_list_entries(
        ITEM_VEHICLES,
        (1..=VEHICLE_COUNT)
            .map(|number| (number, format!("Vehicle {number:02}")))
            .collect(),
    );
    hub.push_values(vec![
        (ITEM_NAME, PanelValue::Text("Player".to_owned())),
        (ITEM_LAST_ACTION, PanelValue::Text("none".to_owned())),
    ]);
}
