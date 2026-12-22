use super::*;
use crate::{flash::FlashOptions, generation_limits::validate_request};
use serde_json::json;

const FLASH: &str = "ace-music-flash-int8";
const YUE2: &str = "yue2/YuE2-3B-Q8_0.gguf";
const STABLE_AUDIO: &str = "stable-audio-3-small-music-q8_0";
const TEXT2MIDI: &str = "text2midi";
const SHORT: &str = "Warm jazz";

/// One, two and four bytes; the last two samples are several code points that show as one sign.
const SIGNS: [&str; 5] = ["x", "ä", "🎹", "e\u{301}", "👨\u{200d}👩\u{200d}👧"];

fn request(synthesis: &str, prompt: String, lyrics: String) -> GenerateRequest {
    let mut profiles = catalog::catalog().profiles.into_iter();
    let profile = profiles
        .find(|profile| profile.selection.synthesis == synthesis)
        .unwrap();
    GenerateRequest {
        model_selection: Some(profile.selection),
        prompt,
        instrumental: lyrics.is_empty() && profile.capabilities.instrumental,
        lyrics,
        duration: f64::from(profile.capabilities.max_duration.min(30)),
        ..Default::default()
    }
}

fn budget(request: &GenerateRequest) -> SongTextBudget {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    song_budget(&db, &Tokenizers::default(), request).unwrap()
}

/// The budget of a request, after checking that admission comes to the same verdict.
fn agreed(request: &GenerateRequest) -> TextBudget {
    let capabilities = catalog::capabilities(request.model_selection.as_ref().unwrap()).unwrap();
    let budget = budget(request).text.unwrap();
    let admitted = validate_request(request, &capabilities);
    assert_eq!(
        budget.exceeded(),
        admitted.is_err(),
        "{budget:?} {admitted:?}"
    );
    budget
}

/// As many whole signs as fit, filled up with plain letters to exactly `size`.
fn filled(sign: &str, size: usize, measure: fn(&str) -> usize) -> String {
    let count = size / measure(sign);
    sign.repeat(count) + &"x".repeat(size - count * measure(sign))
}

fn characters(text: &str) -> usize {
    text.chars().count()
}

#[test]
fn flash_counts_characters_exactly_as_admission_does() {
    for sign in ["x", "ä", "e\u{301}"] {
        let lyrics = filled(sign, 4096 - SHORT.len(), characters);
        for (extra, exceeded) in [("", false), ("x", true)] {
            let budget = agreed(&request(FLASH, SHORT.into(), format!("{lyrics}{extra}")));
            assert_eq!(
                budget,
                TextBudget::characters(&[&"x".repeat(4096), extra], 4096)
            );
            assert_eq!(budget.exceeded(), exceeded);
        }
    }
}

#[test]
fn flash_reports_bytes_where_they_run_out_before_the_characters() {
    for sign in ["🎹", "音", "👨\u{200d}👩\u{200d}👧"] {
        let lyrics = filled(sign, 8192 - SHORT.len(), str::len);
        assert!(characters(&lyrics) < 4000);
        for (extra, used) in [("", 8192), ("x", 8193)] {
            let budget = agreed(&request(FLASH, SHORT.into(), format!("{lyrics}{extra}")));
            assert_eq!(budget, TextBudget::bytes(used, 8192));
        }
    }
}

#[test]
fn native_models_count_bytes_exactly_as_admission_does() {
    for sign in SIGNS {
        let lyrics = filled(sign, 8192 - SHORT.len(), str::len);
        for (extra, used) in [("", 8192), ("x", 8193)] {
            let budget = agreed(&request(YUE2, SHORT.into(), format!("{lyrics}{extra}")));
            assert_eq!(budget, TextBudget::bytes(used, 8192));
        }
        let prompt = filled(sign, 8192, str::len);
        for (extra, used) in [("", 8192), ("x", 8193)] {
            let budget = agreed(&request(
                TEXT2MIDI,
                format!("{prompt}{extra}"),
                String::new(),
            ));
            assert_eq!(budget, TextBudget::bytes(used, 8192));
        }
    }
}

#[test]
fn text_the_app_adds_takes_up_room() {
    let separator = agreed(&GenerateRequest {
        style: "Piano".into(),
        ..request(FLASH, SHORT.into(), String::new())
    });
    assert_eq!(
        separator,
        TextBudget::characters(&["Warm jazz. Piano"], 4096)
    );
    for (model, added) in [
        (YUE2, "Instrumental, , no vocals"),
        (STABLE_AUDIO, "TrackType: Music, VocalType: Instrumental, "),
    ] {
        let prompt = "x".repeat(8192 - added.len());
        assert_eq!(
            agreed(&request(model, prompt.clone(), String::new())),
            TextBudget::bytes(8192, 8192)
        );
        assert_eq!(
            agreed(&request(model, prompt + "x", String::new())),
            TextBudget::bytes(8193, 8192)
        );
    }
}

#[test]
fn a_plan_description_that_replaces_the_prompt_shares_the_room_with_the_lyrics() {
    let frame = characters("# Caption\n\n\n# Lyric\n\n");
    let flash = |lyrics: usize, replaces: bool| GenerateRequest {
        flash: Some(
            serde_json::from_value::<FlashOptions>(
                json!({"plan_caption": "Slow waltz", "plan_caption_prompt": replaces}),
            )
            .unwrap(),
        ),
        ..request(FLASH, SHORT.into(), "x".repeat(lyrics))
    };
    let room = 4096 - frame - "Slow waltz".len();
    assert_eq!(agreed(&flash(room, true)).used, 4096);
    assert_eq!(agreed(&flash(room + 1, true)).used, 4097);
    assert_eq!(agreed(&flash(room + 1, false)).used, room + 1 + SHORT.len());
    assert!(budget(&flash(room + 1, true)).text_from_plan);
    assert!(!budget(&flash(room + 1, false)).text_from_plan);
}

#[test]
fn a_long_description_stays_the_reason_next_to_a_short_plan_description() {
    let request = GenerateRequest {
        flash: serde_json::from_value(
            json!({"plan_caption": "Slow waltz", "plan_caption_prompt": true}),
        )
        .unwrap(),
        ..request(FLASH, "x".repeat(4097), String::new())
    };
    assert_eq!(agreed(&request).used, 4097);
    assert!(!budget(&request).text_from_plan);
}

#[test]
fn the_plan_description_has_its_own_budget() {
    let plan = |caption: String| {
        let options: FlashOptions =
            serde_json::from_value(json!({"plan_caption": caption})).unwrap();
        let request = GenerateRequest {
            flash: Some(options.clone()),
            ..request(FLASH, SHORT.into(), String::new())
        };
        let budget = budget(&request).plan_caption;
        let exceeded = budget.is_some_and(|budget| budget.exceeded());
        assert_eq!(exceeded, options.validate().is_err());
        budget
    };
    assert_eq!(plan(" \n ".into()), None);
    assert_eq!(plan(" warm \n jazz ".into()).unwrap().used, 9);
    assert_eq!(plan("🎹".repeat(2048)).unwrap().used, 2048);
    assert_eq!(plan("ä".repeat(2049)).unwrap().used, 2049);
}

#[test]
fn every_model_without_advanced_settings_has_a_budget() {
    for profile in catalog::catalog().profiles {
        let model = &profile.selection.synthesis;
        assert!(budget(&request(model, SHORT.into(), String::new()))
            .text
            .is_some());
    }
}

#[test]
fn ace_step_has_no_limit_to_show() {
    let unlimited = SongTextBudget {
        text: None,
        text_from_plan: false,
        plan_caption: None,
        description: None,
        negative_prompt: None,
        description_tokens: None,
    };
    let request = GenerateRequest {
        prompt: "x".repeat(20_000),
        ..Default::default()
    };
    assert_eq!(budget(&request), unlimited);
}

#[test]
fn engines_with_a_token_limit_say_what_happens_to_the_rest() {
    let limit =
        |model: &str| budget(&request(model, SHORT.into(), String::new())).description_tokens;
    assert_eq!(
        limit(STABLE_AUDIO),
        Some(TokenLimit {
            limit: 256,
            cut: true
        })
    );
    assert_eq!(
        limit(TEXT2MIDI),
        Some(TokenLimit {
            limit: 512,
            cut: false
        })
    );
    assert_eq!(limit(FLASH), None);
}
