use super::model;
use crate::{
    catalog::{self, ModelRemoval},
    db::Database,
    state::AppState,
};
use sha2::{Digest, Sha256};
use std::path::Path;
use tokio_util::sync::CancellationToken;

fn configured(root: &Path) -> AppState {
    let db = Database::open(root).unwrap();
    let mut settings = db.settings().unwrap();
    settings.setup_complete = true;
    db.save_settings(&settings).unwrap();
    let resources = root.join("resources");
    let helper = model::executable(&resources);
    std::fs::create_dir_all(helper.parent().unwrap()).unwrap();
    std::fs::write(helper, b"fixture").unwrap();
    AppState::new(db, resources)
}

#[tokio::test]
async fn only_a_complete_verified_pair_can_opt_in_and_removal_revokes_it() {
    let temp = tempfile::tempdir().unwrap();
    let state = configured(temp.path());
    let saved = state.db.settings().unwrap();
    let root = Path::new(&saved.models_dir).join(model::FOLDER);
    std::fs::create_dir_all(&root).unwrap();
    let mut pin = model::manifest();
    for file in [&mut pin.model, &mut pin.projector] {
        file.estimated_bytes = 4;
        file.sha256 = format!("{:x}", Sha256::digest(b"good"));
        std::fs::write(root.join(&file.file), b"good").unwrap();
    }
    let projector = root.join(&pin.projector.file);
    let cancel = CancellationToken::new();
    std::fs::write(&projector, b"oops").unwrap();
    assert!(super::install::install(&state, &pin, &cancel, |_| {})
        .await
        .is_err());
    assert!(!state.db.settings().unwrap().vision_enabled);
    std::fs::write(&projector, b"good").unwrap();
    let aborted = CancellationToken::new();
    aborted.cancel();
    assert!(super::install::install(&state, &pin, &aborted, |_| {})
        .await
        .is_err());
    assert!(!state.db.settings().unwrap().vision_enabled);
    super::install::install(&state, &pin, &cancel, |_| {})
        .await
        .unwrap();
    state.db.save_settings(&saved).unwrap();
    assert!(state.db.settings().unwrap().vision_enabled);
    state.db.set_vision_enabled(false).unwrap();
    assert!(!state.db.settings().unwrap().vision_enabled);
    assert!(projector.exists());
    super::install::install(&state, &pin, &cancel, |_| {})
        .await
        .unwrap();
    let partial = root.join(format!("{}.part", pin.model.file));
    std::fs::write(&partial, b"part").unwrap();
    std::fs::write(root.join("mine.gguf"), b"keep").unwrap();
    catalog::remove_installed(&state.db, &ModelRemoval::Vision, || {
        panic!("music engine stopped")
    })
    .unwrap();
    assert!(!state.db.settings().unwrap().vision_enabled);
    assert!(!root.join(&pin.model.file).exists());
    assert!(!projector.exists());
    assert!(!partial.exists());
    assert!(root.join("mine.gguf").exists());
}

#[test]
fn image_analysis_accepts_only_small_jpegs_and_bounded_requests() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use image::{codecs::jpeg::JpegEncoder, RgbImage};
    let encode = |width| {
        let mut bytes = vec![];
        JpegEncoder::new(&mut bytes)
            .encode_image(&RgbImage::new(width, 48))
            .unwrap();
        STANDARD.encode(bytes)
    };
    assert_eq!(
        super::frames::decode(encode(512)).unwrap().dimensions(),
        (512, 48)
    );
    for frame in [
        encode(513),
        encode(15),
        STANDARD.encode(b"not an image"),
        "private".into(),
    ] {
        assert_eq!(
            super::frames::decode(frame).unwrap_err().to_string(),
            "vision_invalid_frame"
        );
    }
    let frames = vec![encode(32); 5];
    let request = |frames, duration| {
        super::Request {
            frames,
            duration: Some(duration),
        }
        .validate()
    };
    assert!(request(frames.clone(), 900.0).is_ok());
    assert!(request(frames.clone(), 900.1).is_err());
    assert!(request(frames.clone(), f64::NAN).is_err());
    assert!(request(vec![frames[0].clone(); 6], 1.0).is_err());
    assert!(request(vec!["A".repeat(131073)], 1.0).is_err());
}

#[test]
fn music_suggestions_exclude_scene_observations_and_unusable_tempo() {
    use serde_json::json;
    let music = json!({"style":"cool jazz", "mood":"gentle", "ensemble":"piano, bass, drums",
        "opening":"short piano riff", "development":"double bass enters", "ending":"soft final chord",
        "bpm":92, "timesignature":"4"});
    let mut output = json!({"era":"private", "acoustic":music, "modern":music});
    output["modern"]["style"] = json!("downtempo trip hop");
    let result = super::score::suggestions(output.to_string().as_bytes()).unwrap();
    assert!(!result.to_string().contains("private"));
    assert_eq!(
        result["suggestions"][1]["style"],
        "downtempo trip hop, gentle"
    );
    output["modern"]["bpm"] = json!(50);
    assert!(super::score::suggestions(output.to_string().as_bytes()).is_err());
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_inside_the_model_store_cannot_redirect_a_vision_download() {
    let temp = tempfile::tempdir().unwrap();
    let state = configured(temp.path());
    let root = temp.path().join("models/vision");
    std::fs::create_dir_all(&root).unwrap();
    let pin = model::manifest();
    let other = temp.path().join("other.bin");
    std::fs::write(&other, b"private").unwrap();
    std::os::unix::fs::symlink(&other, root.join(format!("{}.part", pin.model.file))).unwrap();
    let result = super::install::install(&state, &pin, &CancellationToken::new(), |_| {}).await;
    assert_eq!(result.unwrap_err().to_string(), "vision_unsafe_path");
    assert_eq!(std::fs::read(other).unwrap(), b"private");
    assert!(!state.db.settings().unwrap().vision_enabled);
}

#[cfg(unix)]
#[test]
fn the_catalog_ignores_assets_below_a_redirected_vision_folder() {
    let temp = tempfile::tempdir().unwrap();
    let state = configured(temp.path());
    let settings = state.db.settings().unwrap();
    let pin = model::manifest();
    let outside = temp.path().join("elsewhere");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join(&pin.model.file), b"unrelated").unwrap();
    std::fs::create_dir_all(&settings.models_dir).unwrap();
    std::os::unix::fs::symlink(outside, Path::new(&settings.models_dir).join(model::FOLDER))
        .unwrap();
    let verifier = crate::verification::ModelVerifier::open(&state.db.root);
    let status = serde_json::to_value(pin.status(&settings, &state.resources, &verifier)).unwrap();
    assert_eq!(status["present"], false);
    assert_eq!(status["local_bytes"], 0);
    assert_eq!(status["enabled"], false);
}
