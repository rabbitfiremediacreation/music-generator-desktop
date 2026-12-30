//! Agents reach the mastering dialog completely and find its controls under the names they have there.
use super::definitions;
use serde_json::Value;
use std::collections::BTreeSet;

/// How agents get what a command of the interface does.
enum Agents {
    Tool(&'static str),
    /// They do not, for this reason.
    Never(&'static str),
}
use Agents::{Never, Tool};

/// An effect is foreign code, which only the user may start.
const EFFECTS: Agents = Never("only the user may load foreign plug-ins");
const MONITOR: Agents = Never("the live monitor belongs to the local player");

const COMMANDS: &[(&str, Agents)] = &[
    ("master_song", Tool("master_song")),
    ("cancel_master", Tool("cancel_job")),
    ("remove_master", Tool("remove_master")),
    ("select_master", Tool("select_song_version")),
    ("propose_master", Tool("propose_master")),
    // Without separated tracks a proposal has no treatment.
    ("has_master_tracks", Tool("propose_master")),
    // The result of a proposal names the detected style.
    ("master_style", Tool("propose_master")),
    // So does the duration for a song that breaks off.
    ("propose_fade_out", Tool("propose_master")),
    ("master_curves", Tool("list_master_curves")),
    ("create_master_curve", Tool("create_master_curve")),
    ("cancel_master_curve", Tool("cancel_job")),
    ("rename_master_curve", Tool("rename_master_curve")),
    ("delete_master_curve", Tool("delete_master_curve")),
    ("preview_master", Never("a passage is for listening")),
    ("open_master_monitor", MONITOR),
    ("master_monitor_track", MONITOR),
    ("master_monitor_plan", MONITOR),
    ("close_master_monitor", MONITOR),
    (
        "cancel_master_preview",
        Never("there is no preview to cancel"),
    ),
    ("master_effects", EFFECTS),
    ("search_master_effects", EFFECTS),
    ("check_master_effect", EFFECTS),
    ("open_master_effect", EFFECTS),
    ("stop_master_effect", EFFECTS),
    ("chosen_master_effect", EFFECTS),
    ("start_master_insert", EFFECTS),
    ("process_master_insert", EFFECTS),
    ("master_insert_window", EFFECTS),
    ("master_insert_settings", EFFECTS),
    ("stop_master_insert", EFFECTS),
    (
        "pick_master_curve_files",
        Never("only the dialog of the system grants access to files outside the library"),
    ),
    (
        "release_master_curve_files",
        Never("there are no chosen files to forget"),
    ),
];

/// The commands under `mastering` that `lib.rs` registers for the interface, whatever module they
/// are in.
fn registered() -> BTreeSet<&'static str> {
    include_str!("../../../lib.rs")
        .lines()
        .map(|line| line.trim().trim_end_matches(','))
        .filter(|path| path.starts_with("mastering::"))
        .filter_map(|path| path.rsplit("::").next())
        .collect()
}

#[test]
fn every_mastering_command_has_a_tool_or_a_reason() {
    let listed: BTreeSet<_> = COMMANDS.iter().map(|(command, _)| *command).collect();
    assert_eq!(
        registered(),
        listed,
        "add a tool for a new command, or the reason why agents do without it"
    );
    let tools = definitions();
    for (command, agents) in COMMANDS {
        match agents {
            Tool(name) => assert!(tools.contains_key(*name), "{command}: {name}"),
            Never(reason) => assert!(!reason.is_empty(), "{command}"),
        }
    }
}

const DIALOG: &str = include_str!("../../../../../frontend/mastering/i18n.ts");
const LOW_END: &str = include_str!("../../../../../frontend/mastering/low-end-i18n.ts");
const DYNAMIC_EQ: &str = include_str!("../../../../../frontend/mastering/dynamic-eq/i18n.ts");
const EXCITER: &str = include_str!("../../../../../frontend/mastering/exciter-i18n.ts");
const TRANSIENTS: &str = include_str!("../../../../../frontend/mastering/transients-i18n.ts");
const FADE_OUT: &str = include_str!("../../../../../frontend/mastering/fade-out-i18n.ts");
const TIKTOK: &str = include_str!("../../../../../frontend/mastering/tiktok-i18n.ts");
const STYLE: &str = include_str!("../../../../../frontend/mastering/style-i18n.ts");
const CURVES: &str = include_str!("../../../../../frontend/mastering/curve-i18n.ts");
const TRACKS: &str = include_str!("../../../../../frontend/mastering/track-i18n.ts");

#[test]
fn arguments_carry_the_names_of_the_interface() {
    let tools = definitions();
    let schema = |name: &str| &tools["master_song"]["inputSchema"]["properties"][name];
    let drums = &schema("treatment")["properties"]["drums"]["properties"];
    let compressor = |name: &str| &drums["compressor"]["properties"][name];
    let band = |name: &str| &drums["equalizer"]["properties"][name];
    let hits = |name: &str| &drums["transients"]["properties"][name];
    let dynamic =
        |name: &str| &schema("dynamic_eq")["properties"]["song"]["items"]["properties"][name];
    for (argument, texts, names) in [
        (
            schema("low_end"),
            LOW_END,
            ["Low-end control", "Tiefbass-Kontrolle"],
        ),
        (
            schema("dynamic_eq"),
            DYNAMIC_EQ,
            ["Dynamic EQ", "Dynamischer EQ"],
        ),
        (dynamic("frequency"), TRACKS, ["Frequency", "Frequenz"]),
        (dynamic("q"), DYNAMIC_EQ, ["Q (width)", "Güte (Breite)"]),
        (
            dynamic("threshold"),
            DYNAMIC_EQ,
            ["Threshold from loudness", "Schwelle zur Lautheit"],
        ),
        (
            dynamic("reduction"),
            DYNAMIC_EQ,
            ["Most reduction", "Höchste Absenkung"],
        ),
        (schema("exciter"), EXCITER, ["Exciter", "Exciter"]),
        (schema("fade_out"), FADE_OUT, ["Fade-out", "Fade-out"]),
        (
            schema("transients"),
            TRANSIENTS,
            ["Transients", "Transienten"],
        ),
        (schema("transients"), TRACKS, ["Hit attack", "Anschlag"]),
        (schema("transients"), TRACKS, ["Hit sustain", "Ausklang"]),
        (schema("style"), STYLE, ["Style", "Stilrichtung"]),
        (
            schema("style_amount"),
            STYLE,
            ["Style strength", "Stilstärke"],
        ),
        (schema("curve"), CURVES, ["Own curves", "Eigene Kurven"]),
        (schema("preset"), DIALOG, ["Punchy", "Druckvoll"]),
        (
            schema("spectral"),
            DIALOG,
            ["Spectral filter", "Spektralfilter"],
        ),
        (schema("maximizer"), DIALOG, ["Multiband", "Mehrband"]),
        (schema("loudness"), DIALOG, ["Loudness", "Lautheit"]),
        (
            schema("tiktok"),
            TIKTOK,
            ["TikTok optimization", "TikTok-Optimierung"],
        ),
        (schema("tiktok"), TIKTOK, ["Full stereo", "Volles Stereo"]),
        (schema("tiktok"), TIKTOK, ["Highs in mono", "Höhen in Mono"]),
        (schema("tiktok"), TIKTOK, ["Fully mono", "Ganz mono"]),
        (
            schema("tracks"),
            DIALOG,
            ["Separated tracks", "Getrennte Spuren"],
        ),
        (schema("mix"), DIALOG, ["Adjust mix", "Mix anpassen"]),
        (
            schema("treatment"),
            TRACKS,
            ["Treat tracks", "Spuren bearbeiten"],
        ),
        (compressor("ratio"), TRACKS, ["Compression", "Kompression"]),
        (
            compressor("threshold"),
            TRACKS,
            [
                "Threshold above track loudness",
                "Schwelle über Spurlautheit",
            ],
        ),
        (compressor("attack_ms"), TRACKS, ["Attack", "Attack"]),
        (compressor("release_ms"), TRACKS, ["Release", "Release"]),
        (band("low"), TRACKS, ["Lows", "Tiefen"]),
        (band("mid"), TRACKS, ["Mids", "Mitten"]),
        (band("high"), TRACKS, ["Highs", "Höhen"]),
        (
            &band("low")["properties"]["frequency"],
            TRACKS,
            ["Frequency", "Frequenz"],
        ),
        (hits("attack"), TRACKS, ["Hit attack", "Anschlag"]),
        (hits("sustain"), TRACKS, ["Hit sustain", "Ausklang"]),
    ] {
        let words = descriptions(argument);
        let described = words.split_whitespace().collect::<Vec<_>>().join(" ");
        for name in names.map(|name| format!("\"{name}\"")) {
            assert!(texts.contains(&name), "the app no longer says {name}");
            assert!(described.contains(&name), "{name}: {described}");
        }
    }
}

/// Every description in `schema`.
fn descriptions(schema: &Value) -> String {
    match schema {
        Value::Object(fields) => fields
            .iter()
            .map(|(key, value)| match value.as_str() {
                Some(text) if key == "description" => format!("{text}\n"),
                _ => descriptions(value),
            })
            .collect(),
        Value::Array(items) => items.iter().map(descriptions).collect(),
        _ => String::new(),
    }
}
