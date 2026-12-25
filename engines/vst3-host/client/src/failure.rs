/// Why a job with an effect did not succeed. After each of them, the next job starts afresh.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("The effect crashed. Your audio is unchanged, and you can try again.")]
    Crashed,
    #[error("The effect stopped responding and was ended. Your audio is unchanged, and you can try again.")]
    Hung,
    #[error("The helper for effects ended unexpectedly. You can try again.")]
    ServiceLost,
    #[error("Cancelled")]
    Cancelled,
    /// A failure the effect or the host reported itself.
    #[error("{0}")]
    Reported(String),
    #[error(transparent)]
    File(#[from] std::io::Error),
}
