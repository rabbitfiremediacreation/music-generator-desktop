use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Names one effect. A bundle can hold several.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginId {
    pub bundle: PathBuf,
    pub class_id: String,
}

/// An effect with a stereo input and output.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Effect {
    #[serde(flatten)]
    pub id: PluginId,
    pub name: String,
    pub vendor: String,
    pub version: String,
}

/// A bundle that cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Broken {
    pub bundle: PathBuf,
    pub problem: Problem,
    /// What macOS or the plug-in said about it, if anything.
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    Crashed,
    Hung,
    Unusable,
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
    Render {
        plugin: &'a PluginId,
        state: Option<&'a State>,
        input: &'a Path,
        output: &'a Path,
    },
    Edit {
        plugin: &'a PluginId,
        state: Option<&'a State>,
        input: &'a Path,
        title: &'a str,
        hidden: bool,
    },
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Event {
    Effect(Effect),
    Failed(Broken),
    Progress(f64),
    State(State),
    /// The window is open, but the excerpt cannot be played.
    Silent(String),
    Alive,
    Finished,
    Error(String),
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
        };
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"render":{"plugin":{"bundle":"/a.vst3","class_id":"AB"},"state":null,"input":"/dev/fd/3","output":"/dev/fd/4"}}"#
        );
    }

    #[test]
    fn events_of_the_host_are_understood() {
        let read = |line| serde_json::from_str::<Event>(line).unwrap();
        assert_eq!(read(r#""finished""#), Event::Finished);
        assert_eq!(read(r#"{"progress":0.5}"#), Event::Progress(0.5));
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
