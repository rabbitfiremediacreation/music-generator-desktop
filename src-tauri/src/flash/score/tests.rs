use super::{Note, Problem, Score, Section};
use midly::{MetaMessage, MidiMessage, Smf, TrackEventKind};

const HEADER: &str = "X:1\nT:\nM:4/4\nL:1/8\nQ:1/4=120\nV: Vocal clef=treble name=\"Vocal Melody\"\nV: Ins clef=treble\nK:D\n";

/// Two voices that take turns, as the model writes them.
const SCORE: &str = "% intro
V: Vocal
Z2|
V: Ins
\"D\"D2F2z4|\"A7/C#\"c8-|
% pre-chorus
V: Vocal
\"Bm\"z4B,2=c'2|\"G\"c'4=f2f2-|
V: Ins
c4z4|Z|
V: Vocal
f2=f2f4|
V: Ins
z8|
";

fn read(body: &str) -> Result<Score, Problem> {
    Score::read(&format!("{HEADER}{body}"))
}

fn notes(score: &Score, voice: usize) -> Vec<(u8, u32, u32)> {
    let notes = score.voices[voice].notes.iter();
    notes
        .map(|note| (note.pitch, note.start / 240, note.end / 240))
        .collect()
}

#[test]
fn notes_rests_and_ties_keep_their_pitch_and_time() {
    let score = read(SCORE).unwrap();
    // In eighth notes: `c` is sharp in D major, and naturals last until the end of their bar.
    assert_eq!(
        notes(&score, 1),
        [(62, 0, 2), (66, 2, 4), (73, 8, 20)],
        "a tie across a section"
    );
    assert_eq!(
        notes(&score, 0),
        [
            (59, 20, 22),
            (84, 22, 24),
            (85, 24, 28),
            (77, 28, 30),
            (77, 30, 34),
            (77, 34, 36),
            (77, 36, 40),
        ]
    );
    assert!(score.voices.iter().all(|voice| voice.end == 40 * 240));
}

#[test]
fn sections_keep_their_bars() {
    let section = |name: &str, first_bar| Section {
        name: name.to_owned(),
        first_bar,
    };
    assert_eq!(
        read(SCORE).unwrap().sections,
        [section("intro", 0), section("pre-chorus", 2)]
    );
}

#[test]
fn reads_lengths_octaves_and_accidentals() {
    let score = read("V: Ins\n^F,/_B//z//C,,3/2 c'3/2 ^^G _A2z||").unwrap();
    let start = |index: usize| score.voices[0].notes[index].start;
    assert_eq!(
        score.voices[0].notes[0],
        Note {
            pitch: 54,
            start: 0,
            end: 120
        }
    );
    let pitches: Vec<u8> = score.voices[0]
        .notes
        .iter()
        .map(|note| note.pitch)
        .collect();
    assert_eq!(pitches, [54, 70, 37, 85, 69, 68]);
    assert_eq!((start(1), start(2), start(3)), (120, 240, 600));
}

#[test]
fn unreadable_scores_are_refused_with_the_line() {
    let notation = |text: &str| Problem::Notation {
        line: 10,
        text: text.to_owned(),
    };
    let line = 10;
    for (body, problem) in [
        ("V: Ins\nCD(3EFG A4|", notation("(3EFG A4|")),
        ("V: Ins\n[CE]8|", notation("[CE]8|")),
        ("V: Ins\nC3>D E4|", notation(">D E4|")),
        ("V: Ins\n|:C8:|", notation("|:C8:|")),
        ("V: Ins\nC8:|", notation(":|")),
        ("V: Ins\nK:C", notation("K:C")),
        ("V: Ins\n\"Dm", notation("\"Dm")),
        ("V: Ins\nC1/7 D7|", notation("1/7")),
        ("V: Ins\nC99999999999|", notation("C99999999999")),
        ("V: Ins\nC4|", Problem::Bar { line }),
        ("V: Ins\nC4Z|", Problem::Bar { line }),
        ("V: Ins\nZ99999999|", Problem::Bar { line }),
        ("V: Ins\nC4-D4|", Problem::Tie { line }),
        ("V: Ins\nC4-=C4|", Problem::Tie { line }),
        ("V: Ins\nC4-z4|", Problem::Tie { line }),
        (
            "V: Ins\nC8|\nV: Vocal\nZ2|\n% verse",
            Problem::Voices { line: 13 },
        ),
        ("V: Ins", Problem::Empty),
    ] {
        let found = read(body).map(|_| ()).unwrap_err();
        assert_eq!(found, problem, "{body}");
    }
    let huge = read(&"\"C\"C\"D\"C6|".repeat(10_000));
    assert_eq!(huge.unwrap_err(), Problem::Size);
    for field in ["M:4/4\n", "L:1/8\n", "Q:1/4=120\n", "K:D\n"] {
        let text = format!("{HEADER}{SCORE}").replace(field, "");
        let name = field.chars().next().unwrap();
        assert_eq!(Score::read(&text).unwrap_err(), Problem::Header(name));
    }
}

#[test]
fn the_midi_file_has_the_tempo_metre_sections_and_one_track_per_part() {
    let bytes = read(SCORE).unwrap().midi().unwrap();
    let file = Smf::parse(&bytes).unwrap();
    let mut names = Vec::new();
    let mut heard = Vec::new();
    let mut meta = Vec::new();
    let mut ends = Vec::new();
    for track in &file.tracks {
        let (mut tick, mut open, mut notes) = (0, Vec::new(), Vec::new());
        for event in track {
            tick += event.delta.as_int() / 240;
            match event.kind {
                TrackEventKind::Meta(MetaMessage::TrackName(name)) => {
                    names.push(String::from_utf8_lossy(name));
                }
                TrackEventKind::Meta(MetaMessage::EndOfTrack) => ends.push(tick),
                TrackEventKind::Meta(message) => meta.push((tick, message)),
                TrackEventKind::Midi { message, .. } => match message {
                    MidiMessage::NoteOn { key, .. } => open.push((key.as_int(), tick)),
                    MidiMessage::NoteOff { key, .. } => {
                        let index = open.iter().position(|(pitch, _)| *pitch == key.as_int());
                        let (pitch, start) = open.remove(index.unwrap());
                        notes.push((pitch, start, tick));
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        assert!(open.is_empty());
        heard.push(notes);
    }
    assert_eq!(names, ["Score", "Vocal", "Ins", "Chords"]);
    assert_eq!(ends, [40; 4], "rests at the end belong to the file");
    assert!(matches!(
        meta[..],
        [
            (0, MetaMessage::Tempo(tempo)),
            (0, MetaMessage::TimeSignature(4, 2, _, _)),
            (0, MetaMessage::KeySignature(2, false)),
            (0, MetaMessage::Marker(b"intro")),
            (16, MetaMessage::Marker(b"pre-chorus")),
        ] if tempo.as_int() == 500_000
    ));
    let score = read(SCORE).unwrap();
    assert_eq!(heard[1], notes(&score, 0));
    assert_eq!(heard[2], notes(&score, 1));
    assert_eq!(
        heard[3],
        [
            (50, 0, 8),
            (54, 0, 8),
            (57, 0, 8),
            (37, 8, 16),
            (57, 8, 16),
            (61, 8, 16),
            (64, 8, 16),
            (67, 8, 16),
            (59, 16, 24),
            (62, 16, 24),
            (66, 16, 24),
            (55, 24, 40),
            (59, 24, 40),
            (62, 24, 40),
        ]
    );
}

#[test]
fn an_unknown_chord_names_its_line() {
    let error = read("V: Ins\n\"Hx\"C8|").unwrap().midi().unwrap_err();
    assert_eq!(error.to_string(), "flash_score_chord:10:Hx");
}

#[test]
fn positions_skip_the_opening_rests_and_stay_inside_the_recording() {
    let score = read(
        "% intro\nV: Vocal\n\"N.C.\"z6\"D\"z2|z8|\nV: Ins\nZ2|\n% verse\nV: Vocal\nD8|Z|\nV: Ins\nZ2|\n% outro\nV: Vocal\nD8|\nV: Ins\nZ|",
    )
    .unwrap();
    let spans = |duration| -> Vec<(String, f64, f64)> {
        let positions = score.positions(duration).into_iter();
        positions
            .map(|part| (part.name, part.start, part.end))
            .collect()
    };
    let span = |name: &str, start, end| (name.to_owned(), start, end);
    // Bars last two seconds, and the first chord comes after one and a half.
    assert_eq!(
        spans(9.0),
        [
            span("intro", 0.0, 2.5),
            span("verse", 2.5, 6.5),
            span("outro", 6.5, 9.0)
        ]
    );
    assert_eq!(
        spans(4.0),
        [span("intro", 0.0, 2.5), span("verse", 2.5, 4.0)],
        "a draft that was stopped early"
    );
}
