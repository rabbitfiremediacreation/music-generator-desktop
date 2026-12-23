//! Comparison with the official Python runtime. Runs only by hand, see `tests/reference.py`.

use crate::{
    condition::Texts,
    model::{
        decoder::Decoder,
        dit::{Condition, Dit, Sampler, Stretch},
        language::LanguageModel,
        lora::{Pairs, Source},
        precision::DitPrecision,
    },
    plan::{self, Plan},
    rounds::Call,
    sampling::Stages,
    solver::Method,
    stages::{Composer, Step},
    tokens::Text,
};
use mlx_rs::{ops, ops::indexing::IndexOp, Array, Dtype};
use serde_json::Value;
use std::{collections::HashMap, path::PathBuf};

struct Reference {
    models: PathBuf,
    values: Value,
    arrays: HashMap<String, Array>,
}

impl Reference {
    /// FLASH_MODELS is the model folder, FLASH_REFERENCE the output folder of the script.
    fn open() -> Self {
        let folder = |name: &str| {
            PathBuf::from(std::env::var(name).unwrap_or_else(|_| panic!("Set {name}")))
        };
        let reference = folder("FLASH_REFERENCE");
        Self {
            models: folder("FLASH_MODELS"),
            values: serde_json::from_slice(
                &std::fs::read(reference.join("reference.json")).unwrap(),
            )
            .unwrap(),
            arrays: Array::load_safetensors(reference.join("reference.safetensors")).unwrap(),
        }
    }

    fn ids(&self, value: &Value) -> Vec<u32> {
        serde_json::from_value(value.clone()).unwrap()
    }

    /// The adapter the reference was recorded with, if any.
    fn adapter(&self) -> Option<Pairs> {
        let lora = &self.values["lora"];
        let file = PathBuf::from(lora["file"].as_str()?);
        let scale = lora["scale"].as_f64().unwrap() as f32;
        Some(Source::open(file, scale).unwrap().load().unwrap())
    }

    fn bits(&self) -> i32 {
        self.values["bits"].as_i64().unwrap() as i32
    }

    fn language_model(&self) -> PathBuf {
        self.models.join(format!("lm-mlx-{}bit", self.bits()))
    }

    /// Relative error of `actual`, as the norm of the difference over the norm of the reference.
    fn error(&self, name: &str, actual: &Array) -> f32 {
        let expected = &self.arrays[name];
        assert_eq!(actual.shape(), expected.shape(), "{name}");
        let difference = actual.as_dtype(Dtype::Float32).unwrap() - expected;
        let norm = |x: &Array| {
            x.square()
                .unwrap()
                .sum(None)
                .unwrap()
                .sqrt()
                .unwrap()
                .item_exact::<f32>()
        };
        let error = norm(&difference) / norm(expected);
        println!("{name}: relative error {error:.2e}");
        error
    }

    fn generate(&self, method: Method, guidance: f32) -> Array {
        // Start from the recorded texts so that only the diffusion transformer is compared.
        let text = |name: &str| self.arrays[name].as_dtype(Dtype::Bfloat16).unwrap();
        let condition = Condition {
            caption: text("caption"),
            lyrics: text("lyrics"),
        };
        let sampler = Sampler {
            method,
            seed: self.values["seed"].as_u64().unwrap(),
            steps: self.values["steps"].as_u64().unwrap() as u32,
            guidance,
        };
        let music = self.ids(&self.values["music"]);
        Dit::open(&self.models.join("dit"), DitPrecision::default())
            .unwrap()
            .generate(&music, &condition, &sampler, Stretch::Whole, |_| Ok(()))
            .unwrap()
    }
}

#[test]
#[ignore = "needs the model files and a recorded reference"]
fn texts_and_tokens_match() {
    let reference = Reference::open();
    let values = &reference.values;
    let text = Text::open(&reference.language_model()).unwrap();
    let option = |name: &str| values["options"][name].as_str().unwrap();
    let (caption, lyrics) = (option("caption"), option("lyrics"));
    let (written, score) = (
        values["plan"].as_str().unwrap(),
        values["score"].as_str().unwrap(),
    );
    let prompt = format!(
        "{}{written}\n<abc>\n{score}</abc>\n\n",
        plan::chat_prompt(caption, lyrics, true)
    );
    assert_eq!(prompt, values["prompt"].as_str().unwrap());
    assert_eq!(
        text.encode(&prompt).unwrap(),
        reference.ids(&values["prefix"])
    );

    let texts = Texts::new(&Plan::parse(written).unwrap(), caption, lyrics);
    for (index, actual) in [texts.caption, texts.lyrics].iter().enumerate() {
        assert_eq!(*actual, values["texts"][index].as_str().unwrap());
        assert_eq!(
            text.encode(actual).unwrap(),
            reference.ids(&values["text_ids"][index])
        );
    }
}

#[test]
#[ignore = "needs the model files and a recorded reference"]
fn language_model_matches() {
    let reference = Reference::open();
    let model = LanguageModel::open(&reference.language_model(), reference.adapter()).unwrap();
    let head = model.masked_head(1, 0).unwrap();
    let mut sequence = model.sequence();
    let mut rows = Vec::new();
    let mut tokens = reference.ids(&reference.values["prefix"]);
    for next in reference
        .ids(&reference.values["ids"])
        .into_iter()
        .map(Some)
        .chain([None])
    {
        let input = Array::from_slice(&tokens, &[1, tokens.len() as i32]);
        let piece = model.forward(&mut sequence, &input, &[], true).unwrap();
        let last = piece.hidden.index((.., -1.., ..));
        rows.push(model.score(&head, &last).unwrap().every);
        tokens = next.into_iter().collect();
    }
    let logits = ops::concatenate(&rows, 0)
        .unwrap()
        .reshape(&[rows.len() as i32, -1])
        .unwrap();
    assert!(reference.error("logits", &logits) < 0.02);
}

#[test]
#[ignore = "needs the model files and a recorded reference"]
fn text_encoders_match() {
    let reference = Reference::open();
    let ids = |index: usize| reference.ids(&reference.values["text_ids"][index]);
    let condition = Condition::encode(
        &reference.models.join("dit"),
        ids(0),
        ids(1),
        reference.bits(),
    )
    .unwrap();
    assert!(reference.error("caption", &condition.caption) < 0.02);
    assert!(reference.error("lyrics", &condition.lyrics) < 0.02);
}

#[test]
#[ignore = "needs the model files and a recorded reference"]
fn diffusion_matches() {
    let reference = Reference::open();
    for (name, method) in [
        ("latent", Method::Midpoint),
        ("latent_euler", Method::Euler),
        ("latent_ab3", Method::Ab3),
    ] {
        assert!(reference.error(name, &reference.generate(method, 1.0)) < 0.02);
    }
    // Guidance amplifies rounding: one BF16 step of input noise moves the original by 0.069.
    assert!(reference.error("latent_guided", &reference.generate(Method::Midpoint, 3.0)) < 0.1);
}

#[test]
#[ignore = "needs the model files and a recorded reference"]
fn decoder_matches() {
    let reference = Reference::open();
    let decoder = Decoder::open(&reference.models.join("decoder")).unwrap();
    let latent = reference.arrays["decoder_input"].index(..);
    let song = decoder.decode(&latent, 0, || Ok(())).unwrap();
    let song = Array::from_slice(&song, &[song.len() as i32 / 2, 2]);
    assert!(reference.error("pcm", &song) < 0.02);
}

/// One sampling call of the official language-model worker, recorded by `tests/rounds.py`.
#[derive(serde::Deserialize)]
struct Sampled {
    stage: String,
    seed: u64,
    limit: usize,
    prefix: Vec<u32>,
    history: Vec<u32>,
    /// What the recorded song changed, nothing for the published defaults.
    #[serde(default)]
    sampling: Stages,
    ids: Vec<u32>,
}

/// FLASH_ROUNDS is the file `tests/rounds.py` wrote for FLASH_MODELS.
#[test]
#[ignore = "needs the model files and recorded rounds"]
fn drafter_rounds_match() {
    let path = std::env::var("FLASH_ROUNDS").expect("Set FLASH_ROUNDS");
    let models = PathBuf::from(std::env::var("FLASH_MODELS").expect("Set FLASH_MODELS"));
    let values: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let bits = values["bits"].as_i64().unwrap() as i32;
    let calls: Vec<Sampled> = serde_json::from_value(values["calls"].clone()).unwrap();
    let composer = Composer::open(
        &models.join(format!("lm-mlx-{bits}bit")),
        &models.join("drafter"),
        bits,
        None,
    )
    .unwrap();
    let mut equal = true;
    for (index, sampled) in calls.iter().enumerate() {
        let stages = &sampled.sampling;
        let (step, sampling) = match sampled.stage.as_str() {
            "plan" => (Step::Plan, stages.plan()),
            "abc" => (Step::Score, stages.score()),
            _ => (Step::Music, stages.music()),
        };
        let expected = &sampled.ids[sampled.history.len()..];
        let prompt = [sampled.prefix.as_slice(), &sampled.history].concat();
        let call = Call {
            prompt: &prompt,
            earlier: &sampled.history,
            sampling,
            limit: sampled.limit - sampled.history.len(),
            seed: sampled.seed,
            ends: &composer.text().stops(),
        };
        let written = composer.replay(step, &call, expected.len()).unwrap();
        let same = written
            .iter()
            .zip(expected)
            .take_while(|(written, expected)| written == expected)
            .count();
        println!(
            "call {index} ({}): {same} of {} tokens equal",
            sampled.stage,
            expected.len()
        );
        equal &= same == expected.len();
    }
    assert!(equal, "The tokens differ from the official runtime's");
}
