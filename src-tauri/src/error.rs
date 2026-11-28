use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Message(String),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Sql(#[from] rusqlite::Error),
    #[error("{0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Http(#[from] reqwest::Error),
    #[error("{operation}: Zeitüberschreitung nach {minutes} Min. In den Einstellungen (Zahnrad) die Timeout-Zeit erhöhen, besonders bei langen Songs. / Timeout after {minutes} min. Raise the timeout in the settings (gear), especially for long songs.")]
    EngineTimeout { operation: String, minutes: u64 },
    #[error("Operation cancelled")]
    Cancelled,
    /// A caller must decide `argument` before the request may proceed; agents may ask a human.
    #[error("{message}")]
    DecisionRequired {
        argument: &'static str,
        message: String,
    },
}

impl Serialize for Error {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn message(text: impl Into<String>) -> Error {
    Error::Message(text.into())
}

/// Report that the caller must choose `argument` explicitly before the request can proceed.
pub fn decision_required(argument: &'static str, text: impl Into<String>) -> Error {
    Error::DecisionRequired {
        argument,
        message: text.into(),
    }
}
