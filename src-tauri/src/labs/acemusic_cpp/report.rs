use super::{stages::Measurements, start::Ended, Quantization};
use serde::{Deserialize, Serialize};

/// What this engine adds to the test report.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Details {
    /// The message that explains a failure.
    engine_message: Option<String>,
    quantization: Option<Quantization>,
    low_vram: Option<bool>,
    /// Backends the engine listed when it only checked the graphics card.
    devices: Option<Vec<String>>,
    /// What the engine told until it ended.
    measurements: Option<Measurements>,
}

impl Details {
    pub fn of_song(ended: &Ended, quantization: Quantization, low_vram: bool) -> Self {
        let failure = ended.output.failure.as_ref();
        Self {
            engine_message: failure.map(|failure| failure.message.clone()),
            quantization: Some(quantization),
            low_vram: Some(low_vram),
            devices: None,
            measurements: Some(ended.output.stages.measurements().clone()),
        }
    }

    pub fn of_check(ended: &Ended) -> Self {
        Self {
            engine_message: None,
            quantization: None,
            low_vram: None,
            devices: ended.output.devices.clone(),
            measurements: None,
        }
    }
}
