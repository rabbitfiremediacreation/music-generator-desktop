//! The local player's stereo insert. One blocking owner talks to the isolated host.
//! No player callback waits on a pipe, disk access, a plug-in window or another block.
use super::{ensure_usable, host, Effect};
use crate::{
    error::{message, Error, Result},
    mastering::latest_request::LatestRequest,
    state::AppState,
};
use std::{
    sync::{mpsc, Arc},
    time::Duration,
};
use tauri::ipc::{Channel, Request, Response};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use vst3_host_client::{Live, LiveChange, State, Stream};

mod packet;

type Desktop<'a> = tauri::State<'a, Arc<AppState>>;
type Reply<T> = oneshot::Sender<Result<T>>;

enum Command {
    Audio {
        position: u32,
        reset: bool,
        data: Vec<u8>,
        reply: Reply<Vec<u8>>,
    },
    Window(bool),
    Settings(Reply<State>),
}

#[derive(Default)]
pub(crate) struct Insert {
    requests: LatestRequest,
    current: Option<(u64, mpsc::SyncSender<Command>)>,
}

impl Insert {
    fn start(
        &mut self,
        request: u64,
        cancel: CancellationToken,
    ) -> Result<mpsc::Receiver<Command>> {
        if !self.requests.begin(request, cancel) {
            return Err(Error::Cancelled);
        }
        let (sender, commands) = mpsc::sync_channel(4);
        self.current = Some((request, sender));
        Ok(commands)
    }

    fn send(&self, request: u64, command: Command) -> Result<()> {
        let (_, sender) = self
            .current
            .as_ref()
            .filter(|(id, _)| *id == request)
            .ok_or(Error::Cancelled)?;
        sender
            .try_send(command)
            .map_err(|_| message("effect_processing"))
    }

    fn stop(&mut self, request: u64) {
        self.requests.cancel(request);
        if self.current.as_ref().is_some_and(|(id, _)| *id == request) {
            self.current = None;
        }
    }
}

#[tauri::command]
pub(crate) async fn start_master_insert(
    state: Desktop<'_>,
    id: String,
    effect: Effect,
    request: u64,
    rate: u32,
    changes: Channel<LiveChange>,
) -> Result<()> {
    ensure_usable(&state.db, &effect)?;
    let tempo = state.db.song(&id)?.tempo();
    let cancel = state.runtime.cancellation();
    let commands = state
        .master_insert
        .lock()
        .unwrap()
        .start(request, cancel.clone())?;
    let result = tokio::task::spawn_blocking(move || {
        let job = Live {
            plugin: &effect.id,
            state: effect.state.as_ref(),
            title: &effect.name,
            hidden: false,
            tempo,
            rate,
            patience: host::PATIENCE,
        };
        run(&job, &cancel, commands, |change| {
            if changes.send(change).is_err() {
                cancel.cancel();
            }
        })
    })
    .await;
    state.master_insert.lock().unwrap().stop(request);
    result.map_err(|error| message(error.to_string()))?
}

fn run(
    job: &Live,
    cancel: &CancellationToken,
    commands: mpsc::Receiver<Command>,
    report: impl FnMut(LiveChange),
) -> Result<()> {
    let mut stream = Stream::open(job, || cancel.is_cancelled(), report).map_err(host::error)?;
    while !cancel.is_cancelled() {
        match commands.recv_timeout(Duration::from_millis(25)) {
            Ok(Command::Audio {
                position,
                reset,
                data,
                reply,
            }) => {
                respond(reply, packet::process(&mut stream, position, reset, &data))?;
            }
            Ok(Command::Window(show)) => stream.window(show),
            Ok(Command::Settings(reply)) => {
                respond(reply, stream.snapshot().map_err(host::error))?;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => stream.poll().map_err(host::error)?,
        }
    }
    Ok(())
}

/// The pending command and the session must report the same failure, in either reply order.
fn respond<T>(reply: Reply<T>, answer: Result<T>) -> Result<()> {
    let status = answer
        .as_ref()
        .map(|_| ())
        .map_err(|error| message(error.to_string()));
    let _ = reply.send(answer);
    status
}

#[tauri::command]
pub(crate) async fn process_master_insert(
    state: Desktop<'_>,
    request: Request<'_>,
) -> Result<Response> {
    let (reply, result) = oneshot::channel();
    let (id, command) = packet::decode(request.body(), reply)?;
    state.master_insert.lock().unwrap().send(id, command)?;
    result
        .await
        .map_err(|_| Error::Cancelled)?
        .map(Response::new)
}

#[tauri::command]
pub(crate) fn master_insert_window(state: Desktop<'_>, request: u64, show: bool) -> Result<()> {
    state
        .master_insert
        .lock()
        .unwrap()
        .send(request, Command::Window(show))
}

#[tauri::command]
pub(crate) async fn master_insert_settings(state: Desktop<'_>, request: u64) -> Result<State> {
    let (reply, result) = oneshot::channel();
    state
        .master_insert
        .lock()
        .unwrap()
        .send(request, Command::Settings(reply))?;
    result.await.map_err(|_| Error::Cancelled)?
}

#[tauri::command]
pub(crate) fn stop_master_insert(state: Desktop<'_>, request: u64) {
    state.master_insert.lock().unwrap().stop(request);
}

#[cfg(test)]
mod tests;
