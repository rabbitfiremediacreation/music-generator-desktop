use crate::{
    failure::Failure,
    messages::{Event, Problem, Request},
    service::{End, Process, Started},
};
use std::{
    fs::File,
    io::{BufRead, BufReader, PipeReader, PipeWriter, Write},
    sync::{
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// How often a waiting job looks whether it was cancelled.
const TICK: Duration = Duration::from_millis(100);

enum Message {
    Event(Event),
    Ended(End),
}

/// One host process with one job. Dropping it ends the process.
pub(crate) struct Worker {
    process: Arc<Process>,
    input: PipeWriter,
    messages: Receiver<Message>,
    patience: Duration,
    last_heard: Instant,
}

impl Worker {
    /// The host is given up as hung after `patience` without any message.
    pub(crate) fn start(
        request: &Request,
        files: &[&File],
        patience: Duration,
    ) -> Result<Self, Failure> {
        let Started {
            process,
            input,
            output,
        } = Process::start(files).map_err(|_| Failure::ServiceLost)?;
        let process = Arc::new(process);
        let (sender, messages) = channel();
        let reader = follow_messages(output, sender.clone());
        follow_end(process.clone(), reader, sender);
        let mut worker = Self {
            process,
            input,
            messages,
            patience,
            last_heard: Instant::now(),
        };
        worker.send(request);
        Ok(worker)
    }

    /// Ask the host to close its window and to finish.
    pub(crate) fn close(&mut self) {
        self.send(&"close");
    }

    /// If the host is already gone, `next` tells why.
    pub(crate) fn send(&mut self, message: &impl serde::Serialize) {
        let mut line = serde_json::to_vec(message).expect("messages are plain data");
        line.push(b'\n');
        let _ = self.input.write_all(&line);
    }

    /// Wait a moment for the next message.
    pub(crate) fn next(&mut self) -> Result<Option<Event>, Failure> {
        self.wait(TICK)
    }

    pub(crate) fn wait(&mut self, timeout: Duration) -> Result<Option<Event>, Failure> {
        match self.messages.recv_timeout(timeout) {
            Ok(Message::Event(Event::Error { problem, detail })) => {
                Err(Failure::Effect { problem, detail })
            }
            Ok(Message::Event(event)) => {
                self.last_heard = Instant::now();
                Ok(Some(event))
            }
            Ok(Message::Ended(End::ServiceLost)) => Err(Failure::ServiceLost),
            Ok(Message::Ended(_)) | Err(RecvTimeoutError::Disconnected) => {
                Err(Failure::silent(Problem::Crashed))
            }
            Err(RecvTimeoutError::Timeout) if self.last_heard.elapsed() > self.patience => {
                Err(Failure::silent(Problem::Hung))
            }
            Err(RecvTimeoutError::Timeout) => Ok(None),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.process.stop();
    }
}

fn follow_messages(output: PipeReader, sender: Sender<Message>) -> JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            let event = serde_json::from_str(&line).unwrap_or_else(|_| Event::Error {
                problem: Problem::Internal,
                detail: format!("unknown message: {line}"),
            });
            if sender.send(Message::Event(event)).is_err() {
                return;
            }
        }
    })
}

/// Report the end of the process after its last message. A lost service is reported at once.
fn follow_end(process: Arc<Process>, reader: JoinHandle<()>, sender: Sender<Message>) {
    thread::spawn(move || {
        let end = process.wait();
        if end != End::ServiceLost {
            let _ = reader.join();
        }
        let _ = sender.send(Message::Ended(end));
    });
}
