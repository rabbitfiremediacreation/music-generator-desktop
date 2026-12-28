use crate::error::{Error, Result};
use std::path::Path;
use tokio_util::sync::CancellationToken;

/// Copy a file and give its size. A running copy cannot be stopped, so a cancelled one ends first:
/// afterwards nothing writes to `to` any more, and its folder can be deleted.
pub(super) async fn file(from: &Path, to: &Path, cancel: &CancellationToken) -> Result<u64> {
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let bytes = tokio::fs::copy(from, to).await?;
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, pin::pin, sync::mpsc};

    /// The only thread for files is busy, so the copy cannot end before the test wants it to.
    #[test]
    fn a_copy_cancelled_halfway_ends_before_its_folder_may_go() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(1)
            .build()
            .unwrap();
        let folder = tempfile::tempdir().unwrap();
        let [from, to] = ["from", "to"].map(|name| folder.path().join(name));
        fs::write(&from, "audio").unwrap();
        runtime.block_on(async {
            let (release, gate) = mpsc::channel::<()>();
            let busy = tokio::task::spawn_blocking(move || gate.recv());
            let cancel = CancellationToken::new();
            let mut copy = pin!(file(&from, &to, &cancel));
            assert!(futures_util::poll!(copy.as_mut()).is_pending());
            cancel.cancel();
            assert!(futures_util::poll!(copy.as_mut()).is_pending());
            release.send(()).unwrap();
            assert!(matches!(copy.await, Err(Error::Cancelled)));
            assert_eq!(fs::read(&to).unwrap(), b"audio");
            busy.await.unwrap().unwrap();
        });
    }

    #[tokio::test]
    async fn a_copy_cancelled_before_it_starts_writes_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let [from, to] = ["from", "to"].map(|name| folder.path().join(name));
        fs::write(&from, "audio").unwrap();
        let cancel = CancellationToken::new();
        cancel.cancel();
        assert!(matches!(
            file(&from, &to, &cancel).await,
            Err(Error::Cancelled)
        ));
        assert!(!to.exists());
    }
}
