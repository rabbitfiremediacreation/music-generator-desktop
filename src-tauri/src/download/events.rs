use super::{
    overall::{overall, Files, Overall},
    DownloadProgress,
};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Runtime};

/// Files of all running operations. Operations that share an event also share its progress.
static OPERATIONS: Mutex<Vec<Operation>> = Mutex::new(Vec::new());

struct Operation {
    id: String,
    event: &'static str,
    files: Files,
}

/// Show one progress for all files and drop them on completion, cancellation or failure.
pub(crate) struct ProgressEvents<'a, R: Runtime> {
    app: &'a AppHandle<R>,
    event: &'static str,
    id: String,
}

impl<'a, R: Runtime> ProgressEvents<'a, R> {
    pub(crate) fn new(app: &'a AppHandle<R>, event: &'static str) -> Self {
        Self {
            app,
            event,
            id: crate::types::id(),
        }
    }

    pub(crate) fn report(&self, progress: DownloadProgress) {
        let mut operations = OPERATIONS.lock().unwrap();
        let index = operations
            .iter()
            .position(|operation| operation.id == self.id)
            .unwrap_or_else(|| {
                operations.push(Operation {
                    id: self.id.clone(),
                    event: self.event,
                    files: Files::default(),
                });
                operations.len() - 1
            });
        operations[index].files.track(progress);
        self.emit(&operations);
    }

    /// Progress of this operation alone, for callers that follow only their own one.
    pub(crate) fn own(&self) -> Option<Overall> {
        let operations = OPERATIONS.lock().unwrap();
        let own = operations
            .iter()
            .filter(|operation| operation.id == self.id);
        overall(own.map(|operation| &operation.files))
    }

    pub(crate) fn clear(&self) {
        let mut operations = OPERATIONS.lock().unwrap();
        let running = operations.len();
        operations.retain(|operation| operation.id != self.id);
        if operations.len() < running {
            self.emit(&operations);
        }
    }

    /// Runs under the lock, so an outdated state never arrives last.
    fn emit(&self, operations: &[Operation]) {
        let shared = operations
            .iter()
            .filter(|operation| operation.event == self.event);
        let progress = overall(shared.map(|operation| &operation.files));
        let _ = self.app.emit(self.event, progress);
    }
}

impl<R: Runtime> Drop for ProgressEvents<'_, R> {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::sync::Arc;
    use tauri::Listener;

    #[test]
    fn operations_with_the_same_event_share_it_until_the_last_one_ends() {
        const EVENT: &str = "shared-test-progress";
        let app = tauri::test::mock_app();
        let seen = Arc::new(Mutex::new(Value::Null));
        let latest = seen.clone();
        app.listen(EVENT, move |event| {
            *latest.lock().unwrap() = serde_json::from_str(event.payload()).unwrap();
        });
        let state = || {
            let seen = seen.lock().unwrap();
            json!([seen["files"], seen["downloaded"], seen["total"]])
        };
        let report = |downloaded, total| DownloadProgress {
            file: "weights".into(),
            phase: "downloading",
            downloaded,
            total,
            bytes_per_second: 0,
        };
        let first = ProgressEvents::new(app.handle(), EVENT);
        let second = ProgressEvents::new(app.handle(), EVENT);
        first.report(report(1, 10));
        second.report(report(2, 20));
        assert_eq!(state(), json!([2, 3, 30]));
        let own = json!(second.own());
        assert_eq!(json!([own["downloaded"], own["total"]]), json!([2, 20]));
        drop(first);
        assert_eq!(state(), json!([1, 2, 20]));
        drop(second);
        assert_eq!(*seen.lock().unwrap(), Value::Null);
    }
}
