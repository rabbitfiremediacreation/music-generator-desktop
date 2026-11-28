use super::{
    model::{Hit, Pad, SampleRef, Session},
    sample::Sample,
    voice::Voice,
};
use std::{collections::HashMap, ops::Range};

/// Render the session's hits for one project range as stereo frames at `rate`.
pub(crate) fn render(
    session: &Session,
    samples: &HashMap<SampleRef, Sample>,
    range: Range<u64>,
    rate: u32,
) -> Vec<[f32; 2]> {
    let mut output = vec![[0.0f32; 2]; (range.end - range.start) as usize];
    let shift = (f64::from(session.offset_ms) / 1000.0 * f64::from(rate)).round() as i64;
    let output_gain = 10f32.powf(session.output_db / 20.0);
    for (index, hit) in session.hits.iter().enumerate() {
        let settings = session.kit.pad(hit.pad);
        let Some(sample) = samples.get(&settings.sample) else {
            continue;
        };
        let start = hit.frame.saturating_add_signed(shift);
        let mut voice = Voice::new(sample, settings, hit.velocity, rate);
        if settings.choke {
            if let Some(next) = next_hat(&session.hits[index + 1..], hit.frame) {
                voice.choke_at(next - hit.frame, rate);
            }
        }
        let end = start + voice.frames();
        if start >= range.end || end <= range.start {
            continue;
        }
        let first = start.max(range.start);
        voice.add_to(&mut output[(first - range.start) as usize..], first - start);
    }
    if output_gain != 1.0 {
        for frame in &mut output {
            frame[0] *= output_gain;
            frame[1] *= output_gain;
        }
    }
    output
}

/// Hi-hats form one choke group: any later hat hit closes a ringing open hat.
fn next_hat(later: &[Hit], after: u64) -> Option<u64> {
    later
        .iter()
        .find(|hit| hit.frame > after && matches!(hit.pad, Pad::ClosedHat | Pad::OpenHat))
        .map(|hit| hit.frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stems::drums::{kit, model::*};

    fn fixture(hits: Vec<Hit>) -> (Session, HashMap<SampleRef, Sample>) {
        let mut kit = kit::builtin_kits().remove(0);
        for pad in &mut kit.pads {
            pad.sample = SampleRef::Builtin("tr808-fischer/ch".into());
        }
        kit.pads[Pad::OpenHat.index()].sample = SampleRef::Builtin("tr808-fischer/oh75".into());
        let samples = HashMap::from([
            (
                SampleRef::Builtin("tr808-fischer/ch".into()),
                Sample {
                    rate: 44_100,
                    frames: vec![[1.0; 2]; 10],
                },
            ),
            (
                SampleRef::Builtin("tr808-fischer/oh75".into()),
                Sample {
                    rate: 44_100,
                    frames: vec![[1.0; 2]; 1000],
                },
            ),
        ]);
        let session = Session {
            version: SESSION_VERSION,
            source_role: "drums".into(),
            blend: Blend::Replace,
            detection: Detection::default(),
            hits,
            kit,
            offset_ms: 0.0,
            output_db: 0.0,
        };
        (session, samples)
    }

    fn hit(pad: Pad, frame: u64) -> Hit {
        Hit {
            pad,
            frame,
            velocity: 1.0,
        }
    }

    #[test]
    fn hits_land_on_their_frame() {
        let (session, samples) = fixture(vec![hit(Pad::Kick, 5)]);
        let output = render(&session, &samples, 0..20, 44_100);
        assert_eq!(output[4], [0.0, 0.0]);
        assert!((output[5][0] - 1.0).abs() < 1e-6);
        assert_eq!(output[15], [0.0, 0.0]);
    }

    #[test]
    fn ranges_include_voices_started_earlier() {
        let (session, samples) = fixture(vec![hit(Pad::Kick, 5)]);
        let output = render(&session, &samples, 10..20, 44_100);
        assert!((output[0][0] - 1.0).abs() < 1e-6);
        assert_eq!(output[5], [0.0, 0.0]);
    }

    #[test]
    fn overlapping_hits_sum() {
        let (session, samples) = fixture(vec![hit(Pad::Kick, 0), hit(Pad::Snare, 0)]);
        assert!((render(&session, &samples, 0..1, 44_100)[0][0] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn closed_hat_chokes_the_open_hat() {
        let (session, samples) = fixture(vec![hit(Pad::OpenHat, 0), hit(Pad::ClosedHat, 100)]);
        let output = render(&session, &samples, 0..1000, 44_100);
        assert!(output[500][0] == 0.0);
        let (mut free, samples) = fixture(vec![hit(Pad::OpenHat, 0), hit(Pad::ClosedHat, 100)]);
        free.kit.pads[Pad::OpenHat.index()].choke = false;
        assert!(render(&free, &samples, 0..1000, 44_100)[500][0] > 0.9);
    }

    #[test]
    fn offset_and_output_gain_apply_to_every_hit() {
        let (mut session, samples) = fixture(vec![hit(Pad::Kick, 100)]);
        session.offset_ms = -1.0;
        session.output_db = -6.0;
        let output = render(&session, &samples, 0..200, 44_100);
        assert!(output[56][0] > 0.4 && output[55][0] == 0.0);
    }

    #[test]
    fn negative_offsets_clamp_at_the_project_start() {
        let (mut session, samples) = fixture(vec![hit(Pad::Kick, 0)]);
        session.offset_ms = -10.0;
        assert!((render(&session, &samples, 0..1, 44_100)[0][0] - 1.0).abs() < 1e-6);
    }
}
