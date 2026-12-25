//! Experimental native runtime for ACE Music v1 Flash: one request in, one WAV file out.
//!
//! The app loads it as an engine plug-in; `main.rs` offers the same command line for development.

mod audio;
mod condition;
mod events;
mod guard;
mod listen;
mod model;
mod plan;
mod plugin;
#[cfg(test)]
mod reference;
mod render;
mod rounds;
mod sampling;
mod score;
mod serve;
mod solver;
mod stages;
mod timeline;
mod tokens;
mod train;
mod transpose;
mod yaml;

use anyhow::{bail, ensure, Context, Result};
use condition::Texts;
use events::{Progress, Step};
use model::{
    dit::{Condition, Sampler},
    lora::{Pairs, Source},
    precision::DitPrecision,
};
use plan::Plan;
use render::{Renderer, Sink, Take};
use serde::{Deserialize, Serialize};
use solver::Method;
use stages::{Composer, Event, Listener, Outcome, Song, State};
use std::{iter::Peekable, ops::RangeInclusive, path::PathBuf, time::Instant};
use timeline::Timeline;

/// Printed by `--self-test`, so that the app and the packaging recognise a working plug-in.
const PROTOCOL: &str = "flash-mlx/1";

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Request {
    #[serde(flatten)]
    pub song: Song,
    #[serde(default)]
    pub sampler: Method,
    #[serde(default)]
    steps: Option<u32>,
    #[serde(default = "default_guidance")]
    pub cfg_scale: f32,
    /// Render window by window, as the official runtime does while it plays; `false` renders
    /// the whole song in one pass, which is its other mode.
    #[serde(default = "yes")]
    pub streaming: bool,
    /// Frames of the window before that each window renders again and fades in.
    #[serde(default = "default_redo")]
    pub redo: usize,
}

impl Request {
    /// The request with a checked and completed song.
    fn prepared(self) -> Result<Self> {
        ensure!(
            STEPS.contains(&self.sampler().steps),
            "DiT steps must be an integer from 1 to 100"
        );
        ensure!(
            GUIDANCE.contains(&self.cfg_scale),
            "DiT guidance scale must be between 1 and 20"
        );
        ensure!(REDO.contains(&self.redo), "redo must be 12, 16 or 32");
        Ok(Self {
            song: self.song.prepared()?,
            ..self
        })
    }

    fn sampler(&self) -> Sampler {
        Sampler {
            method: self.sampler,
            seed: self.song.seed,
            steps: self.steps.unwrap_or(self.sampler.default_steps()),
            guidance: self.cfg_scale,
        }
    }
}

/// What the official service accepts.
const STEPS: RangeInclusive<u32> = 1..=100;
const GUIDANCE: RangeInclusive<f32> = 1.0..=20.0;
const REDO: [usize; 3] = [12, 16, 32];

fn yes() -> bool {
    true
}

fn default_redo() -> usize {
    16
}

fn default_guidance() -> f32 {
    1.0
}

/// What the model planned. Kept apart from the progress output, which ends up in a log.
#[derive(Serialize)]
struct Report<'a> {
    plan: &'a Plan,
    score: Option<&'a str>,
    /// Seconds each part took, in the order they ran.
    seconds: &'a [(&'static str, f64)],
    /// Most memory MLX held at once, in bytes.
    peak_memory: usize,
}

/// Measures the parts of a run one after the other.
struct Stopwatch {
    last: Instant,
    parts: Vec<(&'static str, f64)>,
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self {
            last: Instant::now(),
            parts: Vec::new(),
        }
    }
}

impl Stopwatch {
    /// Add the time since the last call to `part`.
    fn lap(&mut self, part: &'static str) {
        let seconds = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        match self.parts.last_mut() {
            Some((last, total)) if *last == part => *total += seconds,
            _ => self.parts.push((part, seconds)),
        }
    }
}

struct Arguments {
    /// Folder of the official model files.
    models: PathBuf,
    /// Precision of the language model and the text encoders: 4 or 8.
    bits: i32,
    dit_precision: DitPrecision,
    /// LoRA file for the language model, used at full strength.
    lora: Option<PathBuf>,
    request: PathBuf,
    out: PathBuf,
    report: PathBuf,
}

impl Arguments {
    fn parse(mut values: impl Iterator<Item = String>) -> Result<Self> {
        let (mut models, mut bits, mut lora, mut request, mut out, mut report) =
            (None, None, None, None, None, None);
        let mut dit_precision = DitPrecision::default();
        while let Some(name) = values.next() {
            let value = values
                .next()
                .with_context(|| format!("{name} needs a value"))?;
            match name.as_str() {
                "--models" => models = Some(value),
                "--bits" => bits = Some(value.parse().context("--bits needs a number")?),
                "--dit-precision" => dit_precision = value.parse()?,
                "--lora" => lora = Some(PathBuf::from(value)),
                "--request" => request = Some(value),
                "--out" => out = Some(value),
                "--report" => report = Some(value),
                _ => bail!("Unknown option {name}"),
            }
        }
        Ok(Self {
            models: models.context("--models is missing")?.into(),
            bits: bits.context("--bits is missing")?,
            dit_precision,
            lora,
            request: request.context("--request is missing")?.into(),
            out: out.context("--out is missing")?.into(),
            report: report.context("--report is missing")?.into(),
        })
    }

    fn language_model(&self) -> PathBuf {
        self.models.join(format!("lm-mlx-{}bit", self.bits))
    }

    fn adapter(&self) -> Result<Option<Pairs>> {
        let source = self.lora.clone().map(|file| Source::open(file, 1.0));
        source.map(|source| source?.load()).transpose()
    }
}

/// Prints progress and keeps what the report needs.
#[derive(Default)]
struct Console {
    plan: Option<Plan>,
    step: Option<Step>,
    written: usize,
    audio: Vec<f32>,
    watch: Stopwatch,
}

impl Listener for Console {
    fn cancelled(&self) -> bool {
        false
    }

    fn event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Step(step) => {
                let step = match step {
                    stages::Step::Plan => Step::Plan,
                    stages::Step::Score => Step::Score,
                    stages::Step::Music => Step::Music,
                };
                if let Some(before) = self.step.replace(step) {
                    self.watch.lap(before.name());
                }
                Progress::new(step, 0, 1).print();
            }
            Event::Planned(plan) => self.plan = Some(plan.clone()),
            Event::Music { codes, limit } if !codes.is_empty() => {
                self.written += codes.len();
                Progress::new(Step::Music, self.written, limit).print();
            }
            Event::Warning(warning) => eprintln!("flash-mlx: {warning}"),
            _ => {}
        }
        Ok(())
    }
}

/// The language model is released before the models that render are loaded.
fn run(arguments: &Arguments) -> Result<()> {
    let request: Request = serde_json::from_slice(&std::fs::read(&arguments.request)?)?;
    let request = request.prepared()?;
    let song = &request.song;
    let composer = Composer::open(
        &arguments.language_model(),
        &arguments.models.join("drafter"),
        arguments.bits,
        arguments.adapter()?,
    )?;
    let (mut state, mut console) = (State::default(), Console::default());
    console.watch.lap("load_language_model");
    let outcome = composer.write(song, &mut state, &mut console)?;
    console.watch.lap(Step::Music.name());
    ensure!(outcome == Outcome::Complete, "The song was not completed");
    let plan = console
        .plan
        .take()
        .context("The language model wrote no plan")?;
    let texts = Texts::new(&plan, &song.caption, &song.lyrics);
    let (caption, lyrics) = (
        composer.text().encode(&texts.caption)?,
        composer.text().encode(&texts.lyrics)?,
    );
    drop(composer);
    mlx_rs::memory::clear_cache()?;

    let condition = Condition::encode(
        &arguments.models.join("dit"),
        caption,
        lyrics,
        arguments.bits,
    )?;
    let take = Take {
        music: &state.music,
        condition: &condition,
        sampler: &request.sampler(),
        redo: request.redo,
    };
    console.watch.lap("text_encoders");
    let renderer = Renderer::open(&arguments.models, arguments.dit_precision)?;
    console.watch.lap("load_renderer");
    match request.streaming {
        true => renderer.windows(&take, &mut Timeline::default(), true, &mut console)?,
        false => renderer.whole(&take, &mut Timeline::default(), &mut console)?,
    }
    audio::write_wav(&console.audio, &arguments.out)?;
    console.watch.lap("export");
    let report = Report {
        plan: &plan,
        score: state.score.as_deref(),
        seconds: &console.watch.parts,
        peak_memory: mlx_rs::memory::peak_memory()?,
    };
    Ok(std::fs::write(
        &arguments.report,
        serde_json::to_vec(&report)?,
    )?)
}

impl Sink for Console {
    fn cancelled(&self) -> bool {
        false
    }

    fn rendered(&mut self, done: usize, total: usize) {
        self.watch.lap(Step::Render.name());
        Progress::new(Step::Render, done, total).print();
    }

    fn audio(&mut self, samples: &[f32], _: &Timeline) -> Result<()> {
        self.watch.lap(Step::Decode.name());
        self.audio.extend_from_slice(samples);
        Ok(())
    }
}

/// The freed buffers MLX may keep for reuse, as in the official workers. Without a limit
/// the cache grows with every song.
const CACHE_LIMIT: usize = 2 << 30;

/// Run one command line without the program name and return the exit code.
pub fn cli(values: impl Iterator<Item = String>) -> i32 {
    let mut values = values.peekable();
    if values.peek().is_some_and(|value| value == "--self-test") {
        println!("{PROTOCOL}");
        return 0;
    }
    if values.next_if(|value| value == "train").is_some() {
        return train::main(values);
    }
    match command(values) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("flash-mlx: {error:#}");
            1
        }
    }
}

/// Serve songs, or write the one song of the command line.
fn command(mut values: Peekable<impl Iterator<Item = String>>) -> Result<()> {
    mlx_rs::memory::set_cache_limit(CACHE_LIMIT)?;
    match values.next_if(|value| value == "serve") {
        Some(_) => serve::run(&serve::Arguments::parse(values)?),
        None => run(&Arguments::parse(values)?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn parse(line: &str) -> Result<Arguments> {
        Arguments::parse(line.split(' ').map(str::to_owned))
    }

    #[test]
    fn a_request_renders_as_before_unless_it_says_otherwise() {
        let request = |fields: &str| -> Request {
            serde_json::from_str(&format!(r#"{{"caption": "Pop", "seed": 1{fields}}}"#)).unwrap()
        };
        let plain = request("").prepared().unwrap();
        assert_eq!(
            (
                plain.sampler,
                plain.sampler().steps,
                plain.redo,
                plain.streaming
            ),
            (Method::Midpoint, 16, 16, true)
        );
        for (name, steps) in [("euler", 16), ("euler16", 16), ("euler50", 50), ("ab3", 15)] {
            let chosen = request(&format!(r#", "sampler": "{name}""#));
            assert_eq!(chosen.prepared().unwrap().sampler().steps, steps);
        }
        for invalid in [
            r#", "steps": 0"#,
            r#", "steps": 101"#,
            r#", "cfg_scale": 0.5"#,
            r#", "redo": 24"#,
            r#", "sampling": {"music": {"top_k": 1001}}"#,
            r#", "score": "K:C\nCDEF|", "score_octaves": 3"#,
            r#", "plan_caption_prompt": true"#,
        ] {
            assert!(request(invalid).prepared().is_err(), "{invalid}");
        }
    }

    #[test]
    fn every_option_but_the_dit_precision_is_required_and_known() {
        let line = "--models m --bits 8 --request r --out o --report p";
        assert_eq!(
            parse(line).unwrap().language_model(),
            Path::new("m/lm-mlx-8bit")
        );
        let chosen = |line: &str| parse(line).map(|arguments| arguments.dit_precision);
        assert_eq!(chosen(line).unwrap(), DitPrecision::Bf16);
        assert_eq!(
            chosen(&format!("{line} --dit-precision 4-bit")).unwrap(),
            DitPrecision::Bits4
        );
        assert!(chosen(&format!("{line} --dit-precision FP32")).is_err());
        for invalid in [
            "--models m",
            "--models",
            &line.replace("8", "x"),
            &line.replace("out", "output"),
            &format!("{line} --lora"),
        ] {
            assert!(parse(invalid).is_err(), "{invalid}");
        }
    }
}
