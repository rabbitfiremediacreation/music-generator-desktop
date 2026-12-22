//! How much of its model's text limits a song uses. Admission and the song editor share the numbers.
use crate::{
    catalog::{self, Selection},
    db::Database,
    error::{message, Result},
    generation_limits, model_conditioning,
    state::AppState,
    types::GenerateRequest,
};
use serde::Serialize;
use std::{path::Path, sync::Arc};
use tauri::State;

#[cfg(test)]
mod tests;
mod tokens;

pub(crate) use tokens::Tokenizers;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TextUnit {
    /// Unicode code points. A decomposed accent and each part of a joined emoji count separately.
    Characters,
    /// UTF-8 bytes. Only plain Latin letters, digits and punctuation take a single one.
    Bytes,
    /// Pieces of text as the tokenizer of the model cuts them.
    Tokens,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct TextBudget {
    used: usize,
    limit: usize,
    unit: TextUnit,
}

impl TextBudget {
    pub(crate) fn characters(texts: &[&str], limit: usize) -> Self {
        Self {
            used: texts.iter().map(|text| text.chars().count()).sum(),
            limit,
            unit: TextUnit::Characters,
        }
    }

    pub(crate) fn bytes(used: usize, limit: usize) -> Self {
        Self {
            used,
            limit,
            unit: TextUnit::Bytes,
        }
    }

    fn tokens(used: usize, limit: usize) -> Self {
        Self {
            used,
            limit,
            unit: TextUnit::Tokens,
        }
    }

    pub(crate) fn exceeded(&self) -> bool {
        self.used > self.limit
    }

    /// Whether this budget runs out before the other one.
    fn is_fuller_than(&self, other: &Self) -> bool {
        self.used * other.limit > other.used * self.limit
    }

    /// The one of two budgets that runs out first.
    pub(crate) fn tighter(self, other: Self) -> Self {
        if other.is_fuller_than(&self) {
            other
        } else {
            self
        }
    }
}

/// A limit of the engine's own text encoder. It applies to the description only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct TokenLimit {
    limit: u32,
    /// Whether the engine drops the rest silently instead of refusing the song.
    cut: bool,
}

/// Limits read from the pinned engines and their model configurations.
fn description_tokens(provider: &str) -> Option<TokenLimit> {
    let (limit, cut) = match provider {
        "mimetic-a0" => (128, false),
        "diffrhythm2" | "text2midi" => (512, false),
        "magenta-realtime-2" => (128, true),
        "stable-audio-3" => (256, true),
        _ => return None,
    };
    Some(TokenLimit { limit, cut })
}

/// Everything the song editor shows about text limits. Missing values mean that no limit applies.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct SongTextBudget {
    /// The texts in the form the app hands them to the model.
    text: Option<TextBudget>,
    /// Whether `text` counts the plan description and the lyrics, not description, style and lyrics.
    text_from_plan: bool,
    plan_caption: Option<TextBudget>,
    /// Description and style alone, in tokens.
    description: Option<TextBudget>,
    negative_prompt: Option<TextBudget>,
    /// The limit for `description` where the app cannot count its tokens.
    description_tokens: Option<TokenLimit>,
}

fn song_budget(
    db: &Database,
    tokenizers: &Tokenizers,
    request: &GenerateRequest,
) -> Result<SongTextBudget> {
    let selection = db.request_selection(request)?;
    let capabilities = catalog::capabilities(&selection)?;
    let caption = model_conditioning::caption(request, &selection.provider);
    let model_input = model_conditioning::runner_input(request, &selection, &caption);
    let text = generation_limits::text_budget(request, &capabilities, &model_input);
    let plan = request
        .flash
        .as_ref()
        .and_then(|options| options.prompt_budget(&request.lyrics))
        .filter(|plan| text.is_none_or(|text| plan.is_fuller_than(&text)));
    let models = db.settings()?.models_dir;
    let tokens = tokens::count(
        tokenizers,
        Path::new(&models),
        &selection,
        request,
        &model_input,
    );
    Ok(SongTextBudget {
        text: plan.or(text),
        text_from_plan: plan.is_some(),
        plan_caption: request
            .flash
            .as_ref()
            .and_then(|options| options.plan_caption_budget()),
        description: tokens.map(|tokens| tokens.description),
        negative_prompt: tokens.and_then(|tokens| tokens.negative_prompt),
        description_tokens: description_tokens(&selection.provider).filter(|_| tokens.is_none()),
    })
}

/// Refuse texts that the engine would refuse after loading its model. Texts that cannot be counted pass.
pub(crate) fn ensure_tokens(
    tokenizers: &Tokenizers,
    models: &Path,
    selection: &Selection,
    request: &GenerateRequest,
    caption: &str,
) -> Result<()> {
    let model_input = model_conditioning::runner_input(request, selection, caption);
    let Some(tokens) = tokens::count(tokenizers, models, selection, request, &model_input) else {
        return Ok(());
    };
    if tokens.description.exceeded() {
        return Err(message("text_budget_description_too_long"));
    }
    if tokens.negative_prompt.is_some_and(|text| text.exceeded()) {
        return Err(message("text_budget_negative_too_long"));
    }
    Ok(())
}

/// Measure an unfinished request. Only its model and texts matter.
#[tauri::command]
pub(crate) async fn song_text_budget(
    state: State<'_, Arc<AppState>>,
    request: GenerateRequest,
) -> Result<SongTextBudget> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        song_budget(&state.db, &state.tokenizers, &request)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}
