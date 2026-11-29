use super::{Artifact, Pin, Profile, RATE};
use std::{collections::HashMap, sync::LazyLock};

pub(crate) const ENGINE: &str = "bs-roformer";
pub(super) const REPOSITORY: &str = "ZFTurbo/Music-Source-Separation-Training";
pub(super) const WEIGHTS_LICENSE_URL: &str =
    "https://github.com/ZFTurbo/Music-Source-Separation-Training/issues/245#issuecomment-5834608838";

pub(super) struct Release {
    pub tag: &'static str,
    pub weights: Artifact,
    pub config: Artifact,
}

// Keep previously supported releases here so queued jobs retain their exact config and weights.
const RELEASES: &[Release] = &[Release {
    tag: "v1.0.21",
    weights: Artifact {
        file: "mvsep_mega_model_bs_roformer_53_stems_v1.ckpt",
        bytes: 1_368_919_887,
        sha256: "c62820893bbf86d4e734f966bd142d9157cfc8bb8e79e9d8f9ea553f3ff3519f",
    },
    config: Artifact {
        file: "mvsep_mega_model_bs_roformer_53_stems.yaml",
        bytes: 4184,
        sha256: "7e198062a251587088adb91215a4f44ab59e67bd62fcc805cf54d6e7dfc51103",
    },
}];

pub(super) fn release(pin: &Pin) -> Option<&'static Release> {
    if pin.model != PROFILE.id || pin.repository != REPOSITORY {
        return None;
    }
    RELEASES.iter().find(|release| release.tag == pin.revision)
}

pub(super) const PROFILE: Profile = Profile {
    id: "mvsep-mega-53",
    name: "MVSep Mega 53",
    author: "ZFTurbo and MVSep",
    repository: REPOSITORY,
    revision: RELEASES[0].tag,
    roles: &[
        "accordion",
        "acoustic-guitar",
        "back-vocal",
        "banjo",
        "bass",
        "bassoon",
        "bells",
        "bowed_strings",
        "brass",
        "cello",
        "clarinet",
        "congas",
        "digital-piano",
        "dobro",
        "double-bass",
        "drums",
        "electric-guitar",
        "flute",
        "french-horn",
        "glockenspiel",
        "guitar",
        "harmonica",
        "harp",
        "harpsichord",
        "hh",
        "keys",
        "kick",
        "lead-vocal",
        "mandolin",
        "marimba",
        "oboe",
        "organ",
        "percussion",
        "piano",
        "saxophone",
        "sitar",
        "snare",
        "strings",
        "synth",
        "tambourine",
        "timpani",
        "toms",
        "triangle",
        "trombone",
        "trumpet",
        "tuba",
        "ukulele",
        "viola",
        "violin",
        "vocal",
        "wind",
        "wind-chimes",
        "woodwind",
    ],
    architecture: "BS-RoFormer",
    engine: ENGINE,
    engine_version: "1",
    code_license: "MIT",
    weights_license: "MIT",
    weights_license_url: Some(WEIGHTS_LICENSE_URL),
    sample_rate: RATE,
    input_channels: [1, 2],
    backends: &["cpu", "mps", "cuda"],
    source_url: Some(
        "https://github.com/ZFTurbo/Music-Source-Separation-Training/releases/tag/v1.0.21",
    ),
    recommended_vram_gb: Some(16),
    artifact: RELEASES[0].weights,
    configuration: RELEASES[0].config,
};

/// Keep detailed estimates audible ahead of their aggregate. A complementary
/// track is only audible alongside its own target and the reconstruction difference.
pub(crate) fn muted_roles(outputs: &[String]) -> Vec<String> {
    static OVERLAPS: LazyLock<HashMap<&str, Vec<&str>>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../models/mega53-overlaps.json"))
            .expect("curated Mega 53 stem overlaps")
    });
    outputs
        .iter()
        .filter(|role| {
            let complement = if role.as_str() == "instrumental" {
                Some("vocal")
            } else {
                role.strip_prefix("no_")
            };
            if let Some(target) = complement {
                return outputs
                    .iter()
                    .any(|other| other != *role && other != target && other != "residual");
            }
            OVERLAPS.get(role.as_str()).is_some_and(|children| {
                outputs
                    .iter()
                    .any(|other| children.contains(&other.as_str()))
            })
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_the_release_stem_ids_and_favors_detail_only_if_present() {
        assert_eq!(PROFILE.roles.len(), 53);
        assert_eq!(PROFILE.roles[34], "saxophone");
        let roles = [
            "vocal",
            "lead-vocal",
            "back-vocal",
            "drums",
            "saxophone",
            "residual",
        ]
        .map(str::to_owned);
        assert_eq!(muted_roles(&roles), ["vocal"]);
        let pair = ["saxophone", "no_saxophone", "residual"].map(str::to_owned);
        assert!(muted_roles(&pair).is_empty());
    }
}
