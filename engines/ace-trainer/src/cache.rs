//! Prepared songs. They survive a new start of the training and are named after their content.
use crate::{
    audio,
    base::Base,
    engine::{self, option, Engine, Happening, Message},
    events::{progress, Phase},
    failure::{Code, Failure, Result},
    files,
    prompts::Prompt,
    request::Request,
    stop::Stop,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// A song of the request, ready to be prepared.
pub struct Song<'a> {
    pub key: String,
    audio: &'a Path,
    prompt: Prompt<'a>,
}

/// Read every recording and name its place in the cache.
pub fn identify<'a>(request: &'a Request, stop: &Stop) -> Result<Vec<Song<'a>>> {
    let total = request.items.len() as u32;
    let mut songs = Vec::new();
    for (index, item) in request.items.iter().enumerate() {
        stop.check()?;
        let recording = audio::read(&item.audio).map_err(|code| Failure::of_item(code, index))?;
        let prompt = Prompt::new(item, &request.trigger, &recording);
        songs.push(Song {
            key: prompt.key(&recording)?,
            audio: &item.audio,
            prompt,
        });
        progress(Phase::Prepare, index as u32 + 1, total);
    }
    Ok(songs)
}

pub struct Cache {
    folder: PathBuf,
}

impl Cache {
    pub fn new(work: &Path) -> Self {
        Self {
            folder: work.join("cache"),
        }
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.folder.join(format!("{key}.safetensors"))
    }

    fn ready(&self, songs: &[Song]) -> u32 {
        let ready = songs.iter().filter(|song| self.path(&song.key).is_file());
        ready.count() as u32
    }

    /// Prepare the songs that are missing. `ace-train` writes each one completely or not at all.
    pub fn fill(
        &self,
        engine: &Engine,
        base: &Base,
        songs: &[Song],
        run: &Path,
        stop: &Stop,
    ) -> Result<Option<u64>> {
        std::fs::create_dir_all(&self.folder)?;
        let total = songs.len() as u32;
        let mut ready = self.ready(songs);
        progress(Phase::Cache, ready, total);
        let missing: Vec<_> = (0..songs.len())
            .filter(|index| !self.path(&songs[*index].key).is_file())
            .collect();
        if missing.is_empty() {
            return Ok(None);
        }
        let manifest = run.join("songs.json");
        files::write_json(&manifest, &Manifest::of(songs, &missing))?;
        let mut process = engine.start(&self.arguments(base, &manifest, run))?;
        let mut code = Code::TrainingFailed;
        loop {
            match process.next(stop) {
                Happening::Stop => return Err(crate::Ending::Stopped),
                Happening::Message(Message::SongDone { .. }) => {
                    ready += 1;
                    progress(Phase::Cache, ready, total);
                }
                Happening::Message(Message::SongFail { index } | Message::SongSkip { index }) => {
                    let failure = Failure {
                        code,
                        item: missing.get(index).copied(),
                    };
                    return Err(failure.into());
                }
                Happening::Message(Message::Fatal { reason }) => code = engine::code(&reason),
                Happening::Message(_) => {}
                Happening::End => break,
            }
        }
        if self.ready(songs) < total {
            return Err(Failure::new(code).into());
        }
        Ok(process.peak())
    }

    /// Recordings keep their loudness, and no text is cut off.
    fn arguments(&self, base: &Base, manifest: &Path, run: &Path) -> Vec<std::ffi::OsString> {
        let files = [
            option("--manifest", manifest),
            option("--out", &self.folder),
            option("--models", run),
            option("--dit", &base.decoder),
            option("--vae", &base.audio_encoder),
            option("--text-enc", &base.text_encoder),
        ];
        let settings = [
            ["--max-duration", "600"],
            ["--normalize", "none"],
            ["--dtype", "f32"],
            ["--compat", "hotstep"],
            ["--timbre", "silence"],
            ["--max-caption-tokens", "8192"],
            ["--max-lyric-tokens", "8192"],
            ["--vae-chunk", "384"],
            ["--vae-overlap", "48"],
        ];
        std::iter::once("preprocess".into())
            .chain(files.into_iter().flatten())
            .chain(settings.into_iter().flatten().map(Into::into))
            .chain(["--overwrite".into(), "--jsonl".into()])
            .collect()
    }
}

/// The dataset file of `ace-train`.
#[derive(Serialize)]
struct Manifest<'a> {
    samples: Vec<Sample<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Sample<'a> {
    audio_path: &'a Path,
    out_stem: &'a str,
    #[serde(flatten)]
    prompt: &'a Prompt<'a>,
}

impl<'a> Manifest<'a> {
    fn of(songs: &'a [Song], chosen: &[usize]) -> Self {
        let samples = chosen.iter().map(|index| {
            let song = &songs[*index];
            Sample {
                audio_path: song.audio,
                out_stem: &song.key,
                prompt: &song.prompt,
            }
        });
        Self {
            samples: samples.collect(),
        }
    }
}
