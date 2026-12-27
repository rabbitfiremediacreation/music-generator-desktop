use super::{arrange, key::Key, sheet::SheetSection, Note, Problem, Score};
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
fn a_score_lasts_as_long_as_its_bars_at_its_tempo() {
    let score = read(SCORE).unwrap();
    assert_eq!(score.seconds(score.end()), 10.0, "five bars of two seconds");
}

#[test]
fn sections_keep_their_bars() {
    let sections = read(SCORE).unwrap().sections;
    let bars: Vec<_> = sections
        .iter()
        .map(|section| (section.name.as_str(), section.first_bar))
        .collect();
    assert_eq!(bars, [("intro", 0), ("pre-chorus", 2)]);
}

#[test]
fn reads_lengths_octaves_and_accidentals() {
    let score = read("V: Ins\n^F,/_B//z//C,,3/2 c'3/2 ^^G _A2z||").unwrap();
    let start = |index: usize| score.voices[0].notes[index].start;
    assert_eq!(
        score.voices[0].notes[0],
        Note {
            letter: 'F',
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
    let sung = notes(&score, 0).into_iter();
    let sung: Vec<_> = sung
        .map(|(pitch, start, end)| (pitch - 12, start, end))
        .collect();
    assert_eq!(heard[1], sung, "vocals sound an octave below the score");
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

/// Four bars: the chorus starts under the chord of the verse and holds its last note.
const PARTS: &str = "% intro
V: Vocal
Z|
V: Ins
\"D\"D8|
% verse
V: Vocal
\"G\"G8|
V: Ins
Z|
% chorus
V: Vocal
z4\"A\"A4|B8-|
V: Ins
Z2|
% outro
V: Vocal
B8|
V: Ins
\"D\"D8|";

fn rearranged(order: &[usize]) -> String {
    let text = arrange(&format!("{HEADER}{PARTS}\n\n"), order).unwrap();
    text.strip_prefix(HEADER).unwrap().to_owned()
}

#[test]
fn the_old_order_is_the_same_score() {
    assert_eq!(rearranged(&[0, 1, 2, 3]), PARTS);
}

#[test]
fn a_repeated_section_brings_its_chord_and_ends_its_ties() {
    let chorus = |opening: &str, tie: &str| {
        format!("% chorus\nV: Vocal\n{opening}z4\"A\"A4|B8{tie}|\nV: Ins\nZ2|\n")
    };
    let expected = PARTS.replace(&chorus("", "-"), &(chorus("", "") + &chorus("\"G\"", "-")));
    assert_eq!(rearranged(&[0, 1, 2, 2, 3]), expected);
}

#[test]
fn sections_move_and_disappear_with_voices_of_equal_length() {
    for (order, bars) in [
        (&[3, 2, 1, 0][..], 5),
        (&[2], 2),
        (&[0, 1, 3], 3),
        (&[1, 1, 1], 3),
    ] {
        let score = read(&rearranged(order)).unwrap();
        let ticks = bars * score.metre.bar_ticks();
        assert!(score.voices.iter().all(|voice| voice.end == ticks));
        assert_eq!(score.voices.len(), 2);
    }
    let parts = read(PARTS).unwrap().parts();
    let seconds: Vec<_> = parts.iter().map(|part| part.seconds).collect();
    assert_eq!(seconds, [2.0, 2.0, 4.0, 2.0]);
}

#[test]
fn an_order_that_would_change_the_music_is_refused() {
    let change = |text: &str, order: &[usize]| arrange(&format!("{HEADER}{text}"), order);
    let refused = Err(Problem::Arrangement);
    for order in [&[][..], &[4]] {
        assert_eq!(change(PARTS, order), refused);
    }
    let sharp = PARTS.replace("B8-|", "^B8-|");
    assert!(change(&sharp, &[0, 2, 3]).is_ok());
    assert_eq!(
        change(&sharp, &[0, 3]),
        refused,
        "the sharp only comes with the tie"
    );
    let open = PARTS.replace("\"D\"D8|\n% verse", "\"D\"D8|\n% verse\nC8|");
    assert!(
        change(&open, &[0, 1]).is_err(),
        "voices of different length"
    );
    let unnamed = "% a\nV: Vocal\nZ|\nV: Ins\nC8|\n% b\nD8|\nV: Vocal\nZ|";
    assert!(change(unnamed, &[0, 1]).is_ok());
    assert_eq!(
        change(unnamed, &[1, 0]),
        refused,
        "the voice is only named in the section before"
    );
    let short = PARTS.strip_suffix("\nV: Ins\n\"D\"D8|").unwrap();
    assert!(matches!(change(short, &[0]), Err(Problem::Voices { .. })));
    assert_eq!(change(PARTS, &[1; 2000]), Err(Problem::Size));
}

#[test]
fn a_section_before_the_first_chord_stays_without_one() {
    let text = format!("{HEADER}% intro\nC8|\n% verse\n\"G\"D8|");
    let swapped = arrange(&text, &[1, 0]).unwrap();
    assert!(swapped.ends_with("% verse\n\"G\"D8|\n% intro\n\"N.C.\"C8|"));
    let plain = text.replace("\"G\"", "");
    assert!(!arrange(&plain, &[1, 0]).unwrap().contains("N.C."));
}

#[test]
fn a_hyphen_in_an_annotation_is_not_the_tie() {
    let text = format!("{HEADER}% a\nC8-\"^let-ring\"|\n% b\nC8|");
    let repeated = arrange(&text, &[0, 0, 1]).unwrap();
    let sections = "% a\nC8\"^let-ring\"|\n% a\nC8-\"^let-ring\"|\n% b\nC8|";
    assert!(repeated.ends_with(sections));
}

fn chords(section: &SheetSection) -> Vec<(&str, f64)> {
    let chords = section.chords.iter();
    chords
        .map(|chord| (chord.name.as_str(), chord.bar))
        .collect()
}

#[test]
fn a_sheet_places_chords_in_bars_of_their_section() {
    let sheet = read(SCORE).unwrap().sheet();
    assert_eq!((sheet.key.as_str(), sheet.tempo), ("D", 120.0));
    assert_eq!(sheet.metre, "4/4");
    let [intro, rise] = &sheet.sections[..] else {
        panic!("{sheet:?}")
    };
    assert_eq!((intro.name.as_str(), intro.bars), ("intro", 2));
    assert_eq!(chords(intro), [("D", 0.0), ("A7/C#", 1.0)]);
    assert_eq!((rise.name.as_str(), rise.bars), ("pre-chorus", 3));
    assert_eq!(chords(rise), [("Bm", 0.0), ("G", 1.0)]);
}

#[test]
fn a_sheet_keeps_several_chords_in_a_bar_and_the_one_that_still_sounds() {
    let sheet = read("% verse\n\"D\"C4\"Em\"D2\"A\"E2|\n% chorus\nC4\"G\"D4|").unwrap();
    let sections = sheet.sheet().sections;
    assert_eq!(chords(&sections[0]), [("D", 0.0), ("Em", 0.5), ("A", 0.75)]);
    assert_eq!(chords(&sections[1]), [("A", 0.0), ("G", 0.5)]);
}

#[test]
fn a_sheet_shows_music_without_a_section_name() {
    let names = |body: &str| {
        let sections = read(body).unwrap().sheet().sections;
        let names = sections.into_iter();
        names
            .map(|section| (section.name, section.bars))
            .collect::<Vec<_>>()
    };
    let named = |name: &str, bars| (name.to_owned(), bars);
    assert_eq!(names("\"C\"C8|D8|"), [named("", 2)]);
    assert_eq!(
        names("\"C\"C8|\n% verse\nD8|D8|"),
        [named("", 1), named("verse", 2)]
    );
}

#[test]
fn keys_keep_their_name() {
    for name in ["C", "F#", "Bb", "Cb", "Am", "C#m", "Ebm", "A#m", "Abm"] {
        assert_eq!(Key::parse(name).unwrap().name(), name);
    }
}

fn lead_lines(body: &str) -> Vec<String> {
    let sheet = read(body).unwrap().lead_sheet().unwrap();
    let sections = sheet.sections.into_iter();
    sections.flat_map(|section| section.lines).collect()
}

/// Four-bar melody that needs every kind of split, in the octave the model writes.
const MELODY: &str = "% verse
V: Vocal
\"D\"z d2 ^d3 =c2|\"G\"a6-\"A\"a2-|a8|z8|
% chorus
f3/2g/ a2 z4|
";

#[test]
fn a_lead_sheet_has_the_same_music_as_the_score() {
    for body in [SCORE, MELODY] {
        let score = read(body).unwrap();
        let sheet = score.lead_sheet().unwrap();
        let lines: Vec<_> = sheet.sections.iter().flat_map(|part| &part.lines).collect();
        let lines: Vec<_> = lines.iter().map(|line| line.as_str()).collect();
        let written = read(&format!("V: Vocal\n{}", lines.join("\n"))).unwrap();
        let lowered = if sheet.clef == "treble" { 12 } else { 0 };
        let vocal = |score: &Score, lowered: u8| -> Vec<_> {
            let voice = score.voices.iter().find(|voice| voice.name == "Vocal");
            let notes = voice.unwrap().notes.iter();
            notes
                .map(|note| (note.letter, note.pitch - lowered, note.start, note.end))
                .collect()
        };
        assert_eq!(vocal(&written, 0), vocal(&score, lowered));
        let chords = |score: &Score| -> Vec<_> {
            let chords = score.chords.iter();
            chords
                .map(|chord| (chord.name.clone(), chord.start))
                .collect()
        };
        assert_eq!(chords(&written), chords(&score));
    }
}

#[test]
fn a_lead_sheet_splits_notes_where_the_beat_must_stay_visible() {
    let [verse, chorus] = &lead_lines(MELODY)[..] else {
        panic!("a line for each section")
    };
    assert_eq!(verse, "\"D\"zD2^D- D2 =C2|\"G\"A6- \"A\"A2-|A8|z8|");
    assert_eq!(chorus, "F3/2G1/2 A2 z4|");
}

#[test]
fn a_lead_sheet_halves_crowded_lines() {
    let crowded = "c/d/e/f/ c/d/e/f/ c/d/e/f/ c/d/e/f/|";
    let body = format!("V: Vocal\n{crowded}{crowded}c8|c8|c8|c8|c8|c8|c8|");
    let bars: Vec<_> = lead_lines(&body)
        .iter()
        .map(|line| line.matches('|').count())
        .collect();
    assert_eq!(bars, [1, 1, 2, 4, 1]);
}

#[test]
fn a_low_voice_gets_the_clef_that_sounds_an_octave_lower() {
    let clef = |body: &str| read(body).unwrap().lead_sheet().unwrap().clef;
    assert_eq!(clef("V: Vocal\nD8|"), "treble-8");
    assert_eq!(clef("V: Vocal\na8|"), "treble");
}

#[test]
fn there_is_no_lead_sheet_without_a_singer_or_with_triplets() {
    for body in ["V: Ins\nC8|", "V: Vocal\nZ|", "V: Vocal\nC2/3D2/3E2/3z6|"] {
        assert_eq!(read(body).unwrap().lead_sheet(), None);
    }
}

#[test]
fn sheets_read_the_notation_of_yue2() {
    let score = Score::read(
        "X:1\nT:\nM:4/4\nL:1/16\nQ:1/4=122\nV: Vocal clef=treble name=\"Vocal Melody\" snm=\"Vocal\"
V: Ins clef=treble name=\"Ins Melody\" snm=\"Inst.\"\nK:Gm\n% silence\nV: Vocal\nZ|\nV: Ins\nZ|
% verse\nV: Vocal\n\"Gm\"B2B2B2B2B2B2B2G2|\"Eb\"B4z4\"F7sus4\"F8|\nV: Ins\nZ|z4FzFzEz3Dz3|\n",
    )
    .unwrap();
    assert_eq!(score.sheet().sections.len(), 2);
    let lead = score.lead_sheet().unwrap();
    assert_eq!((lead.key.as_str(), lead.clef), ("Gm", "treble-8"));
    assert_eq!(lead.sections[1].name, "verse");
    assert_eq!(
        lead.sections[1].lines,
        ["\"Gm\"BB BB BB BG|\"Eb\"B2 z2 \"F7sus4\"F4|"]
    );
}
