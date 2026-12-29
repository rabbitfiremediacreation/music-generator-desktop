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
    #[error("Der Speicher reicht für diese Songlänge nicht. Bitte einen kürzeren Song oder ein kleineres Modell wählen. / Not enough memory for this song length. Choose a shorter song or a smaller model.")]
    OutOfMemory,
    #[error("Operation cancelled")]
    Cancelled,
    #[error("This model profile needs at least {} of RAM; this computer has {}.", gib(*required_bytes), gib(*available_bytes))]
    InsufficientRam {
        required_bytes: u64,
        available_bytes: u64,
    },
    /// `available_bytes` is `None` when the graphics memory of this computer is unknown.
    #[error("This model profile needs at least {} of graphics memory; {}.", gib(*required_bytes), available_vram(*available_bytes))]
    InsufficientVram {
        required_bytes: u64,
        available_bytes: Option<u64>,
    },
    /// A caller must decide `argument` before the request may proceed; agents may ask a human.
    #[error("{message}")]
    DecisionRequired {
        argument: &'static str,
        message: String,
    },
}

/// Formats a byte count as GiB with at most one decimal, e.g. `64 GiB` or `15.5 GiB`.
fn gib(bytes: u64) -> String {
    let value = format!("{:.1}", bytes as f64 / (1u64 << 30) as f64);
    format!("{} GiB", value.trim_end_matches(".0"))
}

/// Names the measured graphics memory, or states that none could be determined.
fn available_vram(bytes: Option<u64>) -> String {
    bytes.map_or_else(
        || "no dedicated graphics memory could be determined on this computer".into(),
        |bytes| format!("this computer has {}", gib(bytes)),
    )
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
