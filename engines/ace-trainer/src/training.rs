//! The training itself, as a chain of runs of `ace-train` from one checkpoint to the next.
//!
//! `ace-train` only writes what it needs to go on exactly when it pauses, and it only names the
//! exact weights of a step then. Its own result is the epoch with the lowest loss, which is not
//! what the app asks for. Each run therefore ends with a pause, and the next one continues it
//! with the same bits as if there had been none. A stop is the same pause, only earlier.
use crate::{
    base::Base,
    cache::{Cache, Song},
    checkpoints::Checkpoints,
    engine::{self, option, Engine, Happening, Message},
    events::{progress, report, Event, Phase},
    failure::{Code, Ending, Failure, Result},
    files,
    plan::{self, Plan},
    request::Options,
    stop::Stop,
};
use serde_json::json;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// The longest section of a song that a step trains, in frames of 1/25 second. Longer songs are
/// heard in changing sections, see `docs/lora-training/ace-step.md`.
const LONGEST_SECTION: u32 = 800;

pub struct Training<'a> {
    pub engine: &'a Engine,
    pub base: &'a Base,
    pub options: &'a Options,
    pub checkpoints: &'a Checkpoints,
    pub stop: &'a Stop,
    /// A folder for files that are only needed while the training runs.
    pub run: &'a Path,
    songs: PathBuf,
    plan: Plan,
}

impl<'a> Training<'a> {
    pub fn new(
        engine: &'a Engine,
        base: &'a Base,
        options: &'a Options,
        checkpoints: &'a Checkpoints,
        stop: &'a Stop,
        run: &'a Path,
        (cache, songs): (&Cache, &[Song]),
    ) -> Result<Self> {
        let plan = Plan::new(songs.len() as u32, options);
        let playlist = run.join("songs");
        files::empty_folder(&playlist)?;
        let names = (0..plan.repeats).flat_map(|_| songs).enumerate();
        for (position, song) in names {
            let name = format!("{position:07}.safetensors");
            files::share(&cache.path(&song.key), &playlist.join(name))?;
        }
        Ok(Self {
            engine,
            base,
            options,
            checkpoints,
            stop,
            run,
            songs: playlist,
            plan,
        })
    }

    /// Train up to the last step. Returns the highest memory footprint of `ace-train`.
    pub fn finish(&self) -> Result<Option<u64>> {
        let steps = self.options.steps;
        let mut reached = self.checkpoints.reached(steps);
        let mut peak = None;
        progress(Phase::Train, reached, steps);
        while reached < steps {
            self.stop.check()?;
            let (step, memory) = self.advance(reached)?;
            (reached, peak) = (step, peak.max(memory));
        }
        Ok(peak)
    }

    /// Train to the next checkpoint, or less far if a stop arrives.
    fn advance(&self, reached: u32) -> Result<(u32, Option<u64>)> {
        let output = self.run.join("output");
        files::empty_folder(&output)?;
        let pacing = output.join("pacing.json");
        let arguments = self.arguments(reached, &output, &pacing);
        let mut process = self.engine.start(&arguments)?;
        let (mut code, mut paused, mut stepped) = (Code::TrainingFailed, None, false);
        loop {
            match process.next(self.stop) {
                Happening::Stop if !stepped => return Err(Ending::Stopped),
                Happening::Stop => pause_now(&pacing)?,
                Happening::Message(Message::Step { step, loss }) => {
                    stepped = true;
                    report(&Event::Progress {
                        phase: Phase::Train,
                        completed: step,
                        total: self.options.steps,
                        loss: Some(loss),
                    });
                }
                Happening::Message(Message::Pause { step, path, state }) => {
                    paused = Some((step, path, state));
                }
                Happening::Message(Message::Fatal { reason }) => code = engine::code(&reason),
                Happening::Message(_) => {}
                Happening::End => break,
            }
        }
        let peak = process.peak();
        process.finish()?;
        let (step, export, state) = paused.ok_or(Failure::new(code))?;
        self.checkpoints.keep(step, &export, &state)?;
        Ok((step, peak))
    }

    /// Every option is written out, because the defaults train something else.
    fn arguments(&self, reached: u32, output: &Path, pacing: &Path) -> Vec<OsString> {
        let options = self.options;
        let number = |value: u32| value.to_string();
        let mut arguments: Vec<OsString> = vec!["train-dit".into()];
        let paths = [
            option("--tensors", &self.songs),
            option("--out", output),
            option("--models", self.run),
            option("--dit", &self.base.decoder),
            option("--params-file", pacing),
        ];
        let chosen = [
            option("--rank", number(options.rank)),
            option("--alpha", number(options.alpha)),
            option("--lr", options.learning_rate.to_string()),
            option("--grad-accum", number(options.batch_size)),
            // `ace-train` reads a signed number. The same bits give the same training.
            option("--seed", (options.seed as i32).to_string()),
            option("--epochs", number(self.plan.epochs)),
            option("--crop", number(LONGEST_SECTION)),
            option(
                "--pause-at",
                number(plan::next_checkpoint(reached, options)),
            ),
        ];
        arguments.extend(paths.into_iter().chain(chosen).flatten());
        arguments.extend(FIXED.iter().flatten().map(Into::into));
        arguments.extend(SWITCHES.map(Into::into));
        if reached > 0 {
            arguments.extend(option("--resume-state", self.checkpoints.state(reached)));
        }
        arguments
    }
}

/// Ask a running `ace-train` to pause after the current step.
fn pause_now(pacing: &Path) -> Result<()> {
    let request = json!({"rev": 1, "pause_at": 1, "checkpoint_every": 0});
    Ok(files::write_json(pacing, &request)?)
}

const FIXED: [[&str; 2]; 30] = [
    ["--adapter-type", "lora"],
    ["--layers", "24"],
    ["--batch", "1"],
    ["--ckpt", "1"],
    ["--mirror", "f32"],
    ["--bwd", "outprod"],
    ["--attn", "exact"],
    ["--optimizer", "adamw"],
    ["--weight-decay", "0.01"],
    ["--warmup-ratio", "0.05"],
    ["--grad-clip", "1"],
    ["--loss-weighting", "none"],
    ["--timestep-mu", "-0.4"],
    ["--timestep-sigma", "1"],
    ["--t-min", "0"],
    ["--t-max", "1"],
    ["--cfg-ratio", "0.15"],
    ["--genre-ratio", "0"],
    ["--target-loss", "0"],
    ["--order", "shuffle"],
    ["--crop-min", "375"],
    ["--crop-max", "800"],
    ["--crop-mode", "structured"],
    ["--crop-anchor", "song"],
    ["--crop-start-frac", "0.2"],
    ["--crop-end-frac", "0.2"],
    ["--vram-reserve-mb", "2048"],
    ["--vram-safety", "0.05"],
    ["--checkpoint-every", "0"],
    ["--params-rev", "0"],
];
const SWITCHES: [&str; 4] = [
    "--no-target-mlp",
    "--no-channel-balance",
    "--no-milestones",
    "--jsonl",
];
