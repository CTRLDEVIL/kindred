use kindred_panel_wire::{
    Hello, Invoke, Item, ItemKind, ListEntries, PROTOCOL_VERSION, Page, PanelOpen, Reply, Schema,
    ToGame, ToOverlay, Value, Values, decode_frame, encode_frame_to_vec,
};
use serde::{Deserialize, Serialize};

fn round_trip<'a, T>(message: &T, scratch: &'a mut Vec<u8>)
where
    T: Serialize + Deserialize<'a> + PartialEq + std::fmt::Debug,
{
    *scratch = encode_frame_to_vec(message).expect("encodes");
    let (decoded, used) = decode_frame::<T>(scratch).expect("decodes");
    assert_eq!(&decoded, message);
    assert_eq!(used, scratch.len());
}

fn sample_schema() -> Schema<'static> {
    let kinds = [
        ItemKind::Heading,
        ItemKind::Button,
        ItemKind::Toggle(true),
        ItemKind::Slider {
            min: 0.0,
            max: 10.0,
            step: 0.5,
        },
        ItemKind::Choice {
            options: vec!["one", "two"],
        },
        ItemKind::List { searchable: true },
        ItemKind::Text { max_len: 32 },
        ItemKind::Readout,
        ItemKind::Separator,
    ];
    let items = kinds
        .into_iter()
        .zip(1u32..)
        .map(|(kind, id)| Item {
            id,
            label: "label",
            kind,
        })
        .collect();
    Schema {
        protocol: PROTOCOL_VERSION,
        revision: 7,
        pages: vec![Page {
            id: 1,
            title: "Cheats",
            items,
        }],
    }
}

#[test]
fn protocol_version_is_one() {
    assert_eq!(PROTOCOL_VERSION, 1);
    assert_eq!(Hello::CURRENT.protocol, 1);
}

#[test]
fn schema_round_trips() {
    let mut scratch = Vec::new();
    round_trip(&sample_schema(), &mut scratch);
    round_trip(&ToOverlay::Schema(sample_schema()), &mut scratch);
}

#[test]
fn every_value_round_trips() {
    let values = [
        Value::Unit,
        Value::Bool(true),
        Value::Number(1.5),
        Value::Index(9),
        Value::Text("hello"),
    ];
    let mut scratch = Vec::new();
    for value in values {
        round_trip(&value, &mut scratch);
    }
    round_trip(
        &ToOverlay::Values(Values(
            values
                .into_iter()
                .zip(1u32..)
                .map(|(v, id)| (id, v))
                .collect(),
        )),
        &mut scratch,
    );
}

#[test]
fn list_entries_round_trip() {
    let message = ToOverlay::ListEntries(ListEntries {
        item_id: 4,
        entries: vec![(1, "Car"), (2, "Boat")],
    });
    round_trip(&message, &mut Vec::new());
}

#[test]
fn reply_round_trips() {
    let message = ToOverlay::Reply(Reply {
        request_id: 3,
        ok: false,
        message: "no",
    });
    round_trip(&message, &mut Vec::new());
}

#[test]
fn overlay_messages_round_trip() {
    let mut scratch = Vec::new();
    round_trip(&ToGame::Hello(Hello::CURRENT), &mut scratch);
    round_trip(&ToGame::PanelOpen(PanelOpen(true)), &mut scratch);
    round_trip(
        &ToGame::Invoke(Invoke {
            request_id: 5,
            item_id: 2,
            value: Value::Text("x"),
        }),
        &mut scratch,
    );
}
