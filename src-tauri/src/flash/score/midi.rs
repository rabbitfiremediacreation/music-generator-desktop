//! A score as a standard MIDI file: one track for tempo and sections, one per voice, one for chords.

use super::{chord, Problem, Score, WHOLE};
use crate::error::{message, Result};
use midly::{
    num::{u15, u24, u28, u4, u7},
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, Track, TrackEvent, TrackEventKind,
};

const CHORD_CHANNEL: u8 = 15;
const VOICE_VELOCITY: u8 = 96;
const CHORD_VELOCITY: u8 = 64;

/// The model writes the vocal line an octave above the voice in the recording.
const VOCAL_VOICE: &str = "Vocal";
const OCTAVE: u8 = 12;

/// What happens in a track, with the tick it happens at.
type Event<'a> = (u32, TrackEventKind<'a>);

impl Score {
    pub fn midi(&self) -> Result<Vec<u8>> {
        let mut tracks = vec![self.conductor()];
        for (index, voice) in self.voices.iter().enumerate() {
            // The first nine channels, since the tenth is reserved for drums.
            let channel = (index % 9) as u8;
            let lowered = if voice.name == VOCAL_VOICE { OCTAVE } else { 0 };
            let notes = voice
                .notes
                .iter()
                .flat_map(|note| {
                    let pitch = note.pitch.saturating_sub(lowered);
                    sounding(channel, pitch, VOICE_VELOCITY, note.start, note.end)
                })
                .collect();
            tracks.push(track(&voice.name, notes, voice.end));
        }
        tracks.push(track("Chords", self.chord_events()?, self.end()));
        let timing = Timing::Metrical(u15::new((WHOLE / 4) as u16));
        let mut file = Smf::new(Header::new(Format::Parallel, timing));
        file.tracks = tracks;
        let mut bytes = Vec::new();
        file.write_std(&mut bytes)
            .map_err(|error| message(error.to_string()))?;
        Ok(bytes)
    }

    fn conductor(&self) -> Track<'_> {
        let beat = (60_000_000.0 / self.quarters_per_minute).round() as u32;
        let mut events = vec![
            (0, MetaMessage::Tempo(u24::new(beat))),
            (
                0,
                MetaMessage::TimeSignature(
                    self.metre.beats,
                    self.metre.unit.trailing_zeros() as u8,
                    24,
                    8,
                ),
            ),
            (
                0,
                MetaMessage::KeySignature(self.key.fifths, self.key.minor),
            ),
        ];
        events.extend(self.sections.iter().map(|section| {
            (
                section.first_bar * self.metre.bar_ticks(),
                MetaMessage::Marker(section.name.as_bytes()),
            )
        }));
        let events = events
            .into_iter()
            .map(|(tick, event)| (tick, TrackEventKind::Meta(event)))
            .collect();
        track("Score", events, self.end())
    }

    /// Every chord sounds until the next one starts.
    fn chord_events(&self) -> Result<Vec<Event<'static>>> {
        let mut events = Vec::new();
        for (index, chord) in self.chords.iter().enumerate() {
            let mut next = self.chords[index..].iter().map(|other| other.start);
            let end = next
                .find(|start| *start > chord.start)
                .unwrap_or_else(|| self.end());
            let pitches = chord::pitches(&chord.name).ok_or_else(|| Problem::Chord {
                line: chord.line,
                name: chord.name.clone(),
            })?;
            events.extend(pitches.into_iter().flat_map(|pitch| {
                sounding(CHORD_CHANNEL, pitch, CHORD_VELOCITY, chord.start, end)
            }));
        }
        Ok(events)
    }
}

fn sounding(channel: u8, pitch: u8, velocity: u8, start: u32, end: u32) -> [Event<'static>; 2] {
    let key = u7::new(pitch);
    let event = |message| TrackEventKind::Midi {
        channel: u4::new(channel),
        message,
    };
    let vel = u7::new(velocity);
    [
        (start, event(MidiMessage::NoteOn { key, vel })),
        (
            end,
            event(MidiMessage::NoteOff {
                key,
                vel: u7::new(0),
            }),
        ),
    ]
}

/// Order the events, so that a note ends before the next one starts at the same tick. The track
/// lasts until `end`, also when it closes with a rest.
fn track<'a>(name: &'a str, mut events: Vec<Event<'a>>, end: u32) -> Track<'a> {
    let starts = |kind: &TrackEventKind| {
        matches!(
            kind,
            TrackEventKind::Midi {
                message: MidiMessage::NoteOn { .. },
                ..
            }
        )
    };
    events.sort_by_key(|(tick, kind)| (*tick, starts(kind)));
    events.insert(
        0,
        (
            0,
            TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes())),
        ),
    );
    events.push((end, TrackEventKind::Meta(MetaMessage::EndOfTrack)));
    let mut previous = 0;
    events
        .into_iter()
        .map(|(tick, kind)| {
            let delta = u28::new(tick - previous);
            previous = tick;
            TrackEvent { delta, kind }
        })
        .collect()
}
