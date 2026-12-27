use super::*;
use data::RuntimeStatus;
use serde_json::{json, Value};

const STANDARD_SFT: &str = "acestep-v15-sft-Q8_0.gguf";
const XL_SFT: &str = "acestep-v15-xl-sft-Q8_0.gguf";
const D: &str = "tts-agi-acestep-vocals-d";

fn selection(provider: &str, synthesis: &str) -> Selection {
    Selection {
        provider: provider.into(),
        synthesis: synthesis.into(),
        language: if provider == "ace-step" {
            "acestep-5Hz-lm-0.6B-Q8_0.gguf".into()
        } else {
            String::new()
        },
    }
}

fn hardware() -> Hardware {
    Hardware {
        ram_bytes: 128 * 1024 * 1024 * 1024,
        gpu: "Apple GPU".into(),
        integrated_gpu: false,
        vram_bytes: None,
        recommended_lm: "4B".into(),
        vae_chunk: None,
        platform: "macos",
        cpu_only: false,
        nvidia_card: false,
        nvidia: None,
        cuda: None,
    }
}

fn ace(synthesis: &str) -> Selection {
    selection("ace-step", synthesis)
}

#[test]
fn bundled_catalog_passes_schema_and_reference_checks() {
    let catalog = catalog().unwrap();
    assert_eq!(catalog.entries.len(), 13);
    assert_eq!(catalog.model_families.len(), 20);
    let a = &catalog.entries[0];
    assert_eq!(a.entry_id, "tts-agi-acestep-vocals-a");
    assert!(a.source.directory.is_empty());
    assert!(a.source.weights.is_none());
    assert_eq!(a.app_adapter_id, a.source.id());
    assert_eq!(a.files[0].path, "adapter_config.json");
}

#[test]
fn rejects_invalid_schema_pins_and_cross_references() {
    let raw: Value = serde_json::from_str(EMBEDDED).unwrap();
    for (pointer, invalid) in [
        ("/schema_version", json!("2.0.0")),
        ("/entries/0/source/revision", json!("main")),
        ("/entries/0/source/directory", json!("unsafe/../dir")),
        ("/entries/0/app_adapter_id", json!("0".repeat(64))),
        ("/entries/0/download_bytes", json!(0)),
        ("/entries/0/download_bytes", json!(123)),
        (
            "/entries/0/files/0/resolve_url",
            json!("https://huggingface.co/owner/name/resolve/main/adapter_config.json"),
        ),
        (
            "/entries/0/files/1/full_content_sha256_verified",
            json!(true),
        ),
        ("/entries/0/recommendation/status", json!("automatic")),
        ("/entries/0/compatibility/family", json!("unknown")),
        (
            "/entries/0/compatibility/training_base_revision",
            json!("a".repeat(40)),
        ),
        ("/entries/1/entry_id", raw["entries"][0]["entry_id"].clone()),
        ("/model_families/0/curated_entry_ids/0", json!("missing")),
        (
            "/model_families/0/curated_entry_ids/0",
            raw["model_families"][0]["curated_entry_ids"][1].clone(),
        ),
    ] {
        let mut tampered = raw.clone();
        *tampered.pointer_mut(pointer).unwrap() = invalid;
        assert!(
            validation::load(&tampered.to_string()).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn all_tts_variants_match_only_their_exact_family() {
    let catalog = catalog().unwrap();
    let families = [
        ("acestep-v15-base-Q8_0.gguf", "abfgh"),
        ("acestep-v15-sft-Q4_K_M.gguf", "d"),
        ("acestep-v15-turbo-BF16.gguf", "c"),
        ("acestep-v15-xl-sft-Q8_0.gguf", ""),
        ("acestep-v15-turbo-shift1-Q8_0.gguf", ""),
        ("acestep-v15-turbo-shift3-Q8_0.gguf", ""),
        ("acestep-v15-turbo-continuous-Q8_0.gguf", ""),
        ("acestep-v15-sftturbo50-Q8_0.gguf", ""),
        ("acestep-v15-xl-sftturbo50-Q8_0.gguf", ""),
    ];
    for (file, allowed) in families {
        let selection = ace(file);
        for variant in ['a', 'b', 'c', 'd', 'f', 'g', 'h'] {
            let entry_id = format!("tts-agi-acestep-vocals-{variant}");
            let result = installable_entry(
                &selection,
                &catalog.catalog_id,
                &entry_id,
                true,
                &hardware(),
            );
            assert_eq!(
                result.is_ok(),
                allowed.contains(variant),
                "{file} / {variant}"
            );
        }
    }
}

#[test]
fn offline_suggestions_and_runtime_evidence_are_independent_of_installation() {
    let sft = suggestions(&ace(STANDARD_SFT), false, &hardware()).unwrap();
    assert!(sft.profile_available);
    assert_eq!(sft.suggestions.len(), 1);
    let d = &sft.suggestions[0];
    assert_eq!(d.entry_id, D);
    assert_eq!(d.name, "D_sft2b_r128");
    assert!(d.show_by_default && d.installable);
    assert_eq!(d.runtime.status, RuntimeStatus::CommunityReported);
    assert!(d.training_base_revision.is_none());
    assert_ne!(d.observed_base_revision, Some(d.source.revision.as_str()));
    assert!(d.source_url.ends_with("/variants/D_sft2b_r128"));
    assert_eq!(d.license.identifier.as_deref(), Some("Apache-2.0"));
    assert!(d
        .base_licenses
        .iter()
        .any(|license| license.license.identifier.as_deref() == Some("MIT")));
    let dto = serde_json::to_value(d).unwrap();
    assert!(dto.get("verified").is_none());
    assert_eq!(dto["runtime"]["adapter_revision_reported"], Value::Null);
    assert_eq!(dto["runtime"]["performed_by_this_audit"], json!(false));
    assert_eq!(dto["full_weights_sha256_verified"], json!(false));

    let xl = suggestions(&ace(XL_SFT), false, &hardware()).unwrap();
    assert_eq!(xl.family.as_deref(), Some("acestep-v15-xl-sft"));
    assert!(xl.suggestions.is_empty());
    let base = suggestions(&ace("acestep-v15-base-Q8_0.gguf"), true, &hardware()).unwrap();
    assert_eq!(
        base.suggestions
            .iter()
            .filter(|entry| entry.show_by_default)
            .count(),
        3
    );
    assert_eq!(
        base.suggestions
            .iter()
            .filter(|entry| !entry.show_by_default)
            .map(|entry| entry.name)
            .collect::<Vec<_>>(),
        ["G_base2b_mlp", "F_base2b_lr5e5"]
    );
    assert!(base
        .suggestions
        .iter()
        .all(|entry| entry.runtime.status == RuntimeStatus::NotRun));
}

#[test]
fn alias_resolution_requires_a_known_owner_and_exact_base() {
    for base in ["ACE-Step/acestep-v15-sft", "ACE-Music/acestep-v15-sft"] {
        assert_eq!(ace_family(base), Some("acestep-v15-sft"));
    }
    for base in [
        "ACE-Step/acestep-v15-turbo",
        "ACE-Music/Ace-Step1.5/acestep-v15-turbo",
        "ACE-Step/Ace-Step1.5/acestep-v15-turbo",
    ] {
        assert_eq!(ace_family(base), Some("acestep-v15-turbo"));
    }
    for base in [
        "other/acestep-v15-sft",
        "ACE-Music/acestep-v15-turbo",
        "ACE-Music/Ace-Step1.5",
        "ACE-Step/not-an-actual-model",
        "https://huggingface.co.other/ACE-Music/acestep-v15-sft",
    ] {
        assert_eq!(ace_family(base), None);
    }
    assert_eq!(
        ace_search_base(&ace(STANDARD_SFT)),
        Some("ACE-Music/acestep-v15-sft")
    );
    assert_eq!(ace_search_base(&ace("acestep-v15-turbo-Q8_0.gguf")), None);
}

#[test]
fn candidate_visibility_matches_only_the_supported_profile() {
    for (provider, synthesis) in [
        ("audiocraft", "musicgen-small"),
        ("stable-audio-3", "stable-audio-3-small-music-q8_0"),
        ("stable-audio-3", "stable-audio-3-small-music-f16"),
    ] {
        let selection = selection(provider, synthesis);
        let result = suggestions(&selection, true, &hardware()).unwrap();
        assert_eq!(result.suggestions.len(), 1);
        let candidate = &result.suggestions[0];
        assert_eq!(candidate.status, Status::Candidate);
        assert_eq!(candidate.runtime.status, RuntimeStatus::NotRun);
        assert!(!candidate.show_by_default);
        assert_eq!(candidate.installable, result.profile_available);
        assert_eq!(
            installable_entry(
                &selection,
                result.catalog_id,
                candidate.entry_id,
                true,
                &hardware()
            )
            .is_ok(),
            candidate.installable
        );
    }
    for (provider, synthesis) in [
        ("audiocraft", "magnet-small-30secs"),
        ("heartmula", "heartmula-oss-3b-hny-q8_0"),
        ("heartmula", "heartmula-oss-3b-q8_0"),
        ("stable-audio-3", "stable-audio-3-medium-q8_0"),
        ("stable-audio-3", "stable-audio-3-small-sfx-q8_0"),
        (
            "stable-audio-3",
            "stable-audio-3-small-music/model.safetensors",
        ),
    ] {
        let result = suggestions(&selection(provider, synthesis), true, &hardware()).unwrap();
        assert!(result.suggestions.is_empty(), "{provider}/{synthesis}");
    }
    assert_ne!(
        family(&selection("heartmula", "heartmula-oss-3b-hny-q8_0")),
        family(&selection("heartmula", "heartmula-oss-3b-q8_0"))
    );
}

#[test]
fn held_and_research_entries_are_visible_only_as_noninstallable_records() {
    for (provider, synthesis, status, count) in [
        ("yue2", "yue2/YuE2-3B-Q8_0.gguf", Status::Held, 2),
        ("minimax-music3", "q4-0-q8-0-q4-0", Status::Held, 1),
        (
            "diffrhythm2",
            "diffrhythm2/model.safetensors",
            Status::ResearchOnly,
            1,
        ),
    ] {
        let selection = selection(provider, synthesis);
        let result = suggestions(&selection, true, &hardware()).unwrap();
        assert_eq!(result.suggestions.len(), count);
        for entry in &result.suggestions {
            assert_eq!(entry.status, status);
            assert!(!entry.installable && !entry.show_by_default);
            assert!(installable_entry(
                &selection,
                result.catalog_id,
                entry.entry_id,
                true,
                &hardware()
            )
            .is_err());
            if provider == "yue2" {
                assert!(entry.license.identifier.is_none());
            }
        }
        if provider == "minimax-music3" {
            assert!(!result.profile_available);
        }
    }
}

#[test]
fn catalog_install_rejects_unknown_identity_wrong_selection_and_bad_language() {
    let hardware = hardware();
    let id = &catalog().unwrap().catalog_id;
    let error = installable_entry(&ace(STANDARD_SFT), "invalid", D, true, &hardware).unwrap_err();
    assert_eq!(error.to_string(), "lora_catalog_invalid");
    let error = installable_entry(&ace(STANDARD_SFT), id, "unknown", true, &hardware).unwrap_err();
    assert_eq!(error.to_string(), "lora_catalog_entry_unavailable");
    assert!(installable_entry(&ace(XL_SFT), id, D, true, &hardware).is_err());
    let mut invalid = ace(STANDARD_SFT);
    invalid.language = "other".into();
    assert!(installable_entry(&invalid, id, D, true, &hardware).is_err());
    assert!(suggestions(&invalid, true, &hardware)
        .unwrap()
        .suggestions
        .is_empty());
}
