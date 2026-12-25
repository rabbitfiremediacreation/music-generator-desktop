//! Whether the gradients are right: against finite differences of the engine's own kernels.

use super::{
    adapter::Layout, graph::Teacher, recurrence::Differentiable, song::Stretch, Extra, Trainer,
};
use crate::{
    model::{language::LanguageModel, qwen::gated_delta_kernel, stream::Recur},
    tokens::Text,
};
use mlx_rs::{
    ops, random,
    transforms::{eval, fallible_vjp},
    Array, Dtype,
};
use std::{path::PathBuf, process::Command};
use training_kit::request::Request;

fn noise(shape: &[i32], seed: u64) -> Array {
    let key = random::key(seed).unwrap();
    random::normal::<f32>(shape, None, None, &key).unwrap()
}

fn total(x: &Array) -> f64 {
    let x = x.as_dtype(Dtype::Float32).unwrap();
    f64::from(x.sum(None).unwrap().item_exact::<f32>())
}

fn largest(x: &Array) -> f32 {
    x.abs().unwrap().max(None).unwrap().item_exact::<f32>()
}

/// Query, key, value, decay, beta of `time` made-up tokens and a state before them.
fn rows(time: i32) -> [Array; 6] {
    let heads = [1, time, 16, 128];
    let unit = |seed| {
        let x = noise(&heads, seed);
        let power = x.square().unwrap().sum_axis(-1, true).unwrap();
        x / power.sqrt().unwrap()
    };
    let squashed = |seed| ops::sigmoid(noise(&heads[..3], seed)).unwrap();
    [
        unit(1),
        unit(2),
        noise(&heads, 3),
        squashed(4),
        squashed(5),
        noise(&[1, 16, 128, 128], 6),
    ]
}

/// A training switches the shortened FP32 products of newer chips off, which has to happen
/// before the first product of a process.
#[test]
fn the_recurrence_equals_the_kernel_with_the_products_of_a_training() {
    let test = "the_recurrence_equals_the_kernel_for_whole_and_partial_blocks";
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", &format!("train::proof::{test}")])
        .env("MLX_ENABLE_TF32", "0")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}

#[test]
#[ignore = "runs in a process of its own"]
fn the_recurrence_equals_the_kernel_for_whole_and_partial_blocks() {
    let kernel = gated_delta_kernel().unwrap();
    for time in [1, 63, 64, 150] {
        let [query, key, value, decay, beta, state] = rows(time);
        let rows = [&query, &key, &value, &decay, &beta];
        let (expected, after) = kernel.recur(rows, &state).unwrap();
        let (output, state) = Differentiable::new().recur(rows, &state).unwrap();
        assert!(largest(&(output - expected)) < 1e-5, "{time}");
        assert!(largest(&(state - after)) < 1e-5, "{time}");
    }
}

/// The gradient by each input predicts how a random step changes a random sum of the outputs.
#[test]
fn the_gradient_of_the_recurrence_equals_finite_differences_of_the_kernel() {
    let kernel = gated_delta_kernel().unwrap();
    let inputs = rows(150);
    let weights = noise(&[1, 150, 16, 128], 7);
    let difference = Differentiable::new();
    let (_, gradients) = fallible_vjp(
        |x: &[Array]| {
            let rows = [&x[0], &x[1], &x[2], &x[3], &x[4]];
            Ok(vec![difference.recur(rows, &x[5]).unwrap().0])
        },
        &inputs,
        std::slice::from_ref(&weights),
    )
    .unwrap();
    for (index, gradient) in gradients.iter().enumerate() {
        let direction = noise(inputs[index].shape(), 20 + index as u64);
        let step = 2e-3_f32;
        let moved = |sign: f32| {
            let mut inputs = inputs.clone();
            inputs[index] = &inputs[index] + &direction * Array::from_f32(sign * step);
            let [query, key, value, decay, beta, state] = &inputs;
            let rows = [query, key, value, decay, beta];
            kernel.recur(rows, state).unwrap().0
        };
        let measured = total(&((moved(1.0) - moved(-1.0)) * &weights)) / f64::from(2.0 * step);
        let expected = total(&(gradient * &direction));
        let error = (measured - expected).abs() / expected.abs();
        println!("input {index}: measured {measured:.4}, gradient {expected:.4}");
        assert!(error < 0.01, "input {index}: {error}");
    }
}

/// Steps along the gradient of a part of the matrices, after a past that stays as it is. The
/// loss must follow as predicted. `FLASH_LANGUAGE_MODEL` should be a copy with FP32 in place of
/// BF16: the rounding of BF16 moves the loss as much as the steps do.
#[test]
#[ignore = "needs the model files"]
fn the_gradient_of_the_loss_equals_finite_differences_of_the_engine() {
    let folder = PathBuf::from(std::env::var("FLASH_LANGUAGE_MODEL").expect("the model folder"));
    let mut model = LanguageModel::open(&folder, None).unwrap();
    let text = Text::open(&folder).unwrap();
    let (layout, mut tensors) = Layout::start(model.exchangeable(), 8, 8, 1).unwrap();
    for (index, up) in tensors.iter_mut().enumerate().skip(1).step_by(2) {
        *up = noise(up.shape(), index as u64) * Array::from_f32(2e-3);
    }
    let first = text.music().start;
    let ids: Vec<u32> = (0..400_u32)
        .map(|index| first + index * 7919 % 32_768)
        .collect();
    let mut teacher = Teacher::new(model, &text, layout).unwrap();
    let groups = parts(teacher.layout());
    let mut worst = 0.0_f64;
    for past in [0, 200] {
        let lesson = Stretch {
            past: &ids[..past],
            read: &ids[past..399],
            wanted: &ids[past + 1..],
        };
        let (loss, gradients) = teacher.gradients(&lesson, &tensors).unwrap();
        eval(gradients.iter().chain([&loss])).unwrap();
        let loss = loss.item_exact::<f32>();
        let engine = teacher.loss(&lesson, &tensors, &tensors).unwrap();
        println!("past {past}: loss {loss} by the graph, {engine} by the engine");
        assert!((loss - engine).abs() < 0.02);
        for (name, places) in &groups {
            let slope = places
                .iter()
                .map(|place| total(&gradients[*place].square().unwrap()))
                .sum::<f64>()
                .sqrt();
            for change in [0.0025, 0.01] {
                let step = change / slope;
                let mut moved = |sign: f64| {
                    let mut moved = tensors.clone();
                    let factor = Array::from_f32((sign * step / slope) as f32);
                    for place in places {
                        moved[*place] = &moved[*place] + &gradients[*place] * &factor;
                    }
                    f64::from(teacher.loss(&lesson, &tensors, &moved).unwrap())
                };
                let measured = (moved(1.0) - moved(-1.0)) / (2.0 * step);
                println!("{name}: measured {measured:.4}, gradient {slope:.4}, change {change}");
                worst = worst.max((measured - slope).abs() / slope);
            }
        }
    }
    assert!(worst < 0.1, "{worst}");
}

/// Places of the tensors in parts of the model that take different ways through the graph.
fn parts(layout: &Layout) -> Vec<(&'static str, Vec<usize>)> {
    let layers = |wanted: fn(usize) -> bool| -> Vec<usize> {
        let layers = (0..24).filter(|layer| wanted(*layer));
        layers.flat_map(|layer| layout.layer(layer).1).collect()
    };
    let every = layers(|_| true);
    let (down, up) = every.iter().partition(|place| *place % 2 == 0);
    vec![
        ("all", every),
        ("down", down),
        ("up", up),
        ("before the loop", layers(|layer| layer < 8)),
        ("looped", layers(|layer| (8..16).contains(&layer))),
        ("after the loop", layers(|layer| layer >= 16)),
        ("attention", layers(|layer| layer % 4 == 3)),
        ("gated delta", layers(|layer| layer % 4 != 3)),
    ]
}

/// Prints how well songs are predicted without an adapter and with each in `FLASH_ADAPTERS`,
/// which are weight files of trainings with the options of the request in `FLASH_REQUEST`. Its
/// recordings are the songs.
#[test]
#[ignore = "needs the model files, recordings and adapters"]
fn how_well_adapters_predict_songs() {
    let path = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
    let request = std::fs::read(path("FLASH_REQUEST")).unwrap();
    let Extra { tokenizer } = serde_json::from_slice(&request).unwrap();
    let request = Request::parse(&request).unwrap();
    let text = Text::open(&request.base).unwrap();
    let songs = super::songs(&request, &tokenizer, &text, "proof").unwrap();
    let mut trainer = Trainer::new(&request.base, &text, request.options).unwrap();
    let adapters = path("FLASH_ADAPTERS");
    let loaded = adapters.split(':').filter(|file| !file.is_empty());
    let loaded = loaded.map(|file| {
        let tensors = trainer.teacher.layout().load(file.as_ref()).unwrap();
        (file, tensors)
    });
    let mut every = vec![("none", trainer.tensors.clone())];
    every.extend(loaded);
    for (name, tensors) in every {
        let losses = songs.iter().map(|song| {
            let whole = song.stretch(0, song.len());
            trainer.teacher.loss(&whole, &tensors, &tensors).unwrap()
        });
        let losses: Vec<f32> = losses.collect();
        let mean = losses.iter().sum::<f32>() / losses.len() as f32;
        println!("{name}: {mean:.4} {losses:.4?}");
    }
}
