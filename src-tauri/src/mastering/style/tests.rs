use super::{
    super::{
        curve::{Curve, BODY},
        goal::Goal,
        proposal::Measure,
    },
    Amount, Style,
};

const STYLES: [Style; 6] = [
    Style::Neutral,
    Style::Pop,
    Style::Electronic,
    Style::Rock,
    Style::HipHop,
    Style::Acoustic,
];
const MEASURES: [Measure; 4] = [
    Measure::Bass,
    Measure::Warmth,
    Measure::Presence,
    Measure::Air,
];

/// How far `curve` moves the target of `measure`, for a song that holds every band.
fn offset(curve: &Curve, measure: Measure) -> f64 {
    let everywhere = Curve::through(|_| Some(0.0));
    Goal::curve(curve, Amount::default(), &everywhere).shift(measure)
}

fn level(curve: &Curve, frequency: f64) -> f64 {
    curve
        .bands()
        .find(|(center, _)| (center / frequency - 1.0).abs() < 0.01)
        .and_then(|(_, level)| level)
        .unwrap()
}

#[test]
fn curves_follow_pink_noise_through_the_body_and_fall_above() {
    for style in STYLES {
        let curve = style.curve();
        assert!(curve.level(BODY).unwrap().abs() < 1e-9, "{style:?}");
        let shape = style.shape();
        // Above 2 kHz the curve falls by its tilt per octave, apart from the air.
        let octave = level(&curve, 4_000.0) - level(&curve, 2_000.0);
        let air = shape.high * (1.0 / (1.0 + 4.0) - 1.0 / (1.0 + 16.0));
        assert!(
            (octave - shape.tilt - air).abs() < 0.05,
            "{style:?}: {octave}"
        );
        // Between 630 Hz and 1.6 kHz it stays within a quarter decibel of pink noise.
        assert!(
            (level(&curve, 630.0) - level(&curve, 1_587.0)).abs() < 0.25,
            "{style:?}"
        );
    }
}

#[test]
fn styles_move_the_neutral_targets_moderately() {
    let neutral = Style::Neutral.curve();
    for measure in MEASURES {
        assert_eq!(offset(&neutral, measure), 0.0);
    }
    for style in STYLES {
        for measure in MEASURES {
            let offset = offset(&style.curve(), measure);
            assert!(offset.abs() <= 3.0, "{style:?} {offset}");
        }
    }
    let bass = |style: Style| offset(&style.curve(), Measure::Bass);
    assert!(bass(Style::HipHop) > bass(Style::Electronic));
    assert!(bass(Style::Electronic) > bass(Style::Pop));
    assert!(bass(Style::Acoustic) < bass(Style::Rock));
    let air = |style: Style| offset(&style.curve(), Measure::Air);
    assert!(air(Style::Pop) > 1.0 && air(Style::HipHop) < -1.0);
}

#[test]
fn a_curve_without_bands_moves_nothing() {
    let empty = Curve::from_fn(|_| None);
    assert_eq!(empty.level(BODY), None);
    for measure in MEASURES {
        assert_eq!(offset(&empty, measure), 0.0);
    }
}

#[test]
fn deviation_is_the_distance_per_band() {
    let pop = Style::Pop.curve();
    let deviation = pop.deviation(&Style::Neutral.curve());
    assert!(level(&deviation, 16_000.0) > 2.0);
    assert!(level(&deviation, 1_000.0).abs() < 0.1);
    assert!(pop
        .deviation(&pop)
        .bands()
        .all(|(_, level)| level == Some(0.0)));
}

#[test]
fn the_genre_named_first_decides() {
    for (text, style) in [
        (
            "German trip hop, lo-fi beats, vocals enter right away",
            Style::HipHop,
        ),
        (
            "Swiss German Mundart hip hop, boom bap, 90 BPM",
            Style::HipHop,
        ),
        ("English electro pop, upbeat, female lead vocal", Style::Pop),
        ("dark synthpop, cinematic electronic ballad", Style::Pop),
        ("Genre: Dark Electronic / Industrial Pop", Style::Electronic),
        (
            "hardtekk, gabber, hardcore techno, 185 BPM",
            Style::Electronic,
        ),
        ("hardcore techno with punk vocals", Style::Electronic),
        (
            "German Deutschpunk, 182 BPM, raw distorted guitars",
            Style::Rock,
        ),
        ("German ska punk, choppy offbeat guitar skanks", Style::Rock),
        (
            "90s dance, eurotrash, piano, as talkover",
            Style::Electronic,
        ),
        ("Traditional Appenzeller Streichmusik", Style::Acoustic),
        ("foggy forest chamber ambient, felt piano", Style::Acoustic),
        ("Drum'n'Bass", Style::Electronic),
        ("HIP-HOP", Style::HipHop),
        ("akustischer Liedermacher-Song", Style::Acoustic),
        ("Akustisch, ruhig", Style::Acoustic),
        ("русский рэп", Style::HipHop),
        ("українська електроніка", Style::Electronic),
        ("日本のロックバンド", Style::Rock),
        ("中文流行歌曲", Style::Pop),
        ("lagoon ambient, muted bell mallets", Style::Neutral),
        ("", Style::Neutral),
    ] {
        assert_eq!(Style::detect([text]), style, "{text}");
    }
}

#[test]
fn parts_of_words_do_not_count() {
    for text in [
        "rapped vocals",
        "skanking guitars",
        "emotional ballad",
        "popular tune",
    ] {
        assert_eq!(Style::detect([text]), Style::Neutral, "{text}");
    }
}

#[test]
fn negated_genres_do_not_count() {
    for (text, style) in [
        ("no rock, acoustic folk", Style::Acoustic),
        ("ohne Rock, nur Pop", Style::Pop),
        ("no rock", Style::Neutral),
        ("rock without pop vocals", Style::Rock),
        ("techno, not rap", Style::Electronic),
        ("kein Schlager, sondern Techno", Style::Electronic),
        ("sans rock, électronique", Style::Electronic),
        ("sin rock, hip hop", Style::HipHop),
        ("senza rock, folk", Style::Acoustic),
        ("bez rock, pop", Style::Pop),
        ("без рок, поп", Style::Pop),
        ("rock yok, pop", Style::Pop),
        ("ロックなし、ポップ", Style::Pop),
        ("没有摇滚，流行", Style::Pop),
        ("nonstop dance", Style::Electronic),
        ("piano, no drums", Style::Neutral),
        ("no electro pop, acoustic folk", Style::Acoustic),
        ("ohne Synth-Pop, Rock", Style::Rock),
        ("no hardcore techno, folk", Style::Acoustic),
        ("hardcore techno-free, folk", Style::Acoustic),
        ("no k-pop, acoustic", Style::Acoustic),
        ("electro pop free, hip hop", Style::HipHop),
        ("kein Trip-Hop, nur Techno", Style::Electronic),
        ("no dance, pop", Style::Pop),
        ("no electro, pop vocals", Style::Pop),
        ("no hardcore, techno", Style::Electronic),
        ("no rap rock, folk", Style::Acoustic),
        ("kein Elektro-Pop; Folk", Style::Acoustic),
        ("没有电子流行，民谣", Style::Acoustic),
        ("エレクトロポップなし、フォーク", Style::Acoustic),
    ] {
        assert_eq!(Style::detect([text]), style, "{text}");
    }
}

/// Genres of every style that `named` holds apart, in Latin, Chinese and Japanese script.
#[rustfmt::skip]
const GENRES: [[(&str, Style); 5]; 3] = [
    [("pop", Style::Pop), ("electro", Style::Electronic), ("hardcore", Style::Rock),
        ("rap", Style::HipHop), ("folk", Style::Acoustic)],
    [("流行", Style::Pop), ("电子", Style::Electronic), ("摇滚", Style::Rock),
        ("说唱", Style::HipHop), ("民谣", Style::Acoustic)],
    [("ポップ", Style::Pop), ("エレクトロ", Style::Electronic), ("ロック", Style::Rock),
        ("ラップ", Style::HipHop), ("フォーク", Style::Acoustic)],
];

/// Every pair of genres of different styles in `script`, with the space they need between them.
fn pairs(script: usize) -> impl Iterator<Item = ((&'static str, Style), (&'static str, Style))> {
    let genres = GENRES[script];
    genres
        .into_iter()
        .flat_map(move |first| genres.map(|second| (first, second)))
        .filter(|((_, first), (_, second))| first != second)
}

#[test]
fn a_negation_ends_with_its_clause() {
    for ((first, _), (second, style)) in pairs(0) {
        for mark in [", ", "; ", ". ", ": ", "\n"] {
            for text in [
                format!("no {first}{mark}{second}"),
                format!("{first} free{mark}{second}"),
            ] {
                assert_eq!(Style::detect([text.as_str()]), style, "{text}");
            }
        }
    }
    for script in [1, 2] {
        for ((first, _), (second, style)) in pairs(script) {
            for mark in ["，", "、", "。", "；"] {
                for text in [
                    format!("没有{first}{mark}{second}"),
                    format!("{first}なし{mark}{second}"),
                ] {
                    assert_eq!(Style::detect([text.as_str()]), style, "{text}");
                }
            }
        }
    }
}

#[test]
fn a_negation_cancels_a_whole_compound() {
    let space = [" ", "", ""];
    for script in 0..3 {
        let (before, after) = if script == 0 {
            ("no ", " free")
        } else {
            ("没有", "なし")
        };
        for ((first, _), (second, _)) in pairs(script) {
            let compound = format!("{first}{}{second}", space[script]);
            assert_ne!(Style::detect([compound.as_str()]), Style::Neutral);
            for (rest, style) in GENRES[script] {
                for text in [
                    format!("{before}{compound}, {rest}"),
                    format!("{compound}{after}, {rest}"),
                ] {
                    assert_eq!(Style::detect([text.as_str()]), style, "{text}");
                }
            }
        }
    }
}

#[test]
fn compounds_of_two_genres_count_as_the_one_they_name() {
    for text in [
        "electro pop",
        "Elektro-Pop",
        "techno pop",
        "エレクトロポップ",
        "电子流行",
    ] {
        assert_eq!(Style::detect([text]), Style::Pop, "{text}");
    }
    assert_eq!(Style::detect(["hardcore techno"]), Style::Electronic);
}

#[test]
fn each_field_is_read_on_its_own() {
    assert_eq!(Style::detect(["dance", "pop vocals"]), Style::Electronic);
    assert_eq!(
        Style::detect(["", "ambient", "hip hop beat"]),
        Style::HipHop
    );
    assert_eq!(Style::detect(["no rock", "rock anthem"]), Style::Rock);
}

#[test]
fn style_comes_before_prompt_and_caption() {
    let song: crate::types::Song = serde_json::from_value(serde_json::json!({
        "id": "s", "stem_project_count": 0, "stem_mix_count": 0, "group_id": "g", "created_at": "", "started_at": null, "finished_at": null,
        "status": "done", "message": null, "title": null, "lyrics": null, "seed": 0,
        "caption": "Swiss Mundart electro pop", "result_meta": null, "engine": null,
        "file": null, "audio_missing": false, "favorite": false, "folder_id": null,
        "letter": "", "path": null,
        "params": {"style": "hip hop, mundart", "prompt": "a rock anthem"},
    }))
    .unwrap();
    assert_eq!(Style::of(&song), Style::HipHop);
}
