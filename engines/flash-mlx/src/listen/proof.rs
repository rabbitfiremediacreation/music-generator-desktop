//! How much of a recording survives its latents and its music tokens, rendered by the engine's
//! own models. Run by hand with real files; the results are for ears, too.

use super::Listener;
use crate::{
    audio,
    condition::Texts,
    model::{
        decoder::Decoder,
        dit::{Condition, Sampler, LATENT_WIDTH},
        precision::DitPrecision,
    },
    plan::{Plan, INSTRUMENTAL, TOKENS_PER_SECOND},
    render::{Renderer, Sink, Take},
    solver::Method,
    stages::{Composer, Song, State},
    timeline::Timeline,
    Console,
};
use anyhow::Result;
use mlx_rs::Array;
use std::path::{Path, PathBuf};
use training_kit::wav::{self, Stereo};

#[derive(Default)]
struct Recorder(Vec<f32>);

impl Sink for Recorder {
    fn cancelled(&self) -> bool {
        false
    }

    fn rendered(&mut self, _: usize, _: usize) {}

    fn audio(&mut self, samples: &[f32], _: &Timeline) -> Result<()> {
        self.0.extend_from_slice(samples);
        Ok(())
    }
}

fn stereo(interleaved: &[f32]) -> Stereo {
    let channel = |side: usize| interleaved.iter().skip(side).step_by(2).copied().collect();
    Stereo([channel(0), channel(1)])
}

fn path(name: &str) -> PathBuf {
    std::env::var(name)
        .unwrap_or_else(|_| panic!("Set {name}"))
        .into()
}

fn condition(models: &Path, caption: &str, codes: usize) -> Condition {
    let plan = Plan {
        duration: codes as f64 / TOKENS_PER_SECOND,
        ..Default::default()
    };
    let texts = Texts::new(&plan, caption, INSTRUMENTAL);
    let text = crate::tokens::Text::open(&path("FLASH_LANGUAGE_MODEL")).unwrap();
    let encode = |part: &str| text.encode(part).unwrap();
    let (caption, lyrics) = (encode(&texts.caption), encode(&texts.lyrics));
    Condition::encode(&models.join("dit"), caption, lyrics, 8).unwrap()
}

/// Render `codes` as a listener of the app would hear them, before the mastering.
fn render(renderer: &Renderer, codes: &[u32], condition: &Condition) -> (Vec<f32>, Array) {
    let sampler = Sampler {
        method: Method::default(),
        seed: 1,
        steps: Method::default().default_steps(),
        guidance: 1.0,
    };
    let take = Take {
        music: codes,
        condition,
        sampler: &sampler,
        redo: 16,
    };
    let (mut recorder, mut timeline) = (Recorder::default(), Timeline::default());
    renderer.whole(&take, &mut timeline, &mut recorder).unwrap();
    let shape = [codes.len() as i32, LATENT_WIDTH];
    (recorder.0, Array::from_slice(timeline.latents(), &shape))
}

/// Mean cosine of the rows of two latents.
fn cosine(left: &Array, right: &Array) -> f32 {
    let dot = |a: &Array, b: &Array| (a * b).sum_axis(-1, false).unwrap();
    let lengths = (dot(left, left) * dot(right, right)).sqrt().unwrap();
    let cosines = dot(left, right) / lengths;
    cosines.mean(None).unwrap().item_exact::<f32>()
}

/// Songs of the engine are the one case where the right latents and tokens are known. The
/// publishers state a cosine of 0.99 and between 23 and 29 percent of the tokens.
#[test]
#[ignore = "needs the model files"]
fn the_engine_hears_its_own_songs() {
    let (models, out) = (path("FLASH_MODELS"), path("FLASH_OUT"));
    let captions = [
        "a warm acoustic folk song with fingerpicked guitar and soft percussion, instrumental",
        "energetic electronic dance music with a driving bass and bright synths, instrumental",
    ];
    let language = path("FLASH_LANGUAGE_MODEL");
    let composer = Composer::open(&language, &models.join("drafter"), 8, None).unwrap();
    let written: Vec<Vec<u32>> = captions
        .iter()
        .map(|caption| {
            let song = serde_json::json!({
                "caption": caption, "lyrics": INSTRUMENTAL, "seed": 11, "compose": false, "duration": 30,
            });
            let song: Song = serde_json::from_value(song).unwrap();
            let mut state = State::default();
            let song = song.prepared().unwrap();
            composer.write(&song, &mut state, &mut Console::default()).unwrap();
            state.music
        })
        .collect();
    drop(composer);
    let renderer = Renderer::open(&models, DitPrecision::Bf16).unwrap();
    let rendered: Vec<_> = captions
        .iter()
        .zip(&written)
        .map(|(caption, codes)| render(&renderer, codes, &condition(&models, caption, codes.len())))
        .collect();
    drop(renderer);
    let listener = Listener::open(&language, &path("FLASH_TOKENIZER")).unwrap();
    for (index, ((codes, (samples, latents)), caption)) in
        written.iter().zip(rendered).zip(captions).enumerate()
    {
        audio::write_wav(&samples, &out.join(format!("song-{index}.wav"))).unwrap();
        let heard = listener.encoder.encode(stereo(&samples)).unwrap();
        let cosine = cosine(&heard, &latents);
        let named = listener.name(&heard, caption, INSTRUMENTAL).unwrap();
        let from_truth = listener.name(&latents, caption, INSTRUMENTAL).unwrap();
        let share = |named: &[u32]| {
            let right = named.iter().zip(codes).filter(|(a, b)| a == b).count();
            right as f32 / codes.len() as f32
        };
        println!(
            "song {index}: latent cosine {cosine:.4}, tokens right {:.3}, from the true latents {:.3}, {} tokens",
            share(&named), share(&from_truth), codes.len()
        );
        assert!(cosine > 0.95 && share(&named) > 0.15);
    }
}

/// Writes every WAV file in `FLASH_RECORDINGS` to `FLASH_OUT` from its latents and from its
/// tokens, for ears.
#[test]
#[ignore = "needs the model files and recordings"]
fn recordings_from_their_latents_and_their_tokens() {
    let (models, out) = (path("FLASH_MODELS"), path("FLASH_OUT"));
    let caption = std::env::var("FLASH_CAPTION").unwrap_or_default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(path("FLASH_RECORDINGS"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|file| file.extension().is_some_and(|kind| kind == "wav"))
        .collect();
    files.sort();
    let listener = Listener::open(&path("FLASH_LANGUAGE_MODEL"), &path("FLASH_TOKENIZER")).unwrap();
    let heard: Vec<_> = files
        .iter()
        .map(|file| {
            let latents = listener.encoder.encode(wav::read(file).unwrap()).unwrap();
            let codes = listener.name(&latents, &caption, INSTRUMENTAL).unwrap();
            (latents, codes)
        })
        .collect();
    drop(listener);
    let decoder = Decoder::open(&models.join("decoder")).unwrap();
    let renderer = Renderer::open(&models, DitPrecision::Bf16).unwrap();
    for (file, (latents, codes)) in files.iter().zip(heard) {
        let from_latents = decoder.decode(&latents, 0, || Ok(())).unwrap();
        let (from_tokens, _) = render(
            &renderer,
            &codes,
            &condition(&models, &caption, codes.len()),
        );
        let name = file.file_stem().unwrap().to_string_lossy();
        for (way, samples) in [("latents", from_latents), ("tokens", from_tokens)] {
            audio::write_wav(&samples, &out.join(format!("{name}-{way}.wav"))).unwrap();
        }
    }
}
