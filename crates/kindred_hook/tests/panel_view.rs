use std::sync::{Mutex, MutexGuard};

use imgui::{Context, FontSource, Key, MouseButton};
use kindred_hook::menu_view::parts::SearchRows;
use kindred_hook::menu_view::{
    DrawnItem, PanelFrame, PanelLayout, PanelView, RequestStatus, add_menu_fonts, set_menu_theme,
    with_menu_look,
};
use kindred_hook::panels::{
    PanelInvoke, PanelItem, PanelPage, PanelReply, PanelSchema, PanelValue, ToOverlayEvent,
};
use kindred_ui_style::{FONT_SIZE_PX, KINDRED_THEME, font_bytes};

const DISPLAY_SIZE_PX: [f32; 2] = [1280.0, 1500.0];
const WINDOW_POSITION_PX: [f32; 2] = [16.0, 16.0];
const WINDOW_SIZE_PX: [f32; 2] = [360.0, 1400.0];
const FRAME_SECONDS: f32 = 1.0 / 60.0;
const PAST_REPLY_TIMEOUT_SECONDS: f32 = 11.0;
const HEADING: u32 = 1;
const BUTTON: u32 = 2;
const TOGGLE: u32 = 3;
const SLIDER_WHOLE: u32 = 4;
const SLIDER_DECIMAL: u32 = 5;
const CHOICE: u32 = 6;
const TEXT: u32 = 8;
const READOUT: u32 = 9;
const SEPARATOR: u32 = 10;
const LIST: u32 = 11;
const PAGE_CONTROLS: u32 = 100;
const PAGE_CARS: u32 = 101;
const MAX_FIRST_ROW_ID: u32 = 3;

static ONE_CONTEXT_AT_A_TIME: Mutex<()> = Mutex::new(());

struct Harness {
    context: Context,
    view: PanelView,
    pointer: [f32; 2],
    delta_seconds: f32,
    invokes: Vec<PanelInvoke>,
    _one_context: MutexGuard<'static, ()>,
}

impl Harness {
    fn new(layout: PanelLayout) -> Self {
        let guard = ONE_CONTEXT_AT_A_TIME
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        set_menu_theme(&KINDRED_THEME);
        let mut context = Context::create();
        context.set_ini_filename(None::<std::path::PathBuf>);
        context.fonts().add_font(&[FontSource::TtfData {
            data: font_bytes(),
            size_pixels: FONT_SIZE_PX,
            config: None,
        }]);
        add_menu_fonts(&mut context);
        let _ = context.fonts().build_rgba32_texture();
        Self {
            context,
            view: PanelView::new(layout),
            pointer: [900.0, 900.0],
            delta_seconds: FRAME_SECONDS,
            invokes: Vec::new(),
            _one_context: guard,
        }
    }

    fn with_schema(layout: PanelLayout) -> Self {
        let mut harness = Self::new(layout);
        harness.view.apply(vec![ToOverlayEvent::Schema(schema())]);
        harness.view.open_page(PAGE_CARS, true);
        harness.frames(3);
        harness
    }

    fn frame(&mut self) -> PanelFrame {
        let io = self.context.io_mut();
        io.display_size = DISPLAY_SIZE_PX;
        io.delta_time = self.delta_seconds;
        io.add_mouse_pos_event(self.pointer);
        let ui = self.context.new_frame();
        let view = &mut self.view;
        let frame = with_menu_look(ui, || {
            view.draw_window(ui, WINDOW_POSITION_PX, WINDOW_SIZE_PX)
        });
        let _ = self.context.render();
        self.invokes.extend(frame.invokes.iter().cloned());
        frame
    }

    fn frames(&mut self, count: usize) -> PanelFrame {
        let mut last = PanelFrame::default();
        for _ in 0..count {
            last = self.frame();
        }
        last
    }

    fn item(&mut self, item_id: u32) -> DrawnItem {
        self.frame()
            .drawn
            .into_iter()
            .find(|drawn| drawn.item_id == item_id)
            .unwrap_or_else(|| panic!("item {item_id} was not drawn"))
    }

    fn press(&mut self) {
        self.context
            .io_mut()
            .add_mouse_button_event(MouseButton::Left, true);
        self.frame();
    }

    fn release(&mut self) {
        self.context
            .io_mut()
            .add_mouse_button_event(MouseButton::Left, false);
        self.frames(2);
    }

    fn click(&mut self, at: [f32; 2]) {
        self.pointer = at;
        self.frames(2);
        self.press();
        self.release();
    }

    fn click_in(&mut self, item_id: u32, offset: [f32; 2]) {
        let item = self.item(item_id);
        self.click([item.min[0] + offset[0], item.min[1] + offset[1]]);
    }

    fn take_invokes(&mut self) -> Vec<PanelInvoke> {
        std::mem::take(&mut self.invokes)
    }
}

fn schema() -> PanelSchema {
    PanelSchema::new(
        1,
        vec![
            PanelPage::new(
                PAGE_CONTROLS,
                "Controls",
                vec![
                    PanelItem::heading(HEADING, "Player"),
                    PanelItem::button(BUTTON, "Heal"),
                    PanelItem::toggle(TOGGLE, "God mode", false),
                    PanelItem::slider(SLIDER_WHOLE, "Speed", 0.0, 10.0, 1.0),
                    PanelItem::slider(SLIDER_DECIMAL, "Gravity", 0.0, 2.0, 0.1),
                    PanelItem::choice(CHOICE, "Weather", &["Clear", "Rain", "Fog"]),
                    PanelItem::text(TEXT, "Name", 6),
                    PanelItem::readout(READOUT, "Frames"),
                    PanelItem::separator(SEPARATOR),
                ],
            ),
            PanelPage::new(
                PAGE_CARS,
                "Cars",
                vec![PanelItem::list(LIST, "Vehicles", true)],
            ),
        ],
    )
}

fn cars() -> Vec<(u32, String)> {
    (1..=40)
        .map(|id| (id, format!("Vehicle {id:02}")))
        .collect()
}

fn reply(request_id: u32, ok: bool, message: &str) -> ToOverlayEvent {
    ToOverlayEvent::Reply(PanelReply {
        request_id,
        ok,
        message: message.to_owned(),
    })
}

#[test]
fn nothing_is_drawn_before_a_schema_arrives() {
    let mut harness = Harness::new(PanelLayout::Sections);
    let frame = harness.frame();
    assert!(frame.drawn.is_empty());
    assert!(!harness.view.has_schema());
}

#[test]
fn every_item_kind_is_drawn_in_order_with_sections() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.view.apply(vec![ToOverlayEvent::ListEntries {
        item_id: LIST,
        entries: cars(),
    }]);
    let frame = harness.frames(2);
    let drawn: Vec<u32> = frame.drawn.iter().map(|item| item.item_id).collect();
    assert_eq!(
        drawn,
        vec![
            HEADING,
            BUTTON,
            TOGGLE,
            SLIDER_WHOLE,
            SLIDER_DECIMAL,
            CHOICE,
            TEXT,
            READOUT,
            SEPARATOR,
            LIST
        ]
    );
    for pair in frame.drawn.windows(2) {
        assert!(pair[1].min[1] >= pair[0].min[1], "items run down the page");
    }
}

#[test]
fn tabs_draw_only_the_page_in_front() {
    let mut harness = Harness::with_schema(PanelLayout::Tabs);
    let drawn: Vec<u32> = harness
        .frame()
        .drawn
        .iter()
        .map(|item| item.item_id)
        .collect();
    assert_eq!(drawn.first(), Some(&HEADING));
    assert!(!drawn.contains(&LIST));
    harness.view.show_page(PAGE_CARS);
    let drawn: Vec<u32> = harness
        .frame()
        .drawn
        .iter()
        .map(|item| item.item_id)
        .collect();
    assert_eq!(drawn, vec![LIST]);
}

#[test]
fn a_folded_section_hides_its_items() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.view.open_page(PAGE_CARS, false);
    let drawn: Vec<u32> = harness
        .frame()
        .drawn
        .iter()
        .map(|item| item.item_id)
        .collect();
    assert!(!drawn.contains(&LIST));
    assert!(drawn.contains(&BUTTON));
}

#[test]
fn a_button_press_invokes_once_and_waits_for_the_reply() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.click_in(BUTTON, [14.0, 10.0]);
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    assert_eq!(invokes[0].item_id, BUTTON);
    assert_eq!(invokes[0].value, PanelValue::Unit);
    let request_id = invokes[0].request_id;
    assert!(matches!(
        harness.view.status_of(BUTTON),
        Some(RequestStatus::Pending { .. })
    ));
    harness.click_in(BUTTON, [14.0, 10.0]);
    assert!(harness.take_invokes().is_empty(), "a pending button is off");
    harness.view.apply(vec![reply(request_id, true, "healed")]);
    assert_eq!(
        harness.view.status_of(BUTTON),
        Some(&RequestStatus::Done("healed".to_owned()))
    );
    harness.click_in(BUTTON, [14.0, 10.0]);
    assert_eq!(harness.take_invokes().len(), 1);
}

#[test]
fn a_refused_reply_shows_as_an_error_state() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.click_in(BUTTON, [14.0, 10.0]);
    let request_id = harness.take_invokes()[0].request_id;
    harness
        .view
        .apply(vec![reply(request_id, false, "not now")]);
    assert_eq!(
        harness.view.status_of(BUTTON),
        Some(&RequestStatus::Failed("not now".to_owned()))
    );
    harness.frames(2);
}

#[test]
fn a_reply_nobody_asked_for_is_ignored() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.view.apply(vec![reply(99, true, "stray")]);
    assert_eq!(harness.view.status_of(BUTTON), None);
}

#[test]
fn a_silent_game_times_out_as_no_reply() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.click_in(BUTTON, [14.0, 10.0]);
    harness.take_invokes();
    harness.delta_seconds = PAST_REPLY_TIMEOUT_SECONDS;
    harness.frames(2);
    assert_eq!(
        harness.view.status_of(BUTTON),
        Some(&RequestStatus::Failed("no reply".to_owned()))
    );
}

#[test]
fn a_toggle_flips_and_invokes_with_its_new_state() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.click_in(TOGGLE, [60.0, 10.0]);
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    assert_eq!(invokes[0].value, PanelValue::Bool(true));
    assert_eq!(harness.view.value_of(TOGGLE), Some(&PanelValue::Bool(true)));
    harness.view.apply(vec![ToOverlayEvent::Values(vec![(
        TOGGLE,
        PanelValue::Bool(false),
    )])]);
    harness.click_in(TOGGLE, [60.0, 10.0]);
    assert_eq!(harness.take_invokes()[0].value, PanelValue::Bool(true));
}

#[test]
fn a_choice_invokes_with_the_index_picked() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    let item = harness.item(CHOICE);
    harness.click([item.max[0] - 12.0, item.min[1] + 10.0]);
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    assert_eq!(invokes[0].value, PanelValue::Index(2));
}

#[test]
fn a_slider_invokes_once_when_the_pointer_lets_go() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    let item = harness.item(SLIDER_WHOLE);
    harness.pointer = [item.min[0] + 10.0, item.min[1] + 28.0];
    harness.frames(2);
    harness.press();
    harness.pointer = [item.min[0] + 8.0 + 136.0, item.min[1] + 28.0];
    harness.frames(3);
    assert!(
        harness.take_invokes().is_empty(),
        "no invoke while dragging"
    );
    harness.release();
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    assert_eq!(invokes[0].item_id, SLIDER_WHOLE);
    assert_eq!(invokes[0].value, PanelValue::Number(10.0));
}

#[test]
fn a_decimal_slider_sends_a_value_on_its_step() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    let item = harness.item(SLIDER_DECIMAL);
    harness.pointer = [item.min[0] + 10.0, item.min[1] + 28.0];
    harness.frames(2);
    harness.press();
    harness.pointer = [item.min[0] + 8.0 + 200.0, item.min[1] + 28.0];
    harness.frames(3);
    harness.release();
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    let PanelValue::Number(value) = invokes[0].value else {
        panic!("a number was expected");
    };
    assert!((value - 2.0).abs() < 1e-3, "value {value}");
}

#[test]
fn typed_text_goes_out_on_enter_cut_to_its_length() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.click_in(TEXT, [140.0, 11.0]);
    for character in "abcdefghij".chars() {
        harness.context.io_mut().add_input_character(character);
    }
    harness.frames(2);
    assert!(
        harness.take_invokes().is_empty(),
        "typing alone sends nothing"
    );
    harness.context.io_mut().add_key_event(Key::Enter, true);
    harness.frames(2);
    harness.context.io_mut().add_key_event(Key::Enter, false);
    harness.frames(2);
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    assert_eq!(invokes[0].value, PanelValue::Text("abcdef".to_owned()));
}

#[test]
fn a_clicked_list_row_invokes_with_its_entry_id() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.view.apply(vec![ToOverlayEvent::ListEntries {
        item_id: LIST,
        entries: cars(),
    }]);
    assert_eq!(harness.view.list_len(LIST), 40);
    harness.click_in(LIST, [80.0, 70.0]);
    let invokes = harness.take_invokes();
    assert_eq!(invokes.len(), 1);
    let PanelValue::Index(entry) = invokes[0].value else {
        panic!("an index was expected");
    };
    assert!((1..=MAX_FIRST_ROW_ID).contains(&entry), "entry {entry}");
    assert_eq!(harness.view.value_of(LIST), Some(&PanelValue::Index(entry)));
}

#[test]
fn live_values_reach_a_readout_and_a_new_schema_keeps_what_still_exists() {
    let mut harness = Harness::with_schema(PanelLayout::Sections);
    harness.view.apply(vec![ToOverlayEvent::Values(vec![
        (READOUT, PanelValue::Text("42".to_owned())),
        (TOGGLE, PanelValue::Bool(true)),
        (500, PanelValue::Unit),
    ])]);
    assert_eq!(
        harness.view.value_of(READOUT),
        Some(&PanelValue::Text("42".to_owned()))
    );
    let mut next = schema();
    next.revision = 2;
    next.pages[0].items.retain(|item| item.id != TOGGLE);
    harness.view.apply(vec![ToOverlayEvent::Schema(next)]);
    assert_eq!(harness.view.value_of(TOGGLE), None);
    assert_eq!(
        harness.view.value_of(READOUT),
        Some(&PanelValue::Text("42".to_owned()))
    );
    assert_eq!(harness.view.schema().map(|found| found.revision), Some(2));
    harness.frames(2);
}

#[test]
fn a_list_filter_matches_without_regard_to_case() {
    let mut rows = SearchRows::default();
    rows.replace(vec![
        (1, "Sultan RS".to_owned()),
        (2, "Banshee".to_owned()),
        (3, "sultan classic".to_owned()),
    ]);
    rows.refilter("");
    assert_eq!(rows.shown_count(), 3);
    rows.refilter("SULTAN");
    assert_eq!(rows.shown_count(), 2);
    rows.refilter("zzz");
    assert_eq!(rows.shown_count(), 0);
    assert_eq!(rows.len(), 3);
    rows.replace(Vec::new());
    rows.refilter("zzz");
    assert!(rows.is_empty());
}
