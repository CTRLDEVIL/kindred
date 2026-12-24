use std::time::{Duration, Instant};

use eframe::egui;
use kindred_launcher_core::LauncherScale;

use crate::launcher::{DevArgs, Launcher, RestartRequest, Session, UpdateState};
use crate::pages::draw;
use crate::setup::{LauncherConfig, dev_build};
use crate::two_copies::start_dev_pair;
use crate::window::parent_watch::parent_process_id;
use crate::window::{WINDOW_HEIGHT, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH, WINDOW_WIDTH};

const EVENT_REPAINT_MILLIS: u64 = 250;

pub struct LauncherApp<S: Session> {
    launcher: Launcher<S>,
    forms: S::Forms,
    applied_scale: LauncherScale,
    window_resize_pending: bool,
    pair_parent: Option<u32>,
    started_at: Instant,
}

impl<S: Session> LauncherApp<S> {
    pub fn start(config: &LauncherConfig<S>) -> Self {
        let mut launcher = Launcher::load(config);
        let arguments: Vec<String> = std::env::args().skip(1).collect();
        let restart = RestartRequest::from_arguments(&arguments);
        launcher.updater.load_whats_new();
        if let Some(short) = restart.updated_to.clone() {
            launcher.updater.state = UpdateState::Updated(short);
        }
        let mut forms = S::new_forms(&mut launcher, &restart);
        if dev_build() {
            launcher.dev = DevArgs::from_arguments(&arguments);
            join_from_arguments(&mut launcher, &mut forms);
            if launcher.dev.two_copies {
                launcher
                    .log
                    .push("dev: starting two copies from the command line".to_owned());
                start_dev_pair(&mut launcher, &mut forms);
            }
        }
        let pair_parent = parent_process_id().filter(|_| launcher.dev.guest);
        let applied_scale = launcher.config.scale;
        Self {
            launcher,
            forms,
            applied_scale,
            window_resize_pending: false,
            pair_parent,
            started_at: Instant::now(),
        }
    }

    fn step_logic(&mut self, ctx: &egui::Context) {
        self.close_when_the_pair_host_is_gone(ctx);
        // egui freezes input().time during LogicOnly passes while occluded or minimized, so use
        // wall-clock elapsed time to keep game polling and session timers advancing.
        let now = self.started_at.elapsed().as_secs_f64();
        self.launcher.tick(now, ctx);
        ctx.request_repaint_after(Duration::from_millis(EVENT_REPAINT_MILLIS));
        S::frame(&mut self.launcher, &mut self.forms, now);
    }

    fn close_when_the_pair_host_is_gone(&mut self, ctx: &egui::Context) {
        let Some(parent) = self.pair_parent else {
            return;
        };
        if parent_process_id() == Some(parent) {
            return;
        }
        self.pair_parent = None;
        self.launcher.log.push(
            "dev: the host launcher has closed, so this guest launcher closes its game and itself"
                .to_owned(),
        );
        self.launcher.stop_games_on_exit();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn follow_the_scale(&mut self, ctx: &egui::Context) {
        let scale = &mut self.launcher.config.scale;
        let before = *scale;
        let (bigger, smaller) = ctx.input_mut(scale_key_presses);
        if bigger {
            *scale = scale.larger();
        }
        if smaller {
            *scale = scale.smaller();
        }
        if *scale != before {
            self.launcher.save_config();
        }
        let wanted = self.launcher.config.scale;
        if wanted != self.applied_scale {
            ctx.set_zoom_factor(wanted.factor());
            self.applied_scale = wanted;
            self.window_resize_pending = true;
            ctx.request_repaint();
        } else if self.window_resize_pending {
            // The zoom is live from this frame on, so the sizes below are in zoomed points.
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(
                WINDOW_MIN_WIDTH,
                WINDOW_MIN_HEIGHT,
            )));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
            )));
            self.window_resize_pending = false;
        }
    }
}

impl<S: Session> eframe::App for LauncherApp<S> {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.step_logic(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.follow_the_scale(ui.ctx());
        draw(ui, &mut self.launcher, &mut self.forms);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.launcher.stop_games_on_exit();
        S::on_exit(&mut self.launcher, &mut self.forms);
    }
}

fn join_from_arguments<S: Session>(launcher: &mut Launcher<S>, forms: &mut S::Forms) {
    let Some(ticket) = launcher.dev.join.take() else {
        return;
    };
    if let Err(error) = S::dev_join(launcher, forms, &ticket) {
        launcher
            .log
            .push(format!("could not join from the command line: {error}"));
    }
}

fn scale_key_presses(input: &mut egui::InputState) -> (bool, bool) {
    let command = egui::Modifiers::COMMAND;
    let bigger = [egui::Key::Plus, egui::Key::Equals]
        .into_iter()
        .fold(false, |pressed, key| {
            input.consume_key(command, key) | pressed
        });
    let smaller = input.consume_key(command, egui::Key::Minus);
    (bigger, smaller)
}
