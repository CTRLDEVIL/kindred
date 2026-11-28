use imgui::{Context, FontSource, TextureId};
use kindred_hook::menu_view::{
    PanelLayout, PanelView, RequestStatus, add_menu_fonts, set_menu_theme, with_menu_look,
};
use kindred_hook::panels::{
    PanelItem, PanelPage, PanelReply, PanelSchema, PanelValue, ToOverlayEvent,
};
use kindred_ui_style::{FONT_SIZE_PX, KINDRED_THEME, font_bytes};

#[path = "snapshot_canvas/mod.rs"]
mod snapshot_canvas;

use snapshot_canvas::{Canvas, FONT_TEXTURE_ID, FontTexture};

const CANVAS_SIZE_PX: [usize; 2] = [900, 1000];
const WINDOW_POSITION_PX: [f32; 2] = [16.0, 16.0];
const WINDOW_SIZE_PX: [f32; 2] = [360.0, 960.0];
const SNAPSHOT_FOLDER: &str = "panel-snapshots";
const FRAME_SECONDS: f32 = 1.0 / 60.0;
const FRAMES_PER_SCENE: usize = 4;
const AWAY_POINTER_PX: [f32; 2] = [880.0, 980.0];
const PAGE_CONTROLS: u32 = 100;
const PAGE_CARS: u32 = 101;
const ITEM_BUTTON: u32 = 2;
const ITEM_TOGGLE: u32 = 3;
const ITEM_LIST: u32 = 11;
const ITEM_NAME: u32 = 8;
const ITEM_CHOICE: u32 = 6;
const ITEM_SLIDER: u32 = 4;
const ITEM_READOUT: u32 = 9;
const PENDING_REQUEST_ID: u32 = 1;
const FAILED_REQUEST_ID: u32 = 2;

struct Scene {
    name: &'static str,
    layout: PanelLayout,
    show_cars: bool,
}

fn schema() -> PanelSchema {
    PanelSchema::new(
        1,
        vec![
            PanelPage::new(
                PAGE_CONTROLS,
                "Controls",
                vec![
                    PanelItem::heading(1, "Player"),
                    PanelItem::button(ITEM_BUTTON, "Heal"),
                    PanelItem::toggle(ITEM_TOGGLE, "God mode", false),
                    PanelItem::slider(ITEM_SLIDER, "Speed", 0.0, 10.0, 1.0),
                    PanelItem::slider(5, "Gravity", 0.0, 2.0, 0.1),
                    PanelItem::choice(ITEM_CHOICE, "Weather", &["Clear", "Rain", "Fog"]),
                    PanelItem::text(ITEM_NAME, "Name", 24),
                    PanelItem::separator(10),
                    PanelItem::readout(ITEM_READOUT, "Frames"),
                ],
            ),
            PanelPage::new(
                PAGE_CARS,
                "Cars",
                vec![PanelItem::list(ITEM_LIST, "Vehicles", true)],
            ),
        ],
    )
}

fn events() -> Vec<ToOverlayEvent> {
    vec![
        ToOverlayEvent::Schema(schema()),
        ToOverlayEvent::Values(vec![
            (ITEM_TOGGLE, PanelValue::Bool(true)),
            (ITEM_SLIDER, PanelValue::Number(7.0)),
            (ITEM_CHOICE, PanelValue::Index(1)),
            (ITEM_NAME, PanelValue::Text("Player".to_owned())),
            (ITEM_READOUT, PanelValue::Text("1204".to_owned())),
            (ITEM_LIST, PanelValue::Index(3)),
        ]),
        ToOverlayEvent::ListEntries {
            item_id: ITEM_LIST,
            entries: (1..=40)
                .map(|id| (id, format!("Vehicle {id:02}")))
                .collect(),
        },
    ]
}

#[test]
fn the_panels_render_in_the_launcher_look() {
    set_menu_theme(&KINDRED_THEME);
    let scenes = [
        Scene {
            name: "panels-sections",
            layout: PanelLayout::Sections,
            show_cars: true,
        },
        Scene {
            name: "panels-tabs",
            layout: PanelLayout::Tabs,
            show_cars: false,
        },
        Scene {
            name: "panels-tabs-cars",
            layout: PanelLayout::Tabs,
            show_cars: true,
        },
    ];
    let mut context = Context::create();
    context.set_ini_filename(None::<std::path::PathBuf>);
    context.fonts().add_font(&[FontSource::TtfData {
        data: font_bytes(),
        size_pixels: FONT_SIZE_PX,
        config: None,
    }]);
    add_menu_fonts(&mut context);
    let font = {
        let atlas = context.fonts();
        let texture = atlas.build_rgba32_texture();
        FontTexture {
            width: texture.width as usize,
            height: texture.height as usize,
            rgba: texture.data.to_vec(),
        }
    };
    context.fonts().tex_id = TextureId::new(FONT_TEXTURE_ID);
    for scene in &scenes {
        render_scene(&mut context, &font, scene);
    }
}

fn render_scene(context: &mut Context, font: &FontTexture, scene: &Scene) {
    let mut view = PanelView::new(scene.layout);
    view.apply(events());
    view.open_page(PAGE_CARS, scene.show_cars);
    if scene.show_cars {
        view.show_page(PAGE_CARS);
    }
    let mut canvas = Canvas::new(CANVAS_SIZE_PX);
    let mut invokes_made = false;
    for frame in 0..FRAMES_PER_SCENE {
        let io = context.io_mut();
        io.display_size = [CANVAS_SIZE_PX[0] as f32, CANVAS_SIZE_PX[1] as f32];
        io.delta_time = FRAME_SECONDS;
        io.add_mouse_pos_event(AWAY_POINTER_PX);
        let ui = context.new_frame();
        with_menu_look(ui, || {
            view.draw_window(ui, WINDOW_POSITION_PX, WINDOW_SIZE_PX);
        });
        let draw_data = context.render();
        if frame + 1 == FRAMES_PER_SCENE {
            canvas.draw(draw_data, font);
        }
        if frame == 0 && !invokes_made {
            invokes_made = true;
            view.apply(vec![
                ToOverlayEvent::Reply(PanelReply {
                    request_id: FAILED_REQUEST_ID,
                    ok: false,
                    message: "not now".to_owned(),
                }),
                ToOverlayEvent::Reply(PanelReply {
                    request_id: PENDING_REQUEST_ID,
                    ok: true,
                    message: String::new(),
                }),
            ]);
        }
    }
    assert!(matches!(
        view.status_of(ITEM_BUTTON),
        None | Some(RequestStatus::Done(_))
    ));
    canvas.save(SNAPSHOT_FOLDER, scene.name);
}
