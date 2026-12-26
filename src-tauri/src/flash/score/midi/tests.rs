use super::*;
use midly::TrackEvent;

fn export(text: &str) -> Vec<u8> {
    Score::read(text).unwrap().midi().unwrap()
}

/// The channel messages of a track with their ticks.
fn messages(track: &[TrackEvent]) -> Vec<(u32, u8, MidiMessage)> {
    let mut tick = 0;
    let mut found = Vec::new();
    for event in track {
        tick += event.delta.as_int();
        if let TrackEventKind::Midi { channel, message } = event.kind {
            found.push((tick, channel.as_int(), message));
        }
    }
    found
}

/// Name, channel and General MIDI program of every track with music. The program comes first.
fn instruments(bytes: &[u8]) -> Vec<(String, u8, u8)> {
    let file = Smf::parse(bytes).unwrap();
    let instrument = |track: &Track| {
        let TrackEventKind::Meta(MetaMessage::TrackName(name)) = track[0].kind else {
            panic!("a track without a name");
        };
        let name = String::from_utf8_lossy(name).into_owned();
        let messages = messages(track);
        let (0, channel, MidiMessage::ProgramChange { program }) = messages[0] else {
            panic!("{name} starts without a program");
        };
        assert!(messages.iter().all(|(_, other, _)| *other == channel));
        (name, channel, program.as_int())
    };
    file.tracks[1..].iter().map(instrument).collect()
}

#[test]
fn every_part_starts_with_its_instrument() {
    let bytes = export(
        "M:4/4\nL:1/8\nQ:1/4=120\nK:C\nV: Vocal\n\"C\"C8|\nV: Ins\nE8|\nV: Something\nG8|\n",
    );
    let part = |name: &str, channel, program| (name.to_owned(), channel, program);
    assert_eq!(
        instruments(&bytes),
        [
            part("Vocal", 14, 53),
            part("Ins", 1, 0),
            part("Something", 2, 0),
            part("Chords", 15, 48),
        ]
    );
}

#[test]
fn parts_on_the_same_channel_have_the_same_instrument() {
    let mut text = String::from("M:4/4\nL:1/8\nQ:1/4=120\nK:C\n");
    for index in 0..20 {
        text += &format!("V: {index}\nC8|\n");
    }
    text += "V: Vocal\n\"C\"C8|\n";
    let mut programs = [None; 16];
    for (name, channel, program) in instruments(&export(&text)) {
        let known = *programs[usize::from(channel)].get_or_insert(program);
        assert_eq!(known, program, "{name}");
    }
    assert_eq!(programs[9], None, "the tenth channel is for drums");
}

#[test]
fn tempo_metre_and_notes_keep_their_exact_time() {
    let bytes = export("M:6/8\nL:1/8\nQ:3/8=60\nK:C\nV: Ins\nC/D3/2z E3-|E2z F3|\n");
    let file = Smf::parse(&bytes).unwrap();
    assert_eq!(file.header.timing, Timing::Metrical(u15::new(480)));
    let conductor = &file.tracks[0];
    assert!(conductor.iter().any(|event| {
        event.delta == 0 && event.kind == TrackEventKind::Meta(MetaMessage::Tempo(666_667.into()))
    }));
    assert!(conductor.iter().any(|event| {
        let metre = MetaMessage::TimeSignature(6, 3, 24, 8);
        event.delta == 0 && event.kind == TrackEventKind::Meta(metre)
    }));
    let notes: Vec<_> = messages(&file.tracks[1])
        .into_iter()
        .filter_map(|(tick, _, message)| match message {
            MidiMessage::NoteOn { key, .. } => Some((tick, key.as_int(), true)),
            MidiMessage::NoteOff { key, .. } => Some((tick, key.as_int(), false)),
            _ => None,
        })
        .collect();
    assert_eq!(
        notes,
        [
            (0, 60, true),
            (120, 60, false),
            (120, 62, true),
            (480, 62, false),
            (720, 64, true),
            (1920, 64, false),
            (2160, 65, true),
            (2880, 65, false),
        ]
    );
}
