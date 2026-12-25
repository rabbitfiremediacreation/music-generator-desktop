//! Adapters of the models that can be trained on this computer.
use super::*;
use crate::lora::fixtures::{self, Files};
use std::collections::HashSet;

impl Place {
    fn trained(&self, name: &str, files: &Files) -> PathBuf {
        let folder = self.root.path().join("mine").join(name);
        files.write(&folder);
        folder
    }

    async fn label(&self, files: &Files, label: Label) -> std::result::Result<Adapter, String> {
        let folder = self.trained("checkpoint", files);
        self.keep(folder, label, &CancellationToken::new())
            .await
            .map_err(|error| error.to_string())
    }
}

fn named(name: &str, candidate: bool) -> Label {
    Label {
        name: Some(name.into()),
        family: Some("stable-audio-3-small-music"),
        trained: Some(Trained {
            candidate,
            ..Default::default()
        }),
    }
}

#[tokio::test]
async fn chosen_files_are_assigned_to_the_model_they_were_trained_for() {
    let place = Place::new();
    let stable = place.trained("Harbour", &fixtures::stable_audio(500));
    place.import(stable).await.unwrap();
    let ace = place.trained("Lanterns", &fixtures::ace_step(500));
    let id = place.import(ace).await.unwrap();
    let family = |name: &str, base: &str| (name.to_owned(), base.to_owned(), true);
    assert_eq!(
        fixtures::kept(&place.models()),
        [
            family("Harbour", "stable-audio-3-small-music"),
            family("Lanterns", "acestep-v15-sft"),
        ]
    );
    let xl = place.trained("Towers", &fixtures::ace_step_xl(500));
    let xl = place.import(xl).await.unwrap();
    let xl = crate::lora::read(&place.models(), &xl).unwrap();
    assert_eq!(xl.base.as_deref(), Some("acestep-v15-xl-sft"));
    let ace = crate::lora::read(&place.models(), &id).unwrap();
    assert_eq!((ace.license, ace.trained.is_none()), (None, true));
}

#[tokio::test]
async fn an_adapter_has_to_fit_the_installed_model() {
    let place = Place::new();
    fixtures::install_stable_audio(&place.models());
    let files = fixtures::stable_audio(500);
    let kept = place.label(&files, named("Fits", false)).await.unwrap();
    assert_eq!(
        kept.license.as_deref(),
        Some("Stability AI Community License")
    );
    let name = "decoder.layers.0.self_attn.q_proj.weight";
    let model = place.models().join("acestep-v15-sft-Q8_0.gguf");
    fixtures::install_model(&model, &[(name, [8, 7])]);
    let ace = place.trained("Too wide", &fixtures::ace_step(500));
    assert_eq!(
        place.import(ace.clone()).await,
        Err("lora_incompatible".into())
    );
    fixtures::install_model(&model, &[(name, [8, 6])]);
    assert!(place.import(ace).await.is_ok());
}

#[tokio::test]
async fn a_checkpoint_of_another_model_or_a_damaged_one_is_not_taken_over() {
    let place = Place::new();
    let other = place
        .label(&fixtures::ace_step(1), named("Other", false))
        .await;
    assert_eq!(other.err().as_deref(), Some("lora_incompatible"));
    let (sft, xl) = (fixtures::ace_step(1), fixtures::ace_step_xl(1));
    for (files, family) in [(&sft, "acestep-v15-xl-sft"), (&xl, "acestep-v15-sft")] {
        let label = Label {
            family: Some(family),
            ..named("Mixed up", false)
        };
        let refused = place.label(files, label).await.err();
        assert_eq!(refused.as_deref(), Some("lora_incompatible"));
    }
    let mut damaged = fixtures::stable_audio(1);
    damaged.weights.pop();
    let damaged = place.label(&damaged, named("Damaged", false));
    assert_eq!(damaged.await.err().as_deref(), Some("lora_invalid_weights"));
    assert!(fixtures::kept(&place.models()).is_empty());
}

#[tokio::test]
async fn candidates_stay_hidden_until_they_are_taken_over_or_removed() {
    let place = Place::new();
    let (first, second) = (fixtures::stable_audio(1), fixtures::stable_audio(2));
    let offered = || fixtures::offered(&place.data(), &place.models());
    let hidden = place.label(&first, named("Hidden", true)).await.unwrap();
    let other = place.label(&second, named("Other", true)).await.unwrap();
    assert!(offered().is_empty());

    let taken = place.label(&first, named("Taken", false)).await.unwrap();
    assert_eq!(taken.id, hidden.id);
    assert_eq!(offered(), ["Taken"]);
    let again = place.label(&first, named("Again", true)).await.unwrap();
    assert!(!again.is_candidate());
    assert_eq!(offered(), ["Taken"]);

    let models = place.models();
    assert!(!remove_candidates(&models, &HashSet::from([other.id])));
    assert_eq!(fixtures::kept(&models).len(), 2);
    assert!(remove_candidates(&models, &HashSet::new()));
    assert_eq!(fixtures::kept(&models).len(), 1);
}

#[tokio::test]
async fn a_comparison_repairs_a_damaged_adapter_without_hiding_it() {
    let place = Place::new();
    let files = fixtures::stable_audio(1);
    let taken = place.label(&files, named("Taken", false)).await.unwrap();
    let folder = place.models().join(MODEL_FOLDER).join(taken.id);
    std::fs::write(folder.join(WEIGHTS), "damaged").unwrap();
    place.label(&files, named("Hidden", true)).await.unwrap();
    assert_eq!(place.adapters(), [("Taken".into(), true)]);
}

#[test]
fn an_interrupted_run_leaves_no_candidates_and_no_half_copies() {
    let place = Place::new();
    let half = place.models().join(STAGING_FOLDER).join(".tmpabc");
    let download = place.models().join(STAGING_FOLDER).join("a".repeat(64));
    for folder in [&half, &download] {
        std::fs::create_dir_all(folder).unwrap();
    }
    recover(&place.models(), &HashSet::new());
    assert!(!half.exists() && download.exists());
}

#[tokio::test]
#[ignore = "requires an adapter of each trainer, see docs/lora-training/uebernehmen.md"]
async fn real_trained_adapters_are_recognised() {
    let place = Place::new();
    for (variable, family) in [
        ("MUSIC_LORA_STABLE_ADAPTER", "stable-audio-3-small-music"),
        ("MUSIC_LORA_QA_TRAINED", "acestep-v15-sft"),
    ] {
        let folder = PathBuf::from(std::env::var_os(variable).unwrap());
        let label = Label {
            family: Some(family),
            ..Default::default()
        };
        let adapter = place
            .keep(folder, label, &CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(adapter.base.as_deref(), Some(family));
    }
    assert_eq!(fixtures::offered(&place.data(), &place.models()).len(), 2);
}
