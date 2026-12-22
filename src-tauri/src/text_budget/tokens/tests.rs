use super::*;
use crate::{admission, db::Database, state::AppState, text_budget::song_budget};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;

const MIMETIC: &str = "mimetic-a0";
const DIFFRHYTHM: &str = "diffrhythm2";

fn selection(provider: &str) -> Selection {
    let mut profiles = catalog::catalog().profiles.into_iter();
    profiles
        .find(|profile| profile.selection.provider == provider)
        .unwrap()
        .selection
}

/// A tokenizer with one token per word. Its file asks for cutting and padding, which must not count.
fn words(folder: &Path, provider: &str) -> PathBuf {
    let file = folder.join(tokenizer_file(&selection(provider)).unwrap());
    let tokenizer = json!({
        "version": "1.0",
        "truncation": {"direction": "Right", "max_length": 5, "strategy": "LongestFirst", "stride": 0},
        "padding": {"strategy": {"Fixed": 50}, "direction": "Right", "pad_to_multiple_of": null,
            "pad_id": 0, "pad_type_id": 0, "pad_token": "?"},
        "added_tokens": [], "normalizer": null, "post_processor": null, "decoder": null,
        "pre_tokenizer": {"type": "WhitespaceSplit"},
        "model": {"type": "WordLevel", "vocab": {"?": 0}, "unk_token": "?"}
    });
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, tokenizer.to_string()).unwrap();
    file
}

fn request(provider: &str, description_words: usize) -> GenerateRequest {
    let text = "word ".repeat(description_words);
    let sung = provider == DIFFRHYTHM;
    GenerateRequest {
        model_selection: Some(selection(provider)),
        prompt: text.trim().into(),
        lyrics: if sung { "[verse]\nLa la" } else { "" }.into(),
        instrumental: !sung,
        duration: 8.0,
        bpm: 120,
        bars: (!sung).then_some(4),
        ..Default::default()
    }
}

/// The app's settings point at a fresh model folder.
fn state(root: &Path) -> (AppState, PathBuf) {
    let models = root.join("models");
    let db = Database::open(root).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = models.to_string_lossy().into_owned();
    settings.setup_complete = true;
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, root.into());
    state.restore_setup().unwrap();
    (state, models)
}

fn budget(state: &AppState, request: &GenerateRequest) -> crate::text_budget::SongTextBudget {
    song_budget(&state.db, &state.tokenizers, request).unwrap()
}

fn admitted(state: &AppState, models: &Path, request: &GenerateRequest) -> Result<(), String> {
    let selection = request.model_selection.as_ref().unwrap();
    let caption = crate::model_conditioning::caption(request, &selection.provider);
    crate::text_budget::ensure_tokens(&state.tokenizers, models, selection, request, &caption)
        .map_err(|error| error.to_string())
}

#[test]
fn a_description_is_refused_exactly_where_its_budget_ends() {
    let root = tempfile::tempdir().unwrap();
    let (state, models) = state(root.path());
    for (provider, limit, added) in [(MIMETIC, 128, 4), (DIFFRHYTHM, 512, 0)] {
        words(&models, provider);
        for (used, result) in [
            (limit, Ok(())),
            (limit + 1, Err("text_budget_description_too_long".into())),
        ] {
            let request = request(provider, used - added);
            let budget = budget(&state, &request);
            assert_eq!(budget.description, Some(TextBudget::tokens(used, limit)));
            assert_eq!(budget.description_tokens, None);
            assert_eq!(admitted(&state, &models, &request), result);
        }
    }
}

#[test]
fn the_negative_prompt_counts_on_its_own_and_only_with_guidance() {
    let root = tempfile::tempdir().unwrap();
    let (state, models) = state(root.path());
    words(&models, MIMETIC);
    let with = |words: usize, cfg_scale: f64| {
        let mut request = request(MIMETIC, 3);
        request.cfg_scale = Some(cfg_scale);
        request.inference_options.mimetic = Some(crate::inference_options::MimeticOptions {
            negative_prompt: Some("noise ".repeat(words)),
        });
        let budget = budget(&state, &request).negative_prompt;
        (budget, admitted(&state, &models, &request))
    };
    assert_eq!(with(128, 6.0), (Some(TextBudget::tokens(128, 128)), Ok(())));
    let refused = Err("text_budget_negative_too_long".into());
    assert_eq!(
        with(129, 6.0),
        (Some(TextBudget::tokens(129, 128)), refused)
    );
    assert_eq!(with(129, 1.0), (None, Ok(())));
    assert_eq!(with(0, 6.0), (None, Ok(())));
}

#[test]
fn the_count_follows_the_installed_file() {
    let root = tempfile::tempdir().unwrap();
    let (state, models) = state(root.path());
    let request = request(MIMETIC, 500);
    let counted = || {
        let budget = budget(&state, &request);
        assert_ne!(
            budget.description.is_some(),
            budget.description_tokens.is_some()
        );
        assert_eq!(
            admitted(&state, &models, &request).is_err(),
            budget.description.is_some()
        );
        budget.description.is_some()
    };
    assert!(!counted());
    let file = words(&models, MIMETIC);
    assert!(counted());
    std::fs::write(&file, "{\"version\":").unwrap();
    assert!(!counted());
    words(&models, MIMETIC);
    assert!(counted());
    std::fs::remove_file(&file).unwrap();
    assert!(!counted());
}

#[test]
fn an_unchanged_file_is_read_once() {
    let root = tempfile::tempdir().unwrap();
    let file = words(root.path(), MIMETIC);
    let tokenizers = Tokenizers::default();
    let first = tokenizers.open(file.clone()).unwrap();
    assert!(Arc::ptr_eq(&first, &tokenizers.open(file).unwrap()));
}

#[cfg(unix)]
#[test]
fn a_file_that_was_locked_for_a_moment_is_read_again() {
    use std::{fs::Permissions, os::unix::fs::PermissionsExt};
    let root = tempfile::tempdir().unwrap();
    let file = words(root.path(), MIMETIC);
    let tokenizers = Tokenizers::default();
    std::fs::set_permissions(&file, Permissions::from_mode(0o000)).unwrap();
    assert!(tokenizers.open(file.clone()).is_none());
    std::fs::set_permissions(&file, Permissions::from_mode(0o600)).unwrap();
    assert!(tokenizers.open(file).is_some());
}

#[test]
fn a_model_without_a_token_count_frees_the_tokenizer() {
    let root = tempfile::tempdir().unwrap();
    let (state, models) = state(root.path());
    words(&models, DIFFRHYTHM);
    budget(&state, &request(DIFFRHYTHM, 3));
    assert!(state.tokenizers.slot().is_some());
    budget(&state, &request("ace-music-flash", 3));
    assert!(state.tokenizers.slot().is_none());
}

#[test]
fn both_wordings_of_the_mimetic_runner_are_tried() {
    let mut request = request(MIMETIC, 0);
    let wordings = |request: &GenerateRequest| runner_descriptions(MIMETIC, request, " Loop ");
    assert_eq!(
        wordings(&request).unwrap(),
        ["Loop, 120 BPM, 4 bars", "120 BPM, 4 bars, Loop"]
    );
    request.bars = Some(1);
    assert_eq!(
        wordings(&request).unwrap(),
        ["Loop, 120 BPM, 1 bar", "120 BPM, 1 bar, Loop"]
    );
    request.bars = None;
    assert_eq!(wordings(&request), None);
}

/// Swaps the verified placeholder of the tokenizer for a readable one that also counts as verified.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn install_words(data: &Path, models: &Path) {
    let file = words(models, MIMETIC).canonicalize().unwrap();
    let modified = file.metadata().unwrap().modified().unwrap();
    let modified = modified.duration_since(std::time::UNIX_EPOCH).unwrap();
    let proofs = data.join("verified-models.json");
    let mut verified: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&proofs).unwrap()).unwrap();
    let proof = &mut verified["entries"][file.to_str().unwrap()];
    proof[1] = json!(file.metadata().unwrap().len());
    proof[2] = json!(modified.as_nanos());
    std::fs::write(proofs, verified.to_string()).unwrap();
}

/// Everything admission asks for apart from the engine itself, which never starts.
/// `None` where this Mac cannot run Mimetic A0.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn mimetic_installed(root: &Path) -> Option<(AppState, PathBuf)> {
    let (state, models) = state(root);
    let selection = selection(MIMETIC);
    let profile = catalog::catalog().profile(&selection).unwrap().clone();
    profile.platform(crate::hardware::inspect()).ok()?;
    for file in [
        "engine/mimetic-synth",
        "engine/pytorch/PYTORCH_RUNTIME.json",
    ] {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, b"x").unwrap();
    }
    crate::verification::install_for_test(root, &models, &[selection]);
    Some((state, models))
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[test]
fn a_song_with_too_many_tokens_never_reaches_the_queue() {
    let root = tempfile::tempdir().unwrap();
    let Some((state, models)) = mimetic_installed(root.path()) else {
        return;
    };
    let generate = |words| admission::generate(&state, request(MIMETIC, words));
    assert_eq!(generate(500).unwrap().len(), 1);
    install_words(root.path(), &models);
    let refused = generate(125).unwrap_err().to_string();
    assert_eq!(refused, "text_budget_description_too_long");
    assert_eq!(generate(124).unwrap().len(), 1);
    assert_eq!(state.db.queue().unwrap()["queued"], 2);
}

/// The test holds the tokenizer slot, as a file that is still loading would.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[test]
fn a_loading_tokenizer_does_not_block_the_runtime() {
    use std::{sync::mpsc, time::Duration};
    let root = tempfile::tempdir().unwrap();
    let Some((state, models)) = mimetic_installed(root.path()) else {
        return;
    };
    install_words(root.path(), &models);
    let (answer, answered) = mpsc::channel();
    std::thread::scope(|scope| {
        let loading = state.tokenizers.slot();
        let song = scope.spawn(|| admission::generate(&state, request(MIMETIC, 3)));
        std::thread::sleep(Duration::from_millis(500));
        scope.spawn(|| answer.send(state.runtime.is_busy()));
        let free = answered.recv_timeout(Duration::from_secs(5));
        assert!(!song.is_finished());
        drop(loading);
        assert_eq!(free, Ok(false));
        assert_eq!(song.join().unwrap().unwrap().len(), 1);
    });
}

#[derive(Deserialize)]
struct Reference {
    text: String,
    #[serde(default)]
    bpm: u32,
    bars: Option<u32>,
    tokens: usize,
    fits: bool,
    negative: Option<usize>,
}

/// The expected numbers come from `scripts/desktop/token-counts.py`, which runs the check of the Python runner.
#[test]
#[ignore = "needs a model folder with the tokenizer files of Mimetic A0 and DiffRhythm 2"]
fn counts_match_the_python_runners() {
    let models = PathBuf::from(std::env::var_os("MUSIC_TOKENIZER_QA").unwrap());
    let references = include_str!("../../../tests/fixtures/token-counts.json");
    let references: HashMap<String, Vec<Reference>> = serde_json::from_str(references).unwrap();
    let tokenizers = Tokenizers::default();
    for (provider, references) in references {
        let selection = selection(&provider);
        for reference in references {
            let request = GenerateRequest {
                bpm: reference.bpm,
                bars: reference.bars,
                inference_options: serde_json::from_value(
                    json!({"mimetic": {"negative_prompt": reference.text}}),
                )
                .unwrap(),
                ..Default::default()
            };
            let count = count(&tokenizers, &models, &selection, &request, &reference.text).unwrap();
            let limit = if provider == MIMETIC { 128 } else { 512 };
            let expected = TextBudget::tokens(reference.tokens, limit);
            assert_eq!(count.description, expected, "{provider} {}", reference.text);
            assert_eq!(count.description.exceeded(), !reference.fits);
            let negative = reference
                .negative
                .map(|used| TextBudget::tokens(used, limit));
            assert_eq!(count.negative_prompt, negative, "{}", reference.text);
        }
    }
}
