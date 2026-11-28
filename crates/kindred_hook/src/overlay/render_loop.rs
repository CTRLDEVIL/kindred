use std::sync::atomic::{AtomicBool, Ordering};

use hudhook::imgui::{Context, Io, Ui};
use hudhook::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use hudhook::{BeforeWndProc, ImguiRenderLoop, MessageFilter, RenderContext};

use crate::build_gate::{GateError, VerifiedBuild};
use crate::diagnostics::log_line;
use crate::hud_guard::HudGuard;
use crate::menu::GameMenu;
use crate::menu_view::{
    MenuState, PANEL_COLUMN_LEFT_PX, PANEL_WINDOW_SIZE_PX, PanelLayout, PanelView,
    draw_menu_window, watch_area_changes, with_menu_look,
};
use crate::overlay::OverlayGame;
use crate::overlay::extra_panels::draw_extra_panels;
use crate::overlay::style::apply_shared_style;
use crate::overlay::swapchain_window;
use crate::overlay::win32_cursor::Win32Cursor;
use crate::overlay_input::{CursorPolicy, InputOptions, set_xinput_muted};
use crate::panels::{ToOverlayEvent, panel_hub};

const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSELAST: u32 = 0x0209;
const PANELS_ALONE_POSITION_PX: [f32; 2] = [16.0, 16.0];
const PANELS_BESIDE_MENU_POSITION_PX: [f32; 2] = [PANEL_COLUMN_LEFT_PX + 420.0, 16.0];

pub(super) struct MenuOverlay<G> {
    visible: bool,
    cursor_mode: AtomicBool,
    gate: Option<Result<VerifiedBuild, GateError>>,
    game: G,
    state: MenuState,
    panel_view: PanelView,
    logged_first_panel_draw: bool,
    hud_guard: HudGuard,
    input: InputOptions,
    cursor: CursorPolicy,
}

impl<G: OverlayGame> MenuOverlay<G> {
    pub(super) fn new(
        game: G,
        gate: Option<Result<VerifiedBuild, GateError>>,
        input: InputOptions,
    ) -> Self {
        Self {
            visible: false,
            cursor_mode: AtomicBool::new(false),
            gate,
            game,
            state: MenuState::new(),
            panel_view: PanelView::new(PanelLayout::Tabs),
            logged_first_panel_draw: false,
            hud_guard: HudGuard::default(),
            input,
            cursor: CursorPolicy::default(),
        }
    }

    fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        panel_hub().set_panel_open(visible);
        if visible {
            self.cursor.open(&mut Win32Cursor);
        } else {
            self.cursor.close(&mut Win32Cursor);
        }
        if self.input.mute_xinput {
            set_xinput_muted(visible);
        }
        log_line(&format!(
            "overlay: {} (hotkey {})",
            if visible { "open" } else { "closed" },
            self.input.hotkey.name()
        ));
    }
}

impl<G: OverlayGame> ImguiRenderLoop for MenuOverlay<G> {
    fn initialize<'a>(&'a mut self, context: &mut Context, render: &'a mut dyn RenderContext) {
        apply_shared_style(context);
        self.game.initialize(context, render);
    }

    fn before_render<'a>(&'a mut self, context: &mut Context, _render: &'a mut dyn RenderContext) {
        let taking_mouse = self.game.prepare_input(context.io_mut(), self.visible);
        self.cursor_mode.store(taking_mouse, Ordering::Relaxed);
        self.cursor.keep_released(&mut Win32Cursor);
    }

    fn render(&mut self, ui: &mut Ui) {
        self.game.on_frame(ui);
        if ui.is_key_pressed_no_repeat(self.input.hotkey.key()) {
            self.set_visible(!self.visible);
        }
        let panel_events = panel_hub().take_overlay_events();
        if panel_events
            .iter()
            .any(|event| matches!(event, ToOverlayEvent::Schema(_)))
        {
            log_line("panels: a schema arrived");
        }
        self.panel_view.apply(panel_events);
        watch_area_changes(&self.game as &dyn GameMenu, &mut self.state);
        let game = &mut self.game;
        self.hud_guard.run(|| game.draw_hud(ui));
        if !self.visible {
            return;
        }
        // draw every ImGui frame: a frame without the windows leaves nothing hovered on the next
        // one, so a click landing in either frame is lost
        self.game.on_visible_frame(ui);
        let shows_game_menu = self.game.shows_game_menu();
        with_menu_look(ui, || {
            if shows_game_menu {
                draw_menu_window(
                    ui,
                    &mut self.game,
                    |game, ui| game.draw_settings(ui),
                    self.gate.as_ref().and_then(|gate| gate.as_ref().err()),
                    &mut self.state,
                );
                draw_extra_panels(ui, &mut self.game, &mut self.state);
            }
            let position = if shows_game_menu {
                PANELS_BESIDE_MENU_POSITION_PX
            } else {
                PANELS_ALONE_POSITION_PX
            };
            let frame = self
                .panel_view
                .draw_window(ui, position, PANEL_WINDOW_SIZE_PX);
            if !frame.drawn.is_empty() && !self.logged_first_panel_draw {
                self.logged_first_panel_draw = true;
                log_line(&format!("panels: drew {} items", frame.drawn.len()));
            }
            for invoke in frame.invokes {
                panel_hub().send_invoke(invoke);
            }
        });
    }

    fn before_wnd_proc(
        &self,
        hwnd: HWND,
        umsg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> BeforeWndProc {
        swapchain_window::remember(hwnd.0 as usize);
        if (WM_MOUSEMOVE..=WM_MOUSELAST).contains(&umsg) {
            swapchain_window::remember_client_position(lparam.0);
        }
        if self.game.observe_window_message(umsg, wparam.0, lparam.0) {
            return BeforeWndProc::Break;
        }
        BeforeWndProc::Continue
    }

    fn message_filter(&self, io: &Io) -> MessageFilter {
        if !self.visible {
            return MessageFilter::empty();
        }
        let mut filter = MessageFilter::empty();
        if self.cursor_mode.load(Ordering::Relaxed) {
            filter |= MessageFilter::InputMouse | MessageFilter::InputRaw;
        }
        if io.want_capture_mouse {
            filter |= MessageFilter::InputMouse;
        }
        if io.want_capture_keyboard {
            filter |= MessageFilter::InputKeyboard;
        }
        filter
    }
}
