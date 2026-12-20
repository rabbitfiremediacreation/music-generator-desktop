use crate::{
    catalog::{self, ProviderProfile, Selection},
    db::Database,
    types::{GenerateRequest, RemixMode, RemixOptions},
};
use serde_json::{json, Value};
use std::path::Path;

pub(super) const DESCRIPTION: &str = "  Slowly builds。  ";
pub(super) const STYLE: &str = "  爵士, cello  ";
pub(super) const LYRICS: &str = "[Verse]\nWe keep the light on";
pub(super) const TEXT_CASES: [&str; 3] = [
    "Slowly builds。",
    "爵士, cello",
    "Slowly builds。 爵士, cello",
];
pub(super) const STYLE_FIRST_CASES: [&str; 3] = [
    "Slowly builds。",
    "爵士, cello",
    "爵士, cello, Slowly builds。",
];

pub(super) fn each_profile(
    provider: &str,
    expected: [&str; 3],
    mut assert_runner: impl FnMut(&ProviderProfile, &Value, &str),
) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let catalog = catalog::catalog();
    let mut profiles = catalog
        .profiles
        .iter()
        .filter(|p| p.selection.provider == provider)
        .peekable();
    assert!(
        profiles.peek().is_some(),
        "No {provider} profiles in the catalog"
    );
    for profile in profiles {
        let caps = &profile.capabilities;
        let reference_audio = caps.reference_audio.then(|| save_reference(root.path()));
        let bars = caps.bars.as_ref().map(|choices| choices[0]);
        let style = if provider == "mulacover" {
            "  genre:[爵士]; instrument:[cello]  "
        } else {
            STYLE
        };
        let request = GenerateRequest {
            lyrics: if caps.lyrics {
                LYRICS.into()
            } else {
                String::new()
            },
            duration: f64::from(caps.min_duration),
            model_selection: Some(profile.selection.clone()),
            instrumental: caps.instrumental && !caps.lyrics,
            seed: 42,
            bpm: if bars.is_some() { 120 } else { 0 },
            bars,
            reference_audio,
            ..Default::default()
        };
        each_input(&db, request, style, expected, |params, text| {
            assert_runner(profile, params, text);
        });
    }
}

fn each_input(
    db: &Database,
    mut request: GenerateRequest,
    style: &str,
    expected: [&str; 3],
    mut assert_runner: impl FnMut(&Value, &str),
) {
    let selection = request.model_selection.as_ref().unwrap().synthesis.clone();
    assert!(db.enqueue(&request).is_err(), "Empty input for {selection}");
    for ((prompt, style), expected) in [(DESCRIPTION, ""), ("", style), (DESCRIPTION, style)]
        .into_iter()
        .zip(expected)
    {
        request.prompt = prompt.into();
        request.style = style.into();
        let id = db
            .enqueue(&request)
            .unwrap_or_else(|error| panic!("{selection}: {error}"))
            .remove(0);
        let (claimed, params) = db.claim_next().unwrap().unwrap();
        assert_eq!(id, claimed);
        assert_eq!(params["prompt"], prompt);
        assert_eq!(params["style"], style);
        assert_eq!(params["lyrics"], request.lyrics);
        assert_runner(&params, expected);
    }
}

fn save_reference(root: &Path) -> String {
    let id = "a".repeat(64);
    let folder = root.join("reference-audio");
    std::fs::create_dir_all(&folder).unwrap();
    let mut wav = b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
    wav.extend(16_000u32.to_le_bytes());
    wav.extend(32_000u32.to_le_bytes());
    wav.extend(b"\x02\0\x10\0data\x04\0\0\0\0\0\x01\0");
    std::fs::write(folder.join(format!("{id}.wav")), wav).unwrap();
    id
}

pub(super) fn option<'a>(args: &'a [String], key: &str) -> &'a str {
    args.windows(2).find(|pair| pair[0] == key).unwrap()[1].as_str()
}

#[test]
fn all_ace_step_checkpoints_send_the_saved_caption_to_the_runner() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let catalog = catalog::catalog();
    let language = catalog.basic_models.language[0].clone();
    let models: Vec<_> = catalog
        .models
        .iter()
        .filter(|model| model.provider == "ace-step" && model.role == "synthesis")
        .collect();
    assert!(!models.is_empty());
    for model in models {
        let selection = Selection {
            provider: model.provider.clone(),
            synthesis: model.file.clone(),
            language: language.clone(),
        };
        let request = GenerateRequest {
            lyrics: LYRICS.into(),
            instrumental: false,
            duration: 60.0,
            model_selection: Some(selection),
            seed: 42,
            ..Default::default()
        };
        each_input(
            &db,
            request,
            STYLE,
            STYLE_FIRST_CASES,
            |params, expected| {
                let mut runner = json!({"synth_model": model.file});
                super::ace::overlay_runner_fields(params, &mut runner);
                assert_eq!(runner["caption"], expected);
                assert_eq!(runner["caption"], params["model_input"]);
                assert_eq!(runner["lyrics"], LYRICS);
            },
        );
    }
}

#[tokio::test]
async fn queued_description_and_style_reach_each_ace_remix_mode_as_one_caption() {
    use axum::{extract::Multipart, http::StatusCode, routing::post, Router};
    use tokio_util::sync::CancellationToken;

    let (received, mut requests) = tokio::sync::mpsc::unbounded_channel();
    let router = Router::new().route(
        "/synth",
        post(move |mut parts: Multipart| async move {
            let part = parts.next_field().await.unwrap().unwrap();
            assert_eq!(part.name(), Some("request"));
            let request: Value = serde_json::from_str(&part.text().await.unwrap()).unwrap();
            received.send(request).unwrap();
            StatusCode::UNPROCESSABLE_ENTITY
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let client = super::client::EngineClient::new(url.clone(), url, 0.01, 0.1).unwrap();
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let reference = save_reference(root.path());
    let path = crate::reference_audio::resolve(root.path(), &reference).unwrap();
    let selection = Selection {
        provider: "ace-step".into(),
        synthesis: "acestep-v15-base-Q8_0.gguf".into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    };
    for mode in [
        RemixMode::Cover,
        RemixMode::Close,
        RemixMode::Repaint,
        RemixMode::Extract,
        RemixMode::Complete,
    ] {
        let mut request = GenerateRequest {
            model_selection: Some(selection.clone()),
            reference_audio: Some(reference.clone()),
            remix: Some(RemixOptions {
                extension: None,
                origin: None,
                mode,
                source_song_id: None,
            }),
            prompt: DESCRIPTION.into(),
            style: STYLE.into(),
            lyrics: LYRICS.into(),
            instrumental: false,
            seed: 42,
            ..Default::default()
        };
        if matches!(mode, RemixMode::Extract | RemixMode::Complete) {
            request.inference_options.ace = Some(super::ace::AceOptions {
                track: Some("drums".into()),
                ..Default::default()
            });
        }
        let id = db.enqueue(&request).unwrap().remove(0);
        let params = db.song(&id).unwrap().params;
        assert!(client
            .remix(
                &params,
                &selection.synthesis,
                &path,
                &CancellationToken::new(),
                |_| {}
            )
            .await
            .is_err());
        let runner = requests.try_recv().unwrap();
        assert_eq!(runner["caption"], "爵士, cello, Slowly builds。");
        assert_eq!(runner["caption"], params["model_input"]);
        assert_eq!(runner["lyrics"], LYRICS);
        assert_eq!(runner["task_type"], json!(mode));
    }
    let song = json!({"lyrics": LYRICS, "vocal_language": "de", "bpm": 92, "keyscale": "G major"});
    let sung = client
        .new_lyrics(
            "acestep-v15-xl-sft-Q8_0.gguf",
            song.clone(),
            &path,
            &CancellationToken::new(),
            |_| {},
        )
        .await;
    assert!(sung.is_err());
    let runner = requests.try_recv().unwrap();
    assert_eq!(runner["task_type"], "cover");
    assert_eq!(runner["audio_cover_strength"], 0.5);
    assert_eq!(runner["inference_steps"], 50);
    for (field, value) in song.as_object().unwrap() {
        assert_eq!(&runner[field], value);
    }
    server.abort();
}
