use crate::{engine::progress::Progress, flash::Sampler};
use serde::Deserialize;
use serde_json::Value;

pub(super) const RENDERED_PERCENT: u8 = 94;

/// Where the stages of an engine that writes its music before it renders it end, in percent.
#[derive(Clone, Copy)]
pub(super) struct Milestones {
    planned: f64,
    written: f64,
    rendered: f64,
}

impl Milestones {
    pub const TOKENS: Self = Self {
        planned: 24.0,
        written: 60.0,
        rendered: 93.0,
    };

    /// A Flash song in one pass has no audio that tells how far it is. Planning and writing take
    /// as long as 5 and 15 rendering steps and decoding as long as 6, measured with songs of 3
    /// and 10 minutes on the native engine.
    pub fn whole(params: &Value) -> Option<Self> {
        const PLANNING: f64 = 5.0;
        const WRITING: f64 = 15.0;
        const DECODING: f64 = 6.0;
        let flash = &params["flash"];
        if flash["streaming"] != false || !flash["retake"].is_null() {
            return None;
        }
        let sampler = Sampler::deserialize(&flash["sampler"]).unwrap_or_default();
        let steps = params["inference_steps"].as_u64().unwrap_or(16) as u32;
        let passes = match params["cfg_scale"].as_f64() {
            Some(scale) if scale != 1.0 => 2.0,
            _ => 1.0,
        };
        let rendering = sampler.cost(steps) * passes;
        let percent = |cost| 100.0 * cost / (PLANNING + WRITING + rendering + DECODING);
        Some(Self {
            planned: percent(PLANNING),
            written: percent(PLANNING + WRITING),
            rendered: percent(PLANNING + WRITING + rendering),
        })
    }
}

/// Estimate render progress from phase milestones and measured steps. Equal-length sections
/// each receive the same share of the render budget, with the end reserved for title and saving.
pub(super) fn render_percent(
    progress: &Progress,
    section: u32,
    sections: u32,
    milestones: Option<Milestones>,
) -> u8 {
    let Milestones {
        planned,
        written,
        rendered,
    } = milestones.unwrap_or(Milestones::TOKENS);
    let (start, end) = match progress.phase {
        "starting" => (0.0, 0.0),
        "loading" | "generation" => (2.0, 93.0),
        "planning" => (4.0_f64.min(planned), planned),
        "lm" => (planned, written),
        "synth" | "dit" if milestones.is_none() => (2.0, 93.0),
        "synth" | "dit" => (written, rendered),
        "vae" => (rendered, 100.0),
        _ => (0.0, 0.0),
    };
    let fraction = match (progress.step, progress.total_steps) {
        (Some(step), Some(total)) if total > 0 => f64::from(step.min(total)) / f64::from(total),
        _ => 0.0,
    };
    let phase_percent = start + (end - start) * fraction;
    let render_fraction = (f64::from(section - 1) + phase_percent / 100.0) / f64::from(sections);
    (2.0 + f64::from(RENDERED_PERCENT - 2) * render_fraction) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn steps(phase: &'static str, step: u32, total_steps: u32) -> Progress {
        Progress {
            step: Some(step),
            total_steps: Some(total_steps),
            ..Progress::new(phase)
        }
    }

    #[test]
    fn phase_steps_share_one_progress_scale_across_render_sections() {
        let tokens = Some(Milestones::TOKENS);
        let milestones = [
            render_percent(&steps("planning", 100, 200), 1, 2, tokens),
            render_percent(&steps("lm", 40, 100), 1, 2, tokens),
            render_percent(&steps("synth", 24, 32), 1, 2, tokens),
            render_percent(&Progress::new("vae"), 1, 2, tokens),
            render_percent(&Progress::new("starting"), 2, 2, tokens),
            render_percent(&steps("planning", 100, 200), 2, 2, tokens),
            render_percent(&steps("synth", 24, 32), 2, 2, tokens),
        ];
        assert!(milestones.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(milestones[4], 48);
        assert!(milestones[6] < RENDERED_PERCENT);
    }

    #[test]
    fn a_whole_song_leaves_most_of_the_bar_to_its_steps() {
        let percent = |params: &Value, progress: Progress| {
            render_percent(&progress, 1, 1, Milestones::whole(params))
        };
        let song = |steps: u32, flash: Value| json!({"inference_steps": steps, "flash": flash});
        let ultra = song(100, json!({"streaming": false}));
        assert_eq!(
            [
                Progress::new("planning"),
                steps("lm", 1, 2),
                Progress::new("dit"),
                steps("dit", 50, 100),
                Progress::new("vae"),
            ]
            .map(|progress| percent(&ultra, progress)),
            [5, 11, 16, 53, 89]
        );
        let rendering = |params: &Value| percent(params, Progress::new("dit"));
        let guided =
            json!({"inference_steps": 50, "cfg_scale": 3.0, "flash": {"streaming": false}});
        assert_eq!(rendering(&guided), rendering(&ultra));
        let euler = song(64, json!({"streaming": false, "sampler": "euler"}));
        let midpoint = song(32, json!({"streaming": false}));
        assert_eq!(rendering(&euler), rendering(&midpoint));
        let retake = json!({"streaming": false, "retake": {"song_id": "a", "seconds": 4}});
        for pieces in [json!(null), json!({"streaming": true}), retake] {
            assert!(Milestones::whole(&song(16, pieces)).is_none());
        }
    }
}
