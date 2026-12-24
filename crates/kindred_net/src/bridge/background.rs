use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use kindred_wire::LobbyPayload;

use crate::bridge::{Bridge, BridgeConfig, BridgeGame, LinkStatus, TransportFactory};

pub const BRIDGE_PUMP_INTERVAL: Duration = Duration::from_millis(2);
const WORKER_THREAD_NAME: &str = "kindred-bridge";
const PUMP_STOPPED_TEXT: &str = "bridge pump stopped";

struct Shared {
    status: Mutex<LinkStatus>,
    notes: Mutex<Vec<String>>,
    lobby_inbox: Mutex<Vec<LobbyPayload>>,
}

enum Command<M> {
    SetName(String),
    SendLobby(LobbyPayload),
    SendToGame(M),
    Host {
        reply: Sender<Result<String, String>>,
    },
    Join {
        ticket: String,
        reply: Sender<Result<(), String>>,
    },
    Stop {
        reply: Sender<()>,
    },
    Shutdown,
}

/// Owns a [`Bridge`] on a dedicated background thread so local-link and remote
/// transport queues drain on a steady cadence independent of the GUI loop.
pub struct BackgroundBridge<M: BridgeGame + Send + 'static> {
    port: u16,
    commands: Sender<Command<M>>,
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

impl<M: BridgeGame + Send + 'static> BackgroundBridge<M> {
    pub fn open(factory: TransportFactory, config: BridgeConfig) -> Result<Self, String> {
        Bridge::open(factory, config).and_then(Self::spawn)
    }

    pub fn spawn(mut bridge: Bridge<M>) -> Result<Self, String> {
        let port = bridge.port();
        let shared = Arc::new(Shared {
            status: Mutex::new(bridge.status().clone()),
            notes: Mutex::new(bridge.take_notes()),
            lobby_inbox: Mutex::new(bridge.take_lobby_inbox()),
        });
        let (commands, rx) = channel();
        let worker_shared = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name(WORKER_THREAD_NAME.to_owned())
            .spawn(move || run_loop(bridge, rx, worker_shared))
            .map_err(|error| error.to_string())?;
        Ok(Self {
            port,
            commands,
            shared,
            worker: Some(worker),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn status(&self) -> LinkStatus {
        lock(&self.shared.status).clone()
    }

    pub fn set_name(&mut self, name: &str) {
        let _ = self.commands.send(Command::SetName(name.to_owned()));
    }

    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut *lock(&self.shared.notes))
    }

    pub fn take_lobby_inbox(&mut self) -> Vec<LobbyPayload> {
        std::mem::take(&mut *lock(&self.shared.lobby_inbox))
    }

    pub fn send_lobby(&mut self, payload: LobbyPayload) {
        let _ = self.commands.send(Command::SendLobby(payload));
    }

    pub fn send_to_game(&mut self, message: &M) {
        let _ = self.commands.send(Command::SendToGame(message.clone()));
    }

    pub fn host(&mut self) -> Result<String, String> {
        let (reply, response) = channel();
        self.commands
            .send(Command::Host { reply })
            .map_err(|_| PUMP_STOPPED_TEXT.to_owned())?;
        response
            .recv()
            .map_err(|_| PUMP_STOPPED_TEXT.to_owned())?
    }

    pub fn join(&mut self, ticket: &str) -> Result<(), String> {
        let (reply, response) = channel();
        self.commands
            .send(Command::Join {
                ticket: ticket.to_owned(),
                reply,
            })
            .map_err(|_| PUMP_STOPPED_TEXT.to_owned())?;
        response
            .recv()
            .map_err(|_| PUMP_STOPPED_TEXT.to_owned())?
    }

    pub fn stop(&mut self) {
        let (reply, response) = channel();
        if self.commands.send(Command::Stop { reply }).is_ok() {
            let _ = response.recv();
        }
    }
}

impl<M: BridgeGame + Send + 'static> Drop for BackgroundBridge<M> {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run_loop<M: BridgeGame + Send + 'static>(
    mut bridge: Bridge<M>,
    commands: Receiver<Command<M>>,
    shared: Arc<Shared>,
) {
    let mut last_status = bridge.status().clone();
    let mut next_pump = Instant::now();

    'outer: loop {
        let wait = next_pump.saturating_duration_since(Instant::now());
        match commands.recv_timeout(wait) {
            Ok(command) => {
                if !handle_command(&mut bridge, command, &shared, &mut last_status) {
                    break 'outer;
                }
                while let Ok(command) = commands.try_recv() {
                    if !handle_command(&mut bridge, command, &shared, &mut last_status) {
                        break 'outer;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break 'outer,
        }

        let tick_now = Instant::now();
        bridge.pump(tick_now);
        publish_state(&mut bridge, &shared, &mut last_status);
        next_pump = tick_now + BRIDGE_PUMP_INTERVAL;
    }

    bridge.stop();
    publish_state(&mut bridge, &shared, &mut last_status);
}

fn handle_command<M: BridgeGame>(
    bridge: &mut Bridge<M>,
    command: Command<M>,
    shared: &Shared,
    last_status: &mut LinkStatus,
) -> bool {
    match command {
        Command::SetName(name) => bridge.set_name(&name),
        Command::SendLobby(payload) => bridge.send_lobby(payload),
        Command::SendToGame(message) => bridge.send_to_game(&message),
        Command::Host { reply } => {
            let result = bridge.host();
            // Publish updated status and notes before unblocking the caller so
            // immediate status() / take_notes() reads see the hosted state.
            publish_state(bridge, shared, last_status);
            let _ = reply.send(result);
        }
        Command::Join { ticket, reply } => {
            let result = bridge.join(&ticket);
            publish_state(bridge, shared, last_status);
            let _ = reply.send(result);
        }
        Command::Stop { reply } => {
            bridge.stop();
            publish_state(bridge, shared, last_status);
            let _ = reply.send(());
        }
        Command::Shutdown => return false,
    }
    true
}

fn publish_state<M: BridgeGame>(
    bridge: &mut Bridge<M>,
    shared: &Shared,
    last_status: &mut LinkStatus,
) {
    let current = bridge.status();
    if current != last_status {
        *last_status = current.clone();
        *lock(&shared.status) = current.clone();
    }
    let notes = bridge.take_notes();
    if !notes.is_empty() {
        lock(&shared.notes).extend(notes);
    }
    let inbox = bridge.take_lobby_inbox();
    if !inbox.is_empty() {
        lock(&shared.lobby_inbox).extend(inbox);
    }
}

fn lock<T>(guarded: &Mutex<T>) -> MutexGuard<'_, T> {
    guarded.lock().unwrap_or_else(PoisonError::into_inner)
}
