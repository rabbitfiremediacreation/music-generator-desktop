use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Names one effect. A bundle can hold several.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginId {
    pub bundle: PathBuf,
    pub class_id: String,
}

/// An effect with a stereo input and output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effect {
    #[serde(flatten)]
    pub id: PluginId,
    pub name: String,
    pub vendor: String,
    pub version: String,
}

/// A bundle that cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Broken {
    pub bundle: PathBuf,
    pub problem: Problem,
    /// What the system or the plug-in said about it, if anything.
    pub detail: String,
}

/// What went wrong, as named in `src/hosting/problem.h`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    Crashed,
    Hung,
    /// The bundle or the effect in it is gone.
    Missing,
    NotLoaded,
    /// Not an effect with a stereo input and output.
    NotStereo,
    NoWindow,
    /// The settings could not be saved or restored.
    Settings,
    SampleRate,
    Processing,
    /// Nothing the effect could be blamed for.
    Internal,
}

/// Where the audio belongs in the song, for effects that follow its beat.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Timing {
    /// Quarter notes per minute.
    pub tempo: f64,
    /// The frame of the song at which the audio starts.
    pub start: u64,
}

/// The settings of an effect: a .vstpreset file as Base64.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct State(pub String);

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Request<'a> {
    Scan {
        folders: &'a [PathBuf],
        seconds_per_bundle: f64,
    },
    Check {
        bundle: &'a Path,
        hidden: bool,
    },
    Render {
        plugin: &'a PluginId,
        state: Option<&'a State>,
        input: &'a Path,
        output: &'a Path,
        #[serde(flatten)]
        timing: Timing,
    },
    Edit {
        plugin: &'a PluginId,
        state: Option<&'a State>,
        input: &'a Path,
        title: &'a str,
        hidden: bool,
        #[serde(flatten)]
        timing: Timing,
    },
    Live {
        plugin: &'a PluginId,
        state: Option<&'a State>,
        title: &'a str,
        hidden: bool,
        rate: u32,
        #[serde(flatten)]
        timing: Timing,
    },
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Event {
    Effect(Effect),
    Failed(Broken),
    Progress(f64),
    State(State),
    /// The plug-in is not ready yet and may be waiting for the user.
    Loading,
    Open,
    Closed,
    NoWindow,
    Ready(u32),
    Samples(String),
    Snapshot(State),
    /// The excerpt cannot be played.
    Silent,
    Alive,
    Finished,
    Error {
        problem: Problem,
        detail: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_have_the_form_the_host_reads() {
        let plugin = PluginId {
            bundle: "/a.vst3".into(),
            class_id: "AB".into(),
        };
        let request = Request::Render {
            plugin: &plugin,
            state: None,
            input: Path::new("/dev/fd/3"),
            output: Path::new("/dev/fd/4"),
            timing: Timing {
                tempo: 90.5,
                start: 48_000,
            },
        };
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"render":{"plugin":{"bundle":"/a.vst3","class_id":"AB"},"state":null,"input":"/dev/fd/3","output":"/dev/fd/4","tempo":90.5,"start":48000}}"#
        );
    }

    #[test]
    fn events_of_the_host_are_understood() {
        let read = |line| serde_json::from_str::<Event>(line).unwrap();
        assert_eq!(read(r#""finished""#), Event::Finished);
        assert_eq!(read(r#"{"progress":0.5}"#), Event::Progress(0.5));
        assert_eq!(
            read(r#"{"error":{"problem":"no_window","detail":"None"}}"#),
            Event::Error {
                problem: Problem::NoWindow,
                detail: "None".into()
            }
        );
        assert_eq!(
            read(r#"{"failed":{"bundle":"/a.vst3","problem":"hung","detail":""}}"#),
            Event::Failed(Broken {
                bundle: "/a.vst3".into(),
                problem: Problem::Hung,
                detail: String::new()
            })
        );
    }
}
