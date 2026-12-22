//! Tokens of a description, counted with the tokenizer file of the installed model.
use super::{description_tokens, TextBudget};
use crate::{
    catalog::{self, Selection},
    generation_limits::effective_cfg_scale,
    types::GenerateRequest,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::SystemTime,
};
use tokenizers::Tokenizer;

/// Changes when the model behind a path is installed, replaced or removed.
#[derive(Clone, PartialEq, Eq)]
struct Version {
    file: PathBuf,
    modified: Option<SystemTime>,
    bytes: u64,
}

struct Loaded {
    version: Version,
    /// Missing if the file is not a tokenizer.
    tokenizer: Option<Arc<Tokenizer>>,
}

/// Keeps the tokenizer of the model in use, so its file is read once. The larger one takes about 350 MB.
#[derive(Default)]
pub(crate) struct Tokenizers(Mutex<Option<Loaded>>);

impl Tokenizers {
    fn slot(&self) -> MutexGuard<'_, Option<Loaded>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Frees the memory once a model without a tokenizer of its own is in use.
    fn release(&self) {
        *self.slot() = None;
    }

    /// Callers that need a file which is still loading wait for it instead of reading it again.
    /// A file that cannot be read right now is tried again next time.
    fn open(&self, file: PathBuf) -> Option<Arc<Tokenizer>> {
        let metadata = file.metadata().ok();
        let mut slot = self.slot();
        let Some(metadata) = metadata else {
            *slot = None;
            return None;
        };
        let version = Version {
            file,
            modified: metadata.modified().ok(),
            bytes: metadata.len(),
        };
        if slot.as_ref().is_none_or(|loaded| loaded.version != version) {
            *slot = None;
            let content = std::fs::read(&version.file).ok()?;
            let tokenizer = parse(&content).map(Arc::new);
            *slot = Some(Loaded { version, tokenizer });
        }
        slot.as_ref()?.tokenizer.clone()
    }
}

/// The runners count the whole text, so nothing may be cut or padded.
fn parse(content: &[u8]) -> Option<Tokenizer> {
    let mut tokenizer = Tokenizer::from_bytes(content).ok()?;
    tokenizer.with_padding(None).with_truncation(None).ok()?;
    Some(tokenizer)
}

/// Token budgets of the texts that the engine encodes on their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TokenBudgets {
    pub description: TextBudget,
    pub negative_prompt: Option<TextBudget>,
}

/// Counts what the runner checks. `None` if the model has no such check or its tokenizer is not there.
pub(super) fn count(
    tokenizers: &Tokenizers,
    models: &Path,
    selection: &Selection,
    request: &GenerateRequest,
    model_input: &str,
) -> Option<TokenBudgets> {
    let Some(descriptions) = runner_descriptions(&selection.provider, request, model_input) else {
        tokenizers.release();
        return None;
    };
    let limit = description_tokens(&selection.provider)?.limit as usize;
    let tokenizer = tokenizers.open(models.join(tokenizer_file(selection)?))?;
    let tokens = |text: &str| Some(tokenizer.encode_fast(text, true).ok()?.len());
    let counts: Option<Vec<_>> = descriptions.iter().map(|text| tokens(text)).collect();
    let negative_prompt = match negative_prompt(selection, request) {
        Some(text) => Some(TextBudget::tokens(tokens(text)?, limit)),
        None => None,
    };
    Some(TokenBudgets {
        description: TextBudget::tokens(counts?.into_iter().min()?, limit),
        negative_prompt,
    })
}

/// The wordings that the runner tries one after the other. It takes the first that fits.
/// Mirrors `conditioned_prompt` in `mimetic-runtime/generate_clip.py` and `diffrhythm2-runtime/runner.py`.
fn runner_descriptions(
    provider: &str,
    request: &GenerateRequest,
    model_input: &str,
) -> Option<Vec<String>> {
    let description = model_input.trim();
    match provider {
        "mimetic-a0" => {
            let bars = request.bars?;
            let unit = if bars == 1 { "bar" } else { "bars" };
            let meter = format!("{} BPM, {bars} {unit}", request.bpm);
            Some(vec![
                format!("{description}, {meter}"),
                format!("{meter}, {description}"),
            ])
        }
        "diffrhythm2" => Some(vec![description.into()]),
        _ => None,
    }
}

/// The negative prompt of Mimetic A0, which its runner reads only with guidance.
fn negative_prompt<'a>(selection: &Selection, request: &'a GenerateRequest) -> Option<&'a str> {
    let options = request.inference_options.mimetic.as_ref()?;
    let text = options.negative_prompt.as_deref()?.trim();
    let capabilities = catalog::capabilities(selection).ok()?;
    let guidance = effective_cfg_scale(request.cfg_scale, capabilities.cfg_range()?);
    (selection.provider == "mimetic-a0" && guidance > 1.0 && !text.is_empty()).then_some(text)
}

fn tokenizer_file(selection: &Selection) -> Option<String> {
    let files = catalog::required(selection).ok()?.into_iter();
    files
        .map(|asset| asset.file)
        .find(|file| file.ends_with("tokenizer.json"))
}

#[cfg(test)]
mod tests;
