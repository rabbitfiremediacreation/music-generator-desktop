use super::fixture::{ace_selection, Library};
use serde_json::{json, Value};

#[test]
fn remixes_and_extensions_keep_the_source_model_and_its_terms_after_it_was_deleted() {
    for mode in ["extend", "cover"] {
        let library = Library::new();
        let origin = library.flash("source");
        let id = library.remix(mode, "source");
        library.delete("source");
        assert_eq!(library.origin(&id), origin, "{mode}");
        let params = library.db.song(&id).unwrap().params.to_string();
        assert!(!params.contains("Private"), "{params}");
    }
}

#[test]
fn a_chain_names_the_model_at_its_beginning_and_a_repeated_job_keeps_it() {
    let library = Library::new();
    let origin = library.flash("source");
    let first = library.remix("extend", "source");
    let second = library.remix("extend", &first);
    library.delete("source");
    library.delete(&first);
    assert_eq!(library.origin(&second), origin);
    // The form sends the recording without any origin.
    let mut request = library.db.song(&second).unwrap().params;
    request["remix"].as_object_mut().unwrap().remove("origin");
    let repeated = library.queue(&request);
    assert_eq!(library.origin(&repeated), origin);
}

#[test]
fn retrying_a_failed_remix_keeps_its_origin_after_the_source_was_deleted() {
    let library = Library::new();
    let origin = library.flash("source");
    let id = library.queue(&json!({
        "model_selection": ace_selection(), "prompt": "Funk",
        "remix": {"mode": "extend", "source_song_id": "source"},
    }));
    library.db.claim_next().unwrap().unwrap();
    library.db.fail(&id, "stopped").unwrap();
    library.delete("source");
    library.db.retry(&id).unwrap();
    let (retried, params) = library.db.claim_next().unwrap().unwrap();
    assert_eq!(retried, id);
    assert_eq!(params["remix"]["origin"], origin);
    assert_eq!(library.origin(&id), origin);
}

#[test]
fn older_remixes_are_completed_while_every_source_still_exists() {
    let library = Library::new();
    let origin = library.flash("source");
    for (id, source) in [("first", "source"), ("second", "first")] {
        library.song(
            id,
            Some("acestep_cpp"),
            &json!({"remix": {"mode": "extend", "source_song_id": source}}),
            &json!({}),
        );
    }
    assert_eq!(library.origin("second"), origin);
    let built_on_older = library.remix("cover", "second");
    library.delete("source");
    assert_eq!(library.origin("second"), Value::Null);
    assert_eq!(library.origin(&built_on_older), origin);
}

#[test]
fn songs_without_a_model_of_their_own_and_ace_step_sources_add_nothing() {
    let library = Library::new();
    library.song("imported", None, &json!({}), &json!({}));
    library.song("older-ace", Some("acestep_cpp"), &json!({}), &json!({}));
    library.song(
        "ace",
        Some("acestep_cpp"),
        &json!({"model_selection": ace_selection()}),
        &json!({"output_usage": {"text": "ACE terms"}}),
    );
    for source in ["imported", "older-ace", "ace"] {
        assert_eq!(library.origin(source), Value::Null, "{source}");
        let id = library.remix("extend", source);
        assert_eq!(library.origin(&id), Value::Null, "{source}");
    }
}

#[test]
fn an_origin_made_up_by_a_client_is_ignored() {
    let library = Library::new();
    let origin = library.flash("source");
    library.song("imported", None, &json!({}), &json!({}));
    let recording = library.upload();
    let request = |remix: Value, recording: Option<&str>| {
        library.queue(&json!({
            "model_selection": ace_selection(), "prompt": "Funk",
            "remix": remix, "reference_audio": recording,
        }))
    };
    let invented = json!({"engine": "yue2"});
    let id = request(
        json!({"mode": "cover", "source_song_id": "source", "origin": invented}),
        None,
    );
    assert_eq!(library.origin(&id), origin);
    for (remix, recording) in [
        (
            json!({"mode": "cover", "source_song_id": "imported", "origin": invented}),
            None,
        ),
        (
            json!({"mode": "cover", "origin": invented}),
            Some(recording.as_str()),
        ),
        (
            json!({"mode": "cover", "origin": ["damaged"]}),
            Some(recording.as_str()),
        ),
        // The named source never produced this recording.
        (
            json!({"mode": "cover", "source_song_id": "source", "origin": invented}),
            Some(recording.as_str()),
        ),
    ] {
        let id = request(remix.clone(), recording);
        assert_eq!(library.origin(&id), Value::Null, "{remix}");
    }
}

#[test]
fn the_model_of_another_song_that_used_a_recording_is_not_its_origin() {
    let library = Library::new();
    let recording = library.upload();
    let params = json!({"model_selection": {"provider": "mulacover", "synthesis": "mulacover-noncommercial"},
        "reference_audio": recording});
    library.song("cover", Some("mulacover"), &params, &json!({}));
    let id = library.queue(&json!({
        "model_selection": ace_selection(), "prompt": "Funk",
        "remix": {"mode": "cover"}, "reference_audio": recording,
    }));
    assert_eq!(library.origin(&id), Value::Null);
}

#[test]
fn damaged_sources_yield_no_origin_and_do_not_block_their_remixes() {
    let library = Library::new();
    let remix = json!({"remix": {"mode": "cover", "source_song_id": "source"}});
    library.song("remix", Some("acestep_cpp"), &remix, &json!({}));
    let origin = library.flash("source");
    let damage = |column: &str, value: &str| {
        let update = format!("UPDATE main.songs SET {column}=?1 WHERE id='source'");
        library.db.lock().execute(&update, [value]).unwrap();
    };
    let without_terms =
        json!({"engine": origin["engine"], "model_selection": origin["model_selection"]});
    for meta in [
        "{broken",
        "[]",
        "\"text\"",
        "7",
        "null",
        r#"{"output_usage":[]}"#,
        r#"{"output_usage":"text"}"#,
        r#"{"output_usage":{"text":7,"source_urls":"text"}}"#,
    ] {
        damage("result_meta", meta);
        assert_eq!(library.origin("remix"), without_terms, "{meta}");
    }
    library
        .db
        .lock()
        .execute("UPDATE main.songs SET engine=NULL", [])
        .unwrap();
    for params in [
        "{broken",
        "[]",
        "\"text\"",
        "7",
        r#"{"model_selection":[]}"#,
        r#"{"remix":"text"}"#,
        r#"{"remix":{"origin":[]}}"#,
        r#"{"remix":{"source_song_id":{"id":7}}}"#,
    ] {
        damage("params", params);
        assert_eq!(library.origin("remix"), Value::Null, "{params}");
    }
    // Looking up a recording passes every song, including damaged ones.
    damage("params", "{broken");
    let id = library.queue(&json!({
        "model_selection": ace_selection(), "prompt": "Funk",
        "remix": {"mode": "cover"}, "reference_audio": library.upload(),
    }));
    assert_eq!(library.origin(&id), Value::Null);
}

#[test]
fn sources_that_refer_to_each_other_do_not_block_the_library() {
    let library = Library::new();
    for (id, source) in [("a", "b"), ("b", "a")] {
        let params = json!({"remix": {"mode": "cover", "source_song_id": source}});
        library.song(id, Some("acestep_cpp"), &params, &json!({}));
    }
    assert_eq!(library.origin("a"), Value::Null);
}
