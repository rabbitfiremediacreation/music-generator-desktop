//! Which preview the dialog wants. Tauri may run a preview command after a newer one or after its
//! own cancellation, so request numbers only grow and an outdated request is refused.
use tokio_util::sync::CancellationToken;

#[derive(Default)]
pub(crate) struct PreviewRequests {
    newest: u64,
    running: Option<(u64, CancellationToken)>,
}

impl PreviewRequests {
    /// Make `request` the running preview and stop the one before. Gives `false` if a newer request
    /// or the cancellation of this one came first.
    pub fn begin(&mut self, request: u64, cancel: CancellationToken) -> bool {
        if request <= self.newest {
            return false;
        }
        self.newest = request;
        if let Some((_, previous)) = self.running.replace((request, cancel)) {
            previous.cancel();
        }
        true
    }

    /// Stop `request`, also before it begins.
    pub fn cancel(&mut self, request: u64) {
        self.newest = self.newest.max(request);
        if let Some(cancel) = self.finish(request) {
            cancel.cancel();
        }
    }

    /// Forget `request` and hand out its cancellation, unless a newer preview replaced it.
    pub fn finish(&mut self, request: u64) -> Option<CancellationToken> {
        let ours = self
            .running
            .as_ref()
            .is_some_and(|(running, _)| *running == request);
        ours.then(|| self.running.take())
            .flatten()
            .map(|(_, cancel)| cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cancel_before_the_preview_begins_refuses_it() {
        let mut requests = PreviewRequests::default();
        requests.cancel(3);
        assert!(!requests.begin(3, CancellationToken::new()));
        assert!(requests.begin(4, CancellationToken::new()));
    }

    #[test]
    fn an_older_request_arriving_late_neither_runs_nor_stops_the_newer_one() {
        let mut requests = PreviewRequests::default();
        let newer = CancellationToken::new();
        assert!(requests.begin(5, newer.clone()));
        assert!(!requests.begin(4, CancellationToken::new()));
        requests.cancel(4);
        assert!(!newer.is_cancelled());
        assert!(requests.finish(5).is_some());
    }

    #[test]
    fn a_newer_request_stops_the_running_one() {
        let mut requests = PreviewRequests::default();
        let older = CancellationToken::new();
        assert!(requests.begin(1, older.clone()));
        assert!(requests.begin(2, CancellationToken::new()));
        assert!(older.is_cancelled());
        assert!(requests.finish(1).is_none());
    }
}
