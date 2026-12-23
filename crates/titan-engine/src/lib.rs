//! TITAN engine runtime (M3): owns the chess position and coordinates
//! searches on a dedicated worker thread per search so the protocol loop
//! stays responsive for `stop`/`quit`.
//!
//! Lifecycle invariants (tested in `tests/engine.rs` and by the CLI
//! integration tests):
//! - At most one search runs at a time; a second `go` stops and discards
//!   the previous search's outcome before starting a new one.
//! - `stop` sets the cooperative flag; the worker finishes the current
//!   poll interval, then reports the last **completed** iteration (or the
//!   legal fallback if none completed).
//! - Worker output is `Info(IterationInfo)` snapshots for completed
//!   iterations only, then exactly one terminal `Done(SearchResult)` —
//!   after which the worker thread exits.
//! - All synchronization is via `mpsc` channels + one
//!   `Arc<AtomicBool>` per search; no shared mutable state, no leaks,
//!   no unsafe code.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;

use titan_core::Position;
use titan_protocol::uci::{apply_position, default_position, EngineError, UciCommand};
use titan_search::{search_with_hook, IterationInfo, SearchLimits, SearchResult};

/// Events produced by the search worker, in order.
#[derive(Debug)]
pub enum WorkerEvent {
    /// A completed iteration (safe to print as a UCI `info` line).
    Info(IterationInfo),
    /// Terminal event for this search: exactly one per accepted `go`.
    Done(SearchResult),
}

/// UCI engine state: current position + optional running search.
pub struct Engine {
    position: Position,
    worker: Option<JoinHandle<()>>,
    stop_flag: Option<Arc<AtomicBool>>,
    events_rx: Option<Receiver<WorkerEvent>>,
    debug: bool,
}

impl Engine {
    pub fn new() -> Engine {
        Engine {
            position: default_position(),
            worker: None,
            stop_flag: None,
            events_rx: None,
            debug: false,
        }
    }

    pub fn position(&self) -> &Position {
        &self.position
    }

    pub fn debug_enabled(&self) -> bool {
        self.debug
    }

    /// Whether a search is currently running.
    pub fn is_searching(&self) -> bool {
        self.worker.is_some()
    }

    /// Try to drain one worker event without blocking. On `Done`, the
    /// worker is joined and search state cleared (the caller owns printing
    /// the bestmove).
    pub fn poll_event(&mut self) -> Option<WorkerEvent> {
        let rx = self.events_rx.as_ref()?;
        match rx.try_recv() {
            Ok(WorkerEvent::Info(info)) => Some(WorkerEvent::Info(info)),
            Ok(done @ WorkerEvent::Done(_)) => {
                self.join_worker();
                Some(done)
            }
            Err(_) => None,
        }
    }

    fn join_worker(&mut self) {
        self.events_rx.take();
        self.stop_flag.take();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }

    /// Request cancellation of the running search (no-op if idle).
    pub fn request_stop(&mut self) {
        if let Some(flag) = &self.stop_flag {
            flag.store(true, Ordering::Relaxed);
        }
    }

    /// Block until the running search emits `Done`, returning that result
    /// (any queued `Info` events are drained and dropped — callers
    /// printing info lines should use [`Engine::poll_event`] instead).
    /// Returns `None` if no search was running.
    pub fn finish_search(&mut self) -> Option<SearchResult> {
        let rx = self.events_rx.take()?;
        let mut result = None;
        for ev in rx.iter() {
            if let WorkerEvent::Done(r) = ev {
                result = Some(r);
                break;
            }
        }
        self.stop_flag.take();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        result
    }

    /// Start a search on the current position. If a search is already
    /// running it is stopped and its outcome discarded before the new
    /// search starts.
    pub fn start_search(&mut self, limits: SearchLimits) {
        if self.worker.is_some() {
            self.request_stop();
            let _ = self.finish_search();
        }
        let flag = Arc::new(AtomicBool::new(false));
        let (ev_tx, ev_rx) = channel::<WorkerEvent>();
        let position = self.position.clone();
        let worker_flag = Arc::clone(&flag);
        let handle = std::thread::Builder::new()
            .name("titan-search".to_string())
            .spawn(move || {
                let events: Sender<WorkerEvent> = ev_tx;
                let result = search_with_hook(
                    &position,
                    &limits,
                    Some(worker_flag),
                    Some(|info: &IterationInfo| {
                        let _ = events.send(WorkerEvent::Info(info.clone()));
                    }),
                );
                let _ = events.send(WorkerEvent::Done(result));
            })
            .expect("spawn search worker");
        self.worker = Some(handle);
        self.stop_flag = Some(flag);
        self.events_rx = Some(ev_rx);
    }

    /// Handle one parsed UCI command, updating state. Returns lines the
    /// caller should write to stdout immediately (search progress arrives
    /// separately via [`Engine::poll_event`]/[`Engine::finish_search`]).
    /// Errors are returned for stderr reporting; the previous valid
    /// position is preserved on failure.
    pub fn handle(&mut self, command: &UciCommand) -> Result<Vec<String>, EngineError> {
        match command {
            UciCommand::Uci => {
                let mut lines: Vec<String> = titan_protocol::uci::ENGINE_ID_LINES
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                lines.push("uciok".to_string());
                Ok(lines)
            }
            UciCommand::IsReady => Ok(vec!["readyok".to_string()]),
            UciCommand::Ucinewgame => {
                self.request_stop();
                let _ = self.finish_search();
                self.position = default_position();
                Ok(Vec::new())
            }
            UciCommand::DebugOn => {
                self.debug = true;
                Ok(Vec::new())
            }
            UciCommand::DebugOff => {
                self.debug = false;
                Ok(Vec::new())
            }
            UciCommand::PositionStartpos { .. } | UciCommand::PositionFen { .. } => {
                self.request_stop();
                let _ = self.finish_search();
                let next = apply_position(&self.position, command)?;
                self.position = next;
                Ok(Vec::new())
            }
            UciCommand::Go(params) => {
                self.start_search(titan_protocol::uci::go_to_limits(params));
                Ok(Vec::new())
            }
            UciCommand::Stop => {
                self.request_stop();
                Ok(Vec::new())
            }
            UciCommand::Quit => {
                self.request_stop();
                Ok(Vec::new())
            }
        }
    }

    /// Clean shutdown: stop + join any running search (output discarded;
    /// the CLI prints the final bestmove itself where required).
    pub fn shutdown(&mut self) {
        self.request_stop();
        let _ = self.finish_search();
    }
}

impl Default for Engine {
    fn default() -> Engine {
        Engine::new()
    }
}
