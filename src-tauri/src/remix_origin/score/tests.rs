use super::{super::fixture::Library, *};
use crate::flash;
use serde_json::json;

const YUE2: &str = "yue2";

fn yue2_request(source: Option<&str>) -> Value {
    json!({
        "model_selection": {"provider": YUE2, "synthesis": "yue2/YuE2-3B-Q8_0.gguf", "language": ""},
        "prompt": "", "style": "Soul", "lyrics": "[Verse]\nSing", "instrumental": false, "duration": 60,
        "yue2": {"cot": "full", "abc": "X:1\nK:C\nCDEF|", "source_song_id": source},
    })
}

fn stored(library: &Library, id: &str) -> Value {
    library.db.song(id).unwrap().params[SCORE_ORIGIN].clone()
}

/// What a Flash song that follows the score of `source` would store.
fn for_flash(library: &Library, source: &str) -> Value {
    let request = serde_json::from_value(json!({
        "flash": {"score": "X:1\nK:C\nCDEF|", "source_song_id": source},
    }))
    .unwrap();
    let mut params = json!({});
    store(&library.db.lock(), &request, flash::PROVIDER, &mut params).unwrap();
    params[SCORE_ORIGIN].clone()
}

#[test]
fn a_yue2_song_keeps_the_flash_model_behind_its_score_after_the_original_was_deleted() {
    let library = Library::new();
    let origin = library.flash("original");
    let song = library.queue(&yue2_request(Some("original")));
    library.delete("original");
    assert_eq!(stored(&library, &song), origin);
    // The form sends the reference again, but no origin.
    let repeated = library.queue(&yue2_request(Some("original")));
    assert_eq!(stored(&library, &repeated), origin);
    let version = library.queue(&yue2_request(Some(&song)));
    assert_eq!(stored(&library, &version), origin);
}

#[test]
fn a_flash_song_names_the_yue2_song_and_nothing_older() {
    let library = Library::new();
    let flash = library.flash("original");
    let song = library.queue(&yue2_request(Some("original")));
    let origin = for_flash(&library, &song);
    assert_eq!(origin["model_selection"]["provider"], YUE2);
    assert_eq!(origin.get("score"), None);
    assert_eq!(for_flash(&library, "original"), Value::Null);
    assert_eq!(flash["engine"], flash::PROVIDER);
}

#[test]
fn only_a_known_song_with_a_score_yields_an_origin() {
    let library = Library::new();
    library.flash("original");
    let mut invented = yue2_request(None);
    invented[SCORE_ORIGIN] = json!({"engine": "invented"});
    let mut without_score = yue2_request(Some("original"));
    without_score["yue2"]["abc"] = json!(" ");
    for request in [invented, yue2_request(Some("missing")), without_score] {
        let song = library.queue(&request);
        assert_eq!(stored(&library, &song), Value::Null, "{request}");
    }
}

#[test]
fn a_remix_passes_on_the_model_behind_the_score_of_its_recording() {
    let library = Library::new();
    let origin = library.flash("original");
    let params = json!({"model_selection": {"provider": YUE2, "synthesis": "yue2", "language": ""},
        "score_origin": origin});
    library.song("yue2", Some(YUE2), &params, &json!({}));
    let remix = library.remix("cover", "yue2");
    let kept = library.origin(&remix);
    assert_eq!(kept["engine"], YUE2);
    assert_eq!(kept["score"], origin);
}
