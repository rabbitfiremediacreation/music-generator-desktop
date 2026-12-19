//! The NVIDIA runtime computes without guidance and refuses every other scale than 1.
use super::PROVIDER;
use crate::{
    admission::validate_saved_profile,
    catalog::{self, ProviderProfile},
    generation_limits::validate_request,
    types::GenerateRequest,
};
use serde_json::{json, Value};

const NVIDIA: [&str; 3] = [
    "ace-music-flash-int4",
    "ace-music-flash-int8",
    "ace-music-flash-bf16",
];

fn profiles() -> (Vec<ProviderProfile>, Vec<ProviderProfile>) {
    let profiles = catalog::catalog().profiles.into_iter();
    profiles
        .filter(|profile| profile.selection.provider == PROVIDER)
        .partition(|profile| NVIDIA.contains(&profile.selection.synthesis.as_str()))
}

fn check(profile: &ProviderProfile, cfg_scale: Option<f64>) -> Result<(), String> {
    let request = GenerateRequest {
        prompt: "Warm jazz".into(),
        instrumental: true,
        duration: 30.0,
        cfg_scale,
        ..Default::default()
    };
    let checked = validate_request(&request, &profile.capabilities);
    checked.map(|_| ()).map_err(|error| error.to_string())
}

#[test]
fn only_the_mac_engines_offer_guidance() {
    let (nvidia, mac) = profiles();
    assert_eq!((nvidia.len(), mac.len()), (3, 4));
    for profile in &nvidia {
        assert!(profile.capabilities.cfg_range().is_none());
        assert_eq!(check(profile, None), Ok(()));
        assert_eq!(check(profile, Some(1.0)), Ok(()));
        assert_eq!(
            check(profile, Some(2.0)),
            Err("flash_cfg_unsupported".into())
        );
    }
    assert!(mac.iter().all(|profile| check(profile, Some(2.0)).is_ok()));
}

#[test]
fn songs_saved_with_a_guidance_range_still_match_their_profile() {
    for profile in profiles().0 {
        let selection = &profile.selection;
        let mut saved =
            serde_json::to_value(catalog::generation_profile(selection).unwrap()).unwrap();
        let is_current = |saved: &Value| {
            validate_saved_profile(selection, &json!({"generation_profile": saved}))
        };
        is_current(&saved).unwrap();
        saved["capabilities"]["inference"]["cfg_scale"] =
            json!({"min": 1.0, "max": 20.0, "default": 1.0, "step": 0.1});
        is_current(&saved).unwrap();
        for (cfg_scale, accepted) in [(1.0, true), (2.0, false)] {
            let params = json!({"generation_profile": saved, "cfg_scale": cfg_scale});
            assert_eq!(validate_saved_profile(selection, &params).is_ok(), accepted);
        }
        saved["capabilities"]["max_duration"] = json!(1);
        assert!(is_current(&saved).is_err());
    }
}
