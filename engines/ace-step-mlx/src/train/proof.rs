//! Checks against the Python reference. They need its files and a GPU.
//!
//! `ACE_BASE` is the models folder of the app, `ACE_MODEL` the family of the model if it is not SFT,
//! `ACE_ADAPTER` an adapter trained on it and `ACE_REFERENCE` the folder `reference.py` wrote.

use super::{draw::Draw, lesson::Teacher};
use crate::{
    base::{Base, Model},
    gguf::Gguf,
    model::{
        adapter,
        weights::{Weights, PRECISION},
        Decoder, Song,
    },
    prepare::{timbre, Conditioner, Prepared, Words},
};
use mlx_rs::{transforms::eval, Array, Dtype};
use std::{collections::HashMap, path::PathBuf, rc::Rc, time::Instant};
use training_kit::{recordings, request::Request};

fn place(name: &str) -> PathBuf {
    std::env::var_os(name)
        .unwrap_or_else(|| panic!("{name} is not set"))
        .into()
}

fn base() -> Base {
    let family = std::env::var("ACE_MODEL").ok();
    let model = Model::find(family.as_deref()).unwrap();
    Base::find(&place("ACE_BASE"), model).unwrap()
}

fn precision() -> Dtype {
    match std::env::var("ACE_PRECISION").as_deref() {
        Ok("f32") => Dtype::Float32,
        Ok("bf16") => Dtype::Bfloat16,
        _ => PRECISION,
    }
}

fn square(x: &Array) -> f64 {
    let sum = x
        .as_dtype(Dtype::Float32)
        .unwrap()
        .square()
        .unwrap()
        .sum(None)
        .unwrap();
    f64::from(sum.item_exact::<f32>())
}

/// Relative L2 distance of `value` from `right`.
fn distance(value: &Array, right: &Array) -> f64 {
    (square(&(value - right)) / square(right)).sqrt()
}

/// The tensors of the first `pairs` pairs.
fn tensors(file: &HashMap<String, Array>, prefix: &str, pairs: usize) -> Vec<Array> {
    let sides = |name: String| ["A", "B"].map(|side| format!("{prefix}{name}.lora_{side}.weight"));
    let names = adapter::names().take(pairs).flat_map(sides);
    names
        .map(|name| file.get(&name).unwrap_or_else(|| panic!("{name}")).clone())
        .collect()
}

const PREFIX: &str = "base_model.model.";

/// The files `reference.py` wrote, one per draw.
fn references() -> Vec<PathBuf> {
    let files = std::fs::read_dir(place("ACE_REFERENCE")).unwrap();
    let mut files: Vec<PathBuf> = files.map(|entry| entry.unwrap().path()).collect();
    files.sort();
    files
}

/// Only the larger models read the timbre with a learned token. A mistake there changes what the
/// adapter learns without any error.
#[test]
#[ignore = "needs the model and the reference"]
fn the_timbre_of_silence_matches_the_reference() {
    let weights = Weights::open(&base().decoder, precision()).unwrap();
    let reference = Array::load_safetensors(&references()[0]).unwrap();
    let apart = distance(&timbre(&weights).unwrap(), &reference["timbre"]);
    println!("timbre {:.4} %", 100.0 * apart);
    assert!(apart < 0.01);
}

#[test]
#[ignore = "needs the model, an adapter and the reference"]
fn gradients_match_the_reference() {
    let base = base();
    let decoder = Rc::new(Decoder::open(&base.decoder, precision()).unwrap());
    let weights = place("ACE_ADAPTER").join("adapter_model.safetensors");
    let adapter = Array::load_safetensors(weights).unwrap();
    assert_eq!(adapter.len(), 2 * decoder.pairs());
    let tensors_now = tensors(&adapter, PREFIX, decoder.pairs());
    let mut teacher = Teacher::new(decoder.clone(), 2.0);
    for file in references() {
        let reference = Array::load_safetensors(&file).unwrap();
        let song = Song {
            context: reference["context"].clone(),
            texts: decoder.read_texts(&reference["encoder"]).unwrap(),
        };
        let draw = Draw {
            song,
            latents: reference["xt"].clone(),
            time: reference["t"].clone(),
            flow: reference["flow"].clone(),
            keys: None,
        };
        let start = Instant::now();
        let (loss, gradients) = teacher.gradients(&tensors_now, &draw).unwrap();
        eval(gradients.iter().chain([&loss])).unwrap();
        let seconds = start.elapsed().as_secs_f64();
        let right = tensors(&reference, &format!("grad.{PREFIX}"), decoder.pairs());
        let pairs = gradients.iter().zip(&right);
        let (mut error, mut whole) = (0.0, 0.0);
        let mut each = Vec::new();
        for (index, (gradient, right)) in pairs.enumerate() {
            let (difference, size) = (square(&(gradient - right)), square(right));
            error += difference;
            whole += size;
            each.push(((difference / size).sqrt(), index));
        }
        each.sort_by(|a, b| b.0.total_cmp(&a.0));
        let names: Vec<String> = adapter::names().take(decoder.pairs()).collect();
        println!(
            "{} loss {:.6} right {:.6} gradients {:.4} % median {:.4} % seconds {seconds:.3}",
            file.file_name().unwrap().to_string_lossy(),
            loss.item_exact::<f32>(),
            reference["loss"].item_exact::<f32>(),
            100.0 * (error / whole).sqrt(),
            100.0 * each[each.len() / 2].0,
        );
        for (error, index) in &each[..3] {
            println!(
                "    {:.3} % {} {}",
                100.0 * error,
                names[index / 2],
                ["A", "B"][index % 2]
            );
        }
        let start = Instant::now();
        for _ in 0..5 {
            let (loss, gradients) = teacher.gradients(&tensors_now, &draw).unwrap();
            eval(gradients.iter().chain([&loss])).unwrap();
        }
        println!("    again {:.3} s", start.elapsed().as_secs_f64() / 5.0);
    }
    println!(
        "peak {:.2} GB",
        mlx_rs::memory::peak_memory().unwrap() as f64 / 1e9
    );
}

/// Compares the preparation with the cache of an earlier or the Python trainer in `ACE_CACHE`, whose
/// recordings come from the request in `ACE_REQUEST`.
#[test]
#[ignore = "needs the model and a cache of another trainer"]
fn prepared_recordings_match_the_reference() {
    let request = std::fs::read(place("ACE_REQUEST")).unwrap();
    let request = Request::parse(&request).unwrap();
    let base = base();
    let conditioner = Conditioner::open(&base).unwrap();
    let files = std::fs::read_dir(place("ACE_CACHE")).unwrap();
    let files = files.map(|entry| Prepared::load(&entry.unwrap().path()).unwrap());
    let files: Vec<Prepared> = files.collect();
    for (index, item) in request.items.iter().enumerate() {
        let start = Instant::now();
        let recording = recordings::read(item, index).unwrap();
        let prepared = conditioner
            .prepare(&recording, item, request.trigger())
            .unwrap();
        let seconds = start.elapsed().as_secs_f64();
        let apart = |file: &Prepared| {
            assert_eq!(file.latents.shape(), prepared.latents.shape());
            distance(&prepared.latents, &file.latents)
        };
        let nearest = files
            .iter()
            .min_by(|a, b| apart(a).total_cmp(&apart(b)))
            .unwrap();
        assert_eq!(nearest.texts.shape(), prepared.texts.shape());
        println!(
            "latents {:.4} % texts {:.4} % seconds {seconds:.2}",
            100.0 * apart(nearest),
            100.0 * distance(&prepared.texts, &nearest.texts),
        );
    }
}

/// The tokenizer put together from the model file gives the tokens of the published one in
/// `ACE_TOKENIZER`.
#[test]
#[ignore = "needs the model and the published tokenizer.json"]
fn texts_are_cut_like_by_the_published_tokenizer() {
    let base = base();
    let words = Words::open(&mut Gguf::open(&base.text_encoder).unwrap()).unwrap();
    let published = tokenizers::Tokenizer::from_file(place("ACE_TOKENIZER")).unwrap();
    let texts = [
        "# Caption\nzqblip, a calm melody\n\n# Metas\n- bpm: 92\n<|endoftext|>\n",
        "[Verse]\r\nWir tragen das Licht durch die Straßen der Nacht,\n\n  haben's 1999 geträumt!  ",
        "Tiến lên 夜空の星 \u{1F3B5}\u{1F469}\u{200D}\u{1F3A4} مرحبا Привіт żółć",
        "e\u{301}te\u{301} I'LL we've don't\t\tx  \n \n end",
        "",
    ];
    for text in texts {
        let right = published.encode(text, true).unwrap();
        assert_eq!(words.encode(text).unwrap(), right.get_ids(), "{text}");
    }
}
