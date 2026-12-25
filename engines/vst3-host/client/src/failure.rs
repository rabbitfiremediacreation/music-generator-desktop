use crate::messages::Problem;

/// Why a job with an effect did not succeed. After each of them, the next job starts afresh.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    /// The effect is to blame. The English detail is for the log.
    #[error("the effect failed: {problem:?} {detail}")]
    Effect { problem: Problem, detail: String },
    #[error("the helper for effects ended unexpectedly")]
    ServiceLost,
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    File(#[from] std::io::Error),
}

impl Failure {
    /// The effect did not get to say anything itself.
    pub(crate) fn silent(problem: Problem) -> Self {
        Self::Effect {
            problem,
            detail: String::new(),
        }
    }
}
