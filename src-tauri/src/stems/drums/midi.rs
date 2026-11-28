use super::model::{Hit, Pad};
use crate::error::{message, Result};
use midly::{
    num::{u15, u24, u28, u4, u7},
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind,
};

const TICKS_PER_BEAT: u16 = 960;
const MICROS_PER_BEAT: u32 = 500_000;
const NOTE_TICKS: u64 = 240;
const DRUM_CHANNEL: u8 = 9;

/// Write hits as a GM drum track at 120 BPM so every hit keeps its exact time.
pub(crate) fn export(hits: &[Hit], rate: u32) -> Result<Vec<u8>> {
    let ticks_per_second = f64::from(TICKS_PER_BEAT) * 1_000_000.0 / f64::from(MICROS_PER_BEAT);
    let mut events: Vec<(u64, bool, u8, u8)> = Vec::with_capacity(hits.len() * 2);
    for hit in hits {
        let tick = (hit.frame as f64 / f64::from(rate) * ticks_per_second).round() as u64;
        let velocity = 1 + (hit.velocity.clamp(0.0, 1.0) * 126.0).round() as u8;
        events.push((tick, true, hit.pad.note(), velocity));
        events.push((tick + NOTE_TICKS, false, hit.pad.note(), 0));
    }
    events.sort_by_key(|&(tick, on, note, _)| (tick, on, note));
    let mut track = vec![
        meta(0, MetaMessage::TrackName(b"Drums")),
        meta(0, MetaMessage::Tempo(u24::new(MICROS_PER_BEAT))),
    ];
    let mut last = 0;
    for (tick, on, note, velocity) in events {
        let delta = u32::try_from(tick - last).map_err(|_| message("stem_drum_midi_invalid"))?;
        last = tick;
        let message = if on {
            MidiMessage::NoteOn {
                key: u7::new(note),
                vel: u7::new(velocity),
            }
        } else {
            MidiMessage::NoteOff {
                key: u7::new(note),
                vel: u7::new(0),
            }
        };
        track.push(TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Midi {
                channel: u4::new(DRUM_CHANNEL),
                message,
            },
        });
    }
    track.push(meta(0, MetaMessage::EndOfTrack));
    let smf = Smf {
        header: Header::new(
            Format::SingleTrack,
            Timing::Metrical(u15::new(TICKS_PER_BEAT)),
        ),
        tracks: vec![track],
    };
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes)?;
    Ok(bytes)
}

fn meta(delta: u32, message: MetaMessage<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::new(delta),
        kind: TrackEventKind::Meta(message),
    }
}

/// Read GM drum notes from any track, honoring tempo changes, and drop hits past `frames`.
pub(crate) fn import(bytes: &[u8], rate: u32, frames: u64) -> Result<Vec<Hit>> {
    let invalid = || message("stem_drum_midi_invalid");
    let smf = Smf::parse(bytes).map_err(|_| invalid())?;
    let Timing::Metrical(ticks) = smf.header.timing else {
        return Err(invalid());
    };
    let ticks = f64::from(ticks.as_int().max(1));
    let mut tempos = Vec::new();
    let mut notes = Vec::new();
    for track in &smf.tracks {
        let mut tick = 0u64;
        for event in track {
            tick += u64::from(event.delta.as_int());
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) => {
                    tempos.push((tick, tempo.as_int()))
                }
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel > 0 => {
                    if let Some(pad) = Pad::from_note(key.as_int()) {
                        notes.push((tick, pad, f32::from(vel.as_int() - 1) / 126.0));
                    }
                }
                _ => {}
            }
        }
    }
    tempos.sort_by_key(|&(tick, _)| tick);
    let mut hits: Vec<Hit> = notes
        .into_iter()
        .map(|(tick, pad, velocity)| Hit {
            pad,
            frame: (seconds(tick, &tempos, ticks) * f64::from(rate)).round() as u64,
            velocity: velocity.clamp(0.0, 1.0),
        })
        .filter(|hit| hit.frame < frames)
        .collect();
    hits.sort_by_key(|hit| (hit.frame, hit.pad));
    Ok(hits)
}

/// Integrate the tempo map up to `tick`; MIDI defaults to 120 BPM before the first tempo.
fn seconds(tick: u64, tempos: &[(u64, u32)], ticks_per_beat: f64) -> f64 {
    let mut elapsed = 0.0;
    let (mut from, mut tempo) = (0u64, MICROS_PER_BEAT);
    for &(change, next) in tempos.iter().take_while(|(change, _)| *change < tick) {
        elapsed += (change - from) as f64 * f64::from(tempo);
        from = change;
        tempo = next;
    }
    elapsed += (tick - from) as f64 * f64::from(tempo);
    elapsed / ticks_per_beat / 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_round_trip_within_a_tick() {
        let hits = vec![
            Hit {
                pad: Pad::Kick,
                frame: 0,
                velocity: 1.0,
            },
            Hit {
                pad: Pad::ClosedHat,
                frame: 22_050,
                velocity: 0.5,
            },
            Hit {
                pad: Pad::Snare,
                frame: 44_100,
                velocity: 0.0,
            },
            Hit {
                pad: Pad::OpenHat,
                frame: 66_150,
                velocity: 0.75,
            },
        ];
        let imported = import(&export(&hits, 44_100).unwrap(), 44_100, 100_000).unwrap();
        assert_eq!(imported.len(), hits.len());
        for (actual, expected) in imported.iter().zip(&hits) {
            assert_eq!(actual.pad, expected.pad);
            assert!(actual.frame.abs_diff(expected.frame) <= 23);
            assert!((actual.velocity - expected.velocity).abs() < 0.01);
        }
    }

    #[test]
    fn tempo_changes_are_honored() {
        let tempos = [(960, 250_000)];
        assert!((seconds(960, &tempos, 960.0) - 0.5).abs() < 1e-9);
        assert!((seconds(1920, &tempos, 960.0) - 0.75).abs() < 1e-9);
    }

    #[test]
    fn unknown_notes_and_late_hits_are_skipped() {
        let hits = vec![
            Hit {
                pad: Pad::Kick,
                frame: 10,
                velocity: 1.0,
            },
            Hit {
                pad: Pad::Kick,
                frame: 90_000,
                velocity: 1.0,
            },
        ];
        let imported = import(&export(&hits, 44_100).unwrap(), 44_100, 44_100).unwrap();
        assert_eq!(imported.len(), 1);
    }

    #[test]
    fn garbage_is_rejected() {
        assert!(import(b"MThd", 44_100, 10).is_err());
    }
}
