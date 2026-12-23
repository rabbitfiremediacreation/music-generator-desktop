use super::{
    super::{privacy::without_paths, report::Run},
    answer::{self, Answer},
    start::Ended,
    LanguageModel,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// What the engine itself adds to the test report.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Details {
    /// Why the engine rejected the graphics card.
    engine_message: Option<String>,
    /// The card that did the work, named by the engine.
    engine_graphics_card: Option<String>,
    /// The chosen one. Missing when the engine only checked the graphics card.
    language_model: Option<LanguageModel>,
    /// Seconds per stage and memory use, known only after a finished run.
    measurements: Option<serde_json::Value>,
}

/// Keep the report of a run together with what the engine said about it.
pub(super) fn keep_report(
    run: &Run<'_>,
    language_model: Option<LanguageModel>,
    ended: Option<&Ended>,
    answer: Option<&Answer>,
    data: &Path,
) {
    let details = Details {
        engine_message: ended.and_then(|ended| answer::device_message(&ended.stdout)),
        engine_graphics_card: ended.and_then(|ended| graphics_card(ended, run.song.is_some())),
        language_model,
        measurements: answer.and_then(|answer| serde_json::to_value(answer).ok()),
    };
    run.keep_report(details, data);
}

/// The engine names its card only in a successful answer, which can still come with a damaged song.
fn graphics_card(ended: &Ended, rendered: bool) -> Option<String> {
    let Ended { exit_code, stdout } = ended;
    let card = match rendered {
        true => answer::read(*exit_code, stdout).map(|answer| answer.graphics_card),
        false => answer::read_check(*exit_code, stdout),
    };
    card.ok().map(|name| without_paths(&name))
}
