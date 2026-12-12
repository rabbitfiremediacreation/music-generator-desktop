use super::{finite_range, integer_range, is_base_model, present, AceOptions, TRACKS};
use crate::{
    error::{message, Result},
    types::RemixMode,
};
use serde_json::Value;

pub(super) const MAX_SECONDS: f64 = 600.0;
const MAX_AUDIO_CODES: usize = 3_000;

pub(super) fn validate(synthesis: &str, source: &Value) -> Result<()> {
    finite_range(source, "latent_shift", -f32::MAX as f64, f32::MAX as f64)?;
    finite_range(source, "latent_rescale", -f32::MAX as f64, f32::MAX as f64)?;
    integer_range(source, "lm_seed", -1, i64::from(u32::MAX))?;
    integer_range(source, "peak_clip", 0, 999)?;
    let output = source["output_format"].as_str().unwrap_or("wav16");
    if !matches!(output, "wav16" | "wav24" | "wav32" | "mp3") {
        return Err(message("Choose WAV16, WAV24, WAV32 or MP3 output"));
    }
    if let Some(bitrate) = source["mp3_bitrate"].as_u64() {
        if output != "mp3"
            || ![
                32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
            ]
            .contains(&bitrate)
        {
            return Err(message(
                "Choose a supported bitrate for ACE-Step MP3 output",
            ));
        }
    }
    if source["lm_negative_prompt"]
        .as_str()
        .is_some_and(|prompt| prompt.len() > 8192 || prompt.contains('\0'))
    {
        return Err(message(
            "The LM negative prompt must be at most 8 KiB and contain no NUL characters",
        ));
    }
    let codes = source["audio_codes"]
        .as_str()
        .filter(|codes| !codes.trim().is_empty());
    if let Some(codes) = codes {
        let entries = codes.split(',');
        if codes.len() > MAX_AUDIO_CODES * 8
            || entries.clone().count() > MAX_AUDIO_CODES
            || entries.into_iter().any(|entry| {
                let entry = entry.trim();
                !entry.bytes().all(|byte| byte.is_ascii_digit())
                    || !entry.parse::<u16>().is_ok_and(|code| code < u16::MAX)
            })
        {
            return Err(message(
                "Enter up to 3000 comma-separated ACE-Step audio codes (0–65534)",
            ));
        }
    }
    if source["duration"]
        .as_f64()
        .is_some_and(|duration| duration > MAX_SECONDS)
        && (output != "wav16" || codes.is_some())
    {
        return Err(message(
            "Extended ACE-Step generation requires WAV16 and generates codes per section",
        ));
    }
    let remix = source["remix"]["mode"].as_str();
    if remix == Some("extend") && output != "wav16" {
        return Err(message("extend_source_format"));
    }
    let cover = matches!(remix, Some("cover" | "cover-nofsq"));
    let repaint = remix == Some("repaint");
    let track_mode = matches!(remix, Some("extract" | "complete"));
    if remix.is_some() && (codes.is_some() || source["skip_lm"] == true) {
        return Err(message(
            "Audio-code and language-model controls apply to new ACE-Step songs",
        ));
    }
    if ["audio_cover_strength", "cover_noise_strength"]
        .iter()
        .any(|field| present(source, field).is_some())
        && !cover
    {
        return Err(message(
            "Cover controls require an ACE-Step cover or close cover",
        ));
    }
    finite_range(source, "audio_cover_strength", 0.0, 1.0)?;
    finite_range(source, "cover_noise_strength", 0.0, 1.0)?;
    if ["repainting_start", "repainting_end"]
        .iter()
        .any(|field| present(source, field).is_some())
        && !repaint
    {
        return Err(message("The repaint range requires an ACE-Step repaint"));
    }
    finite_range(source, "repainting_start", -MAX_SECONDS, MAX_SECONDS)?;
    finite_range(source, "repainting_end", -1.0, MAX_SECONDS)?;
    if let Some(end) = source["repainting_end"].as_f64().filter(|&end| end != -1.0) {
        let start = source["repainting_start"].as_f64().unwrap_or(0.0);
        if end < 0.0 || end <= start {
            return Err(message(
                "The repaint end must be after the start, or -1 for Auto",
            ));
        }
    }
    if track_mode
        && (!is_base_model(synthesis)
            || !source["track"]
                .as_str()
                .is_some_and(|track| TRACKS.contains(&track)))
    {
        return Err(message(
            "Choose an ACE-Step BASE or XL-BASE model and a track for Extract or Complete",
        ));
    }
    if !track_mode && present(source, "track").is_some() {
        return Err(message(
            "Track selection requires an ACE-Step Extract or Complete job",
        ));
    }
    Ok(())
}

/// Resolve the length after extending either edge, using the runner's Auto end rule.
pub(crate) fn edited_duration(
    mode: RemixMode,
    options: Option<&AceOptions>,
    source: f64,
) -> Result<f64> {
    if mode == RemixMode::Extend {
        return Ok(source + f64::from(super::extension::SECONDS));
    }
    if mode != RemixMode::Repaint {
        return Ok(source);
    }
    let start = options.and_then(|ace| ace.repainting_start).unwrap_or(0.0);
    let end = options.and_then(|ace| ace.repainting_end).unwrap_or(-1.0);
    let end = if end == -1.0 {
        if start < 0.0 {
            0.0
        } else {
            source
        }
    } else {
        end
    };
    let duration = source.max(end) - start.min(0.0);
    if !start.is_finite() || !end.is_finite() || end <= start || end < 0.0 || duration > MAX_SECONDS
    {
        return Err(message(
            "Choose a valid repaint range within the 600-second output limit",
        ));
    }
    Ok(duration)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_inpainting_and_both_outpaint_directions() {
        for (start, end, expected) in [(3.0, 6.0, 12.0), (-2.5, -1.0, 14.5), (12.0, 18.0, 18.0)] {
            let options = AceOptions {
                repainting_start: Some(start),
                repainting_end: Some(end),
                ..AceOptions::default()
            };
            assert_eq!(
                edited_duration(RemixMode::Repaint, Some(&options), 12.0).unwrap(),
                expected
            );
        }
        let invalid = AceOptions {
            repainting_start: Some(13.0),
            ..AceOptions::default()
        };
        assert!(edited_duration(RemixMode::Repaint, Some(&invalid), 12.0).is_err());
    }

    #[test]
    fn forwards_edit_controls_only_for_their_supported_modes() {
        let base = "acestep-v15-base-Q8_0.gguf";
        let turbo = "acestep-v15-turbo-Q8_0.gguf";
        let repaint =
            json!({"remix":{"mode":"repaint"},"ace":{"repainting_start":1.5,"repainting_end":3.0}});
        let extract = json!({"remix":{"mode":"extract"},"ace":{"track":"vocals"}});
        let cover = json!({"remix":{"mode":"cover"},"ace":{"cover_noise_strength":0.25}});
        for (params, field) in [
            (&repaint, "repainting_start"),
            (&extract, "track"),
            (&cover, "cover_noise_strength"),
        ] {
            crate::engine::ace::validate_profile_values(base, params).unwrap();
            let mut runner = json!({});
            crate::engine::ace::overlay_runner_fields(params, &mut runner);
            assert_eq!(runner[field], params["ace"][field]);
        }
        assert!(crate::engine::ace::validate_profile_values(turbo, &extract).is_err());
        assert!(validate(base, &json!({"cover_noise_strength":0.25})).is_err());
        assert!(validate(base, &json!({"repainting_end":0.0})).is_err());
    }
}
