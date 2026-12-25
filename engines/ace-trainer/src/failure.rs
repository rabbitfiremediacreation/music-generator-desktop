//! How a run can end without a result.
use serde::Serialize;

pub type Result<T> = std::result::Result<T, Ending>;

/// The error codes of the training protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    InvalidRequest,
    BaseMissing,
    BaseMismatch,
    AudioUnreadable,
    AudioTooLong,
    CheckpointMismatch,
    AcceleratorMissing,
    OutOfMemory,
    TrainingDiverged,
    TrainingFailed,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub code: Code,
    /// The position of the affected song in the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<usize>,
}

impl Failure {
    pub fn new(code: Code) -> Self {
        Self { code, item: None }
    }

    pub fn of_item(code: Code, item: usize) -> Self {
        Self {
            code,
            item: Some(item),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ending {
    Stopped,
    Failed(Failure),
}

impl From<Failure> for Ending {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

/// Unexpected errors only belong into the log, because their text can contain private paths.
impl From<std::io::Error> for Ending {
    fn from(error: std::io::Error) -> Self {
        eprintln!("[ace-trainer] {error}");
        Failure::new(Code::TrainingFailed).into()
    }
}

impl From<serde_json::Error> for Ending {
    fn from(error: serde_json::Error) -> Self {
        std::io::Error::from(error).into()
    }
}
