//! Mastering of finished songs on request. The original file never changes.
pub(crate) mod audio;
#[cfg(test)]
mod bleed;
mod booming;
pub(crate) mod chain;
pub(crate) mod commands;
mod curve;
mod decision;
mod deesser;
mod delay;
mod dynamic_eq;
pub(crate) mod effect;
mod ending;
pub(crate) mod excerpt;
mod exciter;
mod gain;
mod goal;
pub(crate) mod latest_request;
mod level;
mod limiter;
mod loudness;
mod loudness_target;
mod low_end;
mod makeup;
pub(crate) mod maximizer;
mod memo;
pub(crate) mod monitor;
pub(crate) mod oversample;
pub(crate) mod own_curves;
mod plan;
mod preset;
mod preview;
mod profile;
mod proposal;
mod reach;
pub(crate) mod render;
pub(crate) mod requests;
pub(crate) mod resonance;
pub(crate) mod separation;
pub(crate) mod song_tracks;
pub(crate) mod store;
mod style;
mod tiktok;
mod track_plan;
mod track_settings;
mod track_target;
mod tracks;
mod transients;
mod true_peak;
mod width;
pub(crate) mod work;

#[cfg(test)]
mod balance_tests;
#[cfg(test)]
mod curve_listening;
#[cfg(test)]
mod listening;
#[cfg(test)]
mod preview_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod track_tests;

use crate::types::Song;
pub use dynamic_eq::{DynamicEq, DynamicEqBand, DynamicEqBands};
use goal::Goal;
pub use own_curves::OwnCurve;
use preset::Correction;
use profile::Profile;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub use style::{Amount, Style};
pub use track_settings::{Band, Compressor, Equalizer, TrackSettings, Treatment};
pub use transients::Transients;

/// The sound mastering aims for. In the app: "Preset".
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    /// "Balanced" (German "Ausgewogen"): rounds off tone, width and loudness without drawing
    /// attention.
    #[default]
    Balanced,
    /// "Punchy" (German "Druckvoll"): strong bass, denser and louder.
    Punchy,
    /// "Warm": more body in the low mids, softer highs.
    Warm,
    /// "Clear" (German "Klar"): tidy mids, more detail and air.
    Clear,
}

/// How firmly resonances and harsh highs are lowered. In the app: "Spectral filter" (German
/// "Spektralfilter").
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Spectral {
    Off,
    #[default]
    Gentle,
    Strong,
}

/// How a louder master treats its peaks. In the app: "Maximizer".
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Maximizer {
    #[default]
    Off,
    /// "Adaptive" (German "Adaptiv"): recovers quickly after a single peak.
    Adaptive,
    /// "Soft clip" (German "Soft-Clip"): rounds off short peaks.
    Clip,
    /// "Multiband" (German "Mehrband"): lowers only the range that causes a peak.
    Bands,
}

/// How loud a master gets. In the app: "Loudness" (German "Lautheit"). A target other than
/// `preset` is aimed for within half a LU with at most 12 dB of limiting, and the result tells how
/// hard the limiter had to work.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LoudnessTarget {
    /// The loudness of the preset, raised by the maximizer. It stays quieter where the limiter
    /// would have to work too hard.
    #[default]
    Preset,
    /// -14 LUFS at -1 dBTP, where Spotify plays music by default.
    Streaming,
    /// -16 LUFS at -1 dBTP, a guide value of the app for Sound Check in Apple Music.
    Apple,
    /// -9 LUFS at -2 dBTP, as loud as dense club and pop releases.
    Loud,
}

/// How much a master gives up so that less of it turns metallic when TikTok encodes it again. In
/// the app: "TikTok optimization" (German "TikTok-Optimierung"). It can help but is a guide value of
/// the app, not a specification by TikTok. Combine it with `loudness: "streaming"`, as the app
/// suggests. Use `mono_highs` unless the user wants another one.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TikTok {
    #[default]
    Off,
    /// "Full stereo" (German "Volles Stereo"): never widens and leaves out highs above 16 kHz.
    /// Helps the least.
    FullStereo,
    /// "Highs in mono" (German "Höhen in Mono"), recommended: also turns everything above about
    /// 5 kHz mono, so cymbals and reverb sound narrower.
    MonoHighs,
    /// "Fully mono" (German "Ganz mono"): helps the most but gives up the whole stereo image.
    Mono,
}

/// Level changes of the separated tracks in decibels, only with `tracks`. In the app: "Adjust mix"
/// (German "Mix anpassen").
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
#[serde(default)]
#[schemars(deny_unknown_fields)]
pub struct Mix {
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub vocals: f64,
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub drums: f64,
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub bass: f64,
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub other: f64,
}

impl Mix {
    const MOST: f64 = 3.0;

    fn valid(self) -> bool {
        [self.vocals, self.drums, self.bass, self.other]
            .iter()
            .all(|level| level.abs() <= Self::MOST)
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
pub struct Options {
    #[serde(default)]
    pub preset: Preset,
    /// The style whose target curve the tonal balance follows, below the preset as the sound
    /// character. In the app: "Style" (German "Stilrichtung"). Missing or null means "Automatic":
    /// the app detects it from the style, prompt or caption of the song, in this order. A finished
    /// master names the style it used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// A curve computed from songs, in place of a style: pass it without `style`. In the app: "Own
    /// curves" (German "Eigene Kurven"). The master keeps its values, so renaming or deleting the
    /// curve later changes nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<OwnCurve>,
    /// How far the style or own curve may reach beyond the limits of the preset, in percent: at 100
    /// up to 3 dB per band, at 0 only within them. The neutral style ignores it. In the app: "Style
    /// strength" (German "Stilstärke").
    #[serde(default)]
    pub style_amount: Amount,
    /// In the app: "Low-end control" (German "Tiefbass-Kontrolle"). How firmly notes below about
    /// 120 Hz that rise above the target curve are lowered, in percent, by at most 6 dB. At 0 the
    /// control is off. A low end that fits stays as it is. With separated tracks it acts on the
    /// bass, otherwise on the whole song.
    #[serde(default = "Amount::off")]
    #[schemars(default = "Amount::default")]
    pub low_end: Amount,
    #[serde(default, skip_serializing_if = "DynamicEq::is_off")]
    pub dynamic_eq: DynamicEq,
    /// In the app: "Exciter". How many new harmonics of the range from 2.5 to 8 kHz fill the highs
    /// above it, in percent: at 50 the air from 9 to 16 kHz gets about 4 dB louder, at 100 about
    /// 8 dB. Acts on the whole song. Missing, null or 0 switches it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exciter: Option<Amount>,
    /// How far the hits of the whole song and the decay after them rise or fall, in decibels, on top
    /// of what the preset does to the hits. In the app: "Transients" (German "Transienten"). Missing
    /// means neutral. A strong attack can make the master quieter with `loudness: "preset"`.
    #[serde(default, skip_serializing_if = "Transients::is_neutral")]
    pub transients: Transients,
    #[serde(default)]
    pub spectral: Spectral,
    #[serde(default)]
    pub maximizer: Maximizer,
    #[serde(default)]
    pub loudness: LoudnessTarget,
    #[serde(default)]
    pub tiktok: TikTok,
    /// In the app: "Fade-out". The seconds over which the master fades to silence at the end of what
    /// can be heard. Its length stays the same, and `loudness` counts without the fade. Missing, null
    /// or 0 leaves the ending as it is. `propose_master` names a duration for a song that breaks off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 0.0, max = ending::LONGEST))]
    pub fade_out: Option<f64>,
    /// Separate the song first and treat its tracks one by one. Only then `mix` and `treatment`
    /// apply. In the app: "Based on" (German "Grundlage") with "Separated tracks" ("Getrennte
    /// Spuren") for true and "Stereo mix" ("Stereosumme") for false.
    pub tracks: bool,
    #[serde(default)]
    pub mix: Mix,
    #[serde(default, skip_serializing_if = "Treatment::is_automatic")]
    pub treatment: Treatment,
    /// Set by the app from the song, never by people or agents: the song was requested without
    /// vocals, so its vocal track only holds what leaked from the others.
    #[serde(skip)]
    #[schemars(skip)]
    pub instrumental: bool,
}

impl Options {
    /// Whether every value lies within its limits.
    pub(crate) fn valid(&self) -> bool {
        self.mix.valid()
            && self.treatment.valid()
            && self.style_amount.valid()
            && self.low_end.valid()
            && self.dynamic_eq.valid()
            && self.exciter.is_none_or(Amount::valid)
            && self.transients.valid()
            && self
                .fade_out
                .is_none_or(|seconds| (0.0..=ending::LONGEST).contains(&seconds))
            && self.curve.is_none_or(|curve| curve.valid())
    }

    /// These options for `song`, with what the app knows about it: whether it was requested
    /// without vocals and, unless a style or an own curve was chosen, its style.
    pub(crate) fn for_song(self, song: &Song) -> Self {
        Self {
            instrumental: song.is_instrumental(),
            style: match self.curve {
                Some(_) => None,
                None => self.style.or_else(|| Some(Style::of(song))),
            },
            ..self
        }
    }

    /// The seconds of the fade-out, if there is one.
    fn fade(&self) -> Option<f64> {
        self.fade_out.filter(|&seconds| seconds > 0.0)
    }

    /// How wide the song may get: as wide as the songs of its own curve, or as the preset aims for.
    fn side(&self) -> Correction {
        let preset = self.preset.target().side;
        self.reference_side()
            .map_or(preset, |side| preset.towards(side))
    }

    /// How wide the songs of the own curve are, if it knows.
    fn reference_side(&self) -> Option<f64> {
        self.curve.and_then(|curve| curve.side)
    }

    /// Whether the accompaniment is widened on its own to leave room for the voice. The width of a
    /// reference is one of the whole song, which would end up wider than that.
    fn makes_room(&self) -> bool {
        self.tiktok.widens() && self.reference_side().is_none()
    }

    /// What the tone of a song or track measured as `profile` aims for.
    fn goal(&self, profile: &Profile) -> Goal {
        match self.curve {
            Some(curve) => Goal::own(&curve.levels, self.style_amount, &profile.even.spectrum),
            None => Goal::new(
                self.style.unwrap_or_default(),
                self.style_amount,
                &profile.spectrum,
            ),
        }
    }
}

/// What a master was made from.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Tracks,
    Stereo,
    /// Stereo because the separation failed.
    Fallback,
}
