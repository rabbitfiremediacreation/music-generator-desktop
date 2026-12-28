//! Follow songs against a synthetic service. No model, license acceptance or network is involved.
use super::*;
use crate::runtime::{OperationKind, Runtime};
use axum::{
    extract::{Path as Segment, Query, Request, State},
    http::StatusCode,
    middleware::{from_fn_with_state, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

const SECONDS: u64 = 2;

struct FakeSession {
    status: &'static str,
    progress: Value,
    seed: i64,
    events: Vec<Value>,
    /// States the next polls move through.
    script: Vec<(&'static str, Vec<Value>)>,
}

/// What is wrong with the service once a session exists.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Trouble {
    #[default]
    None,
    /// Goes on computing after a stop, as the publisher's service does during a whole song.
    Computes,
    /// Answers every request for a session with an error.
    Fails,
    /// Answers no request for a session. Only the tests with a service process use it.
    #[cfg_attr(not(unix), allow(dead_code))]
    Hangs,
}

#[derive(Default)]
struct Fake {
    sessions: HashMap<String, FakeSession>,
    created: Vec<Value>,
    script: Vec<(&'static str, Vec<Value>)>,
    /// Accept the request but drop the answer, as a connection loss would.
    lose_answer: bool,
    /// Why the service refuses a retake.
    refusal: Option<&'static str>,
    /// Knows no way to render a song again.
    outdated: bool,
    actions: Vec<String>,
    trouble: Trouble,
}

type Shared = Arc<Mutex<Fake>>;

fn audio(seq: u64, end: u64) -> Value {
    json!({"seq": seq, "event": "audio", "start": 0, "end": end, "sample_rate": 48000})
}

pub(in crate::flash) fn wav(frames: u64) -> Vec<u8> {
    let data = frames as u32 * 4;
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + data).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    for value in [1u16, 2] {
        wav.extend(value.to_le_bytes());
    }
    wav.extend(48_000u32.to_le_bytes());
    wav.extend(192_000u32.to_le_bytes());
    for value in [4u16, 16] {
        wav.extend(value.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend(data.to_le_bytes());
    wav.resize(44 + data as usize, 0);
    wav
}

fn add_session(fake: &mut Fake, seed: i64) -> String {
    let id = format!("{:032x}", fake.sessions.len() + 1);
    let script = fake.script.clone();
    fake.sessions.insert(
        id.clone(),
        FakeSession {
            status: "running",
            progress: Value::Null,
            seed,
            events: Vec::new(),
            script,
        },
    );
    id
}

async fn answer(State(fake): State<Shared>, request: Request, next: Next) -> Response {
    let trouble = fake.lock().unwrap().trouble;
    match trouble {
        Trouble::None | Trouble::Computes => next.run(request).await,
        Trouble::Fails => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        Trouble::Hangs => std::future::pending().await,
    }
}

async fn create(State(fake): State<Shared>, Json(body): Json<Value>) -> Response {
    let mut fake = fake.lock().unwrap();
    let id = add_session(&mut fake, body["seed"].as_i64().unwrap());
    fake.created.push(body);
    if fake.lose_answer {
        // An incomplete body is what a client sees when the connection breaks.
        return (StatusCode::OK, "{\"id\":").into_response();
    }
    Json(json!({"id": id, "status": "running"})).into_response()
}

async fn events(
    State(fake): State<Shared>,
    Segment(id): Segment<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let since: u64 = query["since"].parse().unwrap();
    let mut fake = fake.lock().unwrap();
    let session = fake.sessions.get_mut(&id).unwrap();
    if !session.script.is_empty() {
        let (status, events) = session.script.remove(0);
        session.status = status;
        let (progress, events): (Vec<_>, Vec<_>) = events
            .into_iter()
            .partition(|event| event["stage"].is_string());
        session.progress = progress.into_iter().next().unwrap_or_default();
        session.events.extend(events);
    }
    let page: Vec<_> = session
        .events
        .iter()
        .filter(|event| event["seq"].as_u64().unwrap() > since)
        .take(256)
        .cloned()
        .collect();
    Json(json!({"events": page, "status": session.status, "progress": session.progress}))
}

async fn session(State(fake): State<Shared>, Segment(id): Segment<String>) -> Response {
    match fake.lock().unwrap().sessions.get(&id) {
        Some(session) => Json(json!({"id": id, "status": session.status})).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn control(
    State(fake): State<Shared>,
    Segment((id, action)): Segment<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    let mut fake = fake.lock().unwrap();
    if action == "retake" {
        if let Some(reason) = fake.refusal {
            return (StatusCode::BAD_REQUEST, Json(json!({"error": reason}))).into_response();
        }
        let take = add_session(&mut fake, body["seed"].as_i64().unwrap());
        fake.created.push(body);
        return Json(json!({"id": take, "status": "queued"})).into_response();
    }
    if action == "rerender" {
        if fake.outdated {
            return StatusCode::NOT_FOUND.into_response();
        }
        let again = add_session(&mut fake, 7);
        fake.created.push(body);
        return Json(json!({"id": again, "status": "queued"})).into_response();
    }
    let computes = fake.trouble == Trouble::Computes;
    let session = fake.sessions.get_mut(&id).unwrap();
    match action.as_str() {
        "stop" if computes => session.status = "pausing",
        "stop" => {
            session.status = "stopped";
            session.script.clear();
        }
        "resume" => session.status = "running",
        _ => {}
    }
    fake.actions.push(action);
    Json(json!({"id": id, "status": "running"})).into_response()
}

async fn delete(State(fake): State<Shared>, Json(body): Json<Value>) -> Json<Value> {
    let mut fake = fake.lock().unwrap();
    fake.sessions.remove(body["id"].as_str().unwrap());
    fake.actions.push("delete".into());
    Json(json!({}))
}

async fn list(State(fake): State<Shared>) -> Json<Value> {
    let fake = fake.lock().unwrap();
    let sessions: Vec<_> = fake
        .sessions
        .iter()
        .map(|(id, session)| json!({"id": id, "seed": session.seed, "status": session.status}))
        .collect();
    Json(json!({"sessions": sessions, "more": false}))
}

struct Setup {
    _data: tempfile::TempDir,
    db: Database,
    flash: Flash,
    fake: Shared,
    client: Client,
    operation: Operation,
    runtime: Arc<Runtime>,
    params: Value,
}

impl Setup {
    async fn new(script: Vec<(&'static str, Vec<Value>)>) -> Self {
        let fake = Shared::default();
        fake.lock().unwrap().script = script;
        let router = Router::new()
            .route("/api/sessions/{id}", get(session))
            .route("/api/sessions/{id}/events", get(events))
            .route("/api/sessions/{id}/wav", get(|| async { wav(SECONDS * 48_000) }))
            .route("/api/sessions/{id}/{action}", post(control))
            .route("/api/library", post(delete))
            .route_layer(from_fn_with_state(fake.clone(), answer))
            .route("/api/sessions", get(list).post(create))
            .route(
                "/api/info",
                get(|| async {
                    Json(json!({"readiness": "ready", "lm_backend": "mlx", "flash_precision": "4-bit",
                        "dit_precision": "8-bit", "low_vram": true}))
                }),
            )
            .with_state(fake.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        let data = tempfile::tempdir().unwrap();
        let runtime = Arc::new(Runtime::default());
        let operation = runtime.begin(OperationKind::Generation).await.unwrap();
        operation.start_song("song");
        Self {
            db: Database::open(data.path()).unwrap(),
            _data: data,
            flash: Flash::default(),
            fake,
            client: Client::new(port).unwrap(),
            operation,
            runtime,
            params: json!({
                "model_input": "Warm jazz", "lyrics": "[Verse]\nHallo Öl", "instrumental": false,
                "seed": 7, "duration": 30.0, "inference_steps": 16, "cfg_scale": 1.0
            }),
        }
    }

    fn run(&self) -> Run<'_> {
        Run {
            flash: &self.flash,
            db: &self.db,
            operation: &self.operation,
            jobs: Jobs::new(&Layout::new(&self.db.root)),
            client: self.client.clone(),
            launch: Launch::new(
                &Layout::new(&self.db.root),
                &self.db.root.join("models"),
                "ace-music-flash-mlx-4bit",
            )
            .unwrap(),
            song: "song".into(),
            params: &self.params,
            timeout: Duration::from_secs(30),
            stop_timeout: Duration::from_secs(5),
        }
    }

    fn native_run(&self) -> Run<'_> {
        let variant = "ace-music-flash-native-4bit";
        Run {
            launch: Launch::native(Path::new("/p"), "1", Path::new("/m"), variant).unwrap(),
            ..self.run()
        }
    }

    fn created(&self) -> usize {
        self.fake.lock().unwrap().created.len()
    }

    fn actions(&self) -> Vec<String> {
        self.fake.lock().unwrap().actions.clone()
    }
}

fn finished_script() -> Vec<(&'static str, Vec<Value>)> {
    let frames = SECONDS * 48_000;
    vec![
        ("queued", vec![]),
        (
            "running",
            vec![
                json!({"seq": 1, "event": "metadata", "metadata": {"duration": 2, "bpm": 90}}),
                json!({"seq": 2, "event": "abc_final", "text": "K:C\nCDEF|"}),
                audio(3, 48_000),
            ],
        ),
        ("complete", vec![audio(4, frames)]),
    ]
}

#[tokio::test]
async fn a_song_is_requested_once_and_exported_with_its_facts() {
    let setup = Setup::new(finished_script()).await;
    let reports = Mutex::new(Vec::new());
    let (audio, extension, meta) = setup
        .run()
        .execute(|progress| reports.lock().unwrap().push(progress))
        .await
        .unwrap();
    assert_eq!((audio.len(), extension.as_str()), (44 + 384_000, "wav"));
    assert_eq!(meta["duration"], 2.0);
    assert_eq!(meta["seed"], 7);
    assert_eq!(meta["flash"]["score"], "K:C\nCDEF|");
    assert_eq!(meta["flash"]["plan"]["bpm"], 90);
    assert_eq!(meta["flash"]["draft"], false);
    assert_eq!(meta["flash"]["dit_precision"], "8-bit");
    assert_eq!(meta["flash"]["low_vram"], true);
    assert_eq!(meta["flash"]["streaming"], true);
    assert_eq!(meta["flash"]["model_revision"], release::MODEL_REVISION);
    assert_eq!(setup.created(), 1);
    let reports = reports.into_inner().unwrap();
    assert_eq!(reports[0].phase, "planning");
    assert_eq!(reports[0].total_steps, None);
    assert_eq!(
        (reports[1].step, reports[1].total_steps),
        (Some(1), Some(2))
    );

    let request = setup.fake.lock().unwrap().created[0].clone();
    assert_eq!(request["caption"], "Warm jazz");
    assert_eq!(request["lyrics"], "[Verse]\nHallo Öl");
    assert_eq!(request["duration"], 30.0);
    assert!(request.get("abc").is_none());
}

/// Both services count the music. Only the native one counts the steps of a whole song.
#[tokio::test]
async fn a_song_in_one_pass_reports_its_stages_until_the_audio_is_there() {
    let stage = |name: &str, current: u32, total: u32| json!({"stage": name, "current": current, "total": total});
    let mut setup = Setup::new(vec![
        ("running", vec![]),
        ("running", vec![stage("music", 20, 50)]),
        ("running", vec![stage("music", 50, 50)]),
        ("running", vec![stage("dit", 3, 100)]),
        ("running", vec![stage("dit", 100, 100)]),
        ("complete", vec![audio(1, SECONDS * 48_000)]),
    ])
    .await;
    setup.params["flash"] = json!({"streaming": false});
    let reports = Mutex::new(Vec::new());
    let (_, _, meta) = setup
        .run()
        .execute(|progress| {
            let Progress {
                phase,
                step,
                total_steps,
                ..
            } = progress;
            reports.lock().unwrap().push((phase, step, total_steps));
        })
        .await
        .unwrap();
    assert_eq!(
        reports.into_inner().unwrap(),
        [
            ("planning", None, None),
            ("lm", Some(20), Some(50)),
            ("dit", None, None),
            ("dit", Some(3), Some(100)),
            ("vae", None, None),
        ]
    );
    assert_eq!(setup.fake.lock().unwrap().created[0]["streaming"], false);
    assert_eq!(meta["flash"]["streaming"], false);
}

#[tokio::test]
async fn a_restart_takes_over_the_finished_session_instead_of_generating_again() {
    let setup = Setup::new(finished_script()).await;
    setup.run().execute(|_| {}).await.unwrap();
    setup.run().execute(|_| {}).await.unwrap();
    assert_eq!(setup.created(), 1);
}

#[tokio::test]
async fn a_lost_answer_is_looked_up_and_never_sent_twice() {
    let setup = Setup::new(finished_script()).await;
    // An older session with the same seed must not be mistaken for this request.
    let older = add_session(&mut setup.fake.lock().unwrap(), 7);
    setup.fake.lock().unwrap().lose_answer = true;
    let (_, _, meta) = setup.run().execute(|_| {}).await.unwrap();
    assert_ne!(meta["flash"]["session_id"], older);
    assert_eq!(setup.created(), 1);
}

/// The song itself may be gone from the library by then, but its session stays in the service.
#[tokio::test]
async fn a_lost_request_never_takes_the_session_of_another_song() {
    let setup = Setup::new(finished_script()).await;
    let lost = Job::default();
    setup.run().jobs.put("song", &lost).unwrap();
    let mut other = setup.run();
    other.song = "other".into();
    let (_, _, theirs) = other.execute(|_| {}).await.unwrap();
    other.jobs.remove("other");
    let (_, _, own) = setup.run().execute(|_| {}).await.unwrap();
    assert_ne!(own["flash"]["session_id"], theirs["flash"]["session_id"]);
    assert_eq!(setup.created(), 2);
}

#[tokio::test]
async fn a_lost_request_is_still_found_after_another_song() {
    let setup = Setup::new(finished_script()).await;
    setup.run().jobs.put("song", &Job::default()).unwrap();
    let mut other = setup.run();
    other.song = "other".into();
    other.execute(|_| {}).await.unwrap();
    let late = add_session(&mut setup.fake.lock().unwrap(), 7);
    let (_, _, own) = setup.run().execute(|_| {}).await.unwrap();
    assert_eq!(own["flash"]["session_id"], late);
    assert_eq!(setup.created(), 1);
}

#[tokio::test]
async fn a_paused_session_resumes_after_a_restart() {
    let setup = Setup::new(vec![]).await;
    let id = add_session(&mut setup.fake.lock().unwrap(), 7);
    {
        let mut fake = setup.fake.lock().unwrap();
        let session = fake.sessions.get_mut(&id).unwrap();
        session.status = "paused";
        session.script = finished_script();
    }
    setup.run().jobs.confirm("song", &id).unwrap();
    setup.run().execute(|_| {}).await.unwrap();
    assert_eq!(setup.created(), 0);
    assert_eq!(setup.actions(), ["resume"]);
}

#[tokio::test]
async fn cancelling_removes_the_session_but_closing_the_app_keeps_it() {
    let waiting = || vec![("running", vec![audio(1, 48_000)])];
    let setup = Setup::new(waiting()).await;
    setup.operation.cancellation().cancel();
    let result = setup.run().execute(|_| {}).await;
    assert!(matches!(result, Err(Error::Cancelled)));
    assert_eq!(setup.actions(), ["stop", "delete"]);
    assert_eq!(setup.run().jobs.get("song"), None);

    let setup = Setup::new(waiting()).await;
    setup.runtime.shutdown();
    let result = setup.run().execute(|_| {}).await;
    assert!(matches!(result, Err(Error::Cancelled)));
    assert!(setup.actions().is_empty());
    assert!(setup.run().jobs.get("song").unwrap().session.is_some());
}

/// Cancel a song while its events are requested and the service is in `trouble`. The wait before
/// is longer than the pause between two requests, so that one is under way.
#[cfg(unix)]
async fn cancelled_in(trouble: Trouble, stop_timeout: Duration) -> Setup {
    let setup = Setup::new(vec![("running", vec![])]).await;
    setup.flash.service.occupy(Path::new("/service"));
    let run = Run {
        stop_timeout,
        ..setup.run()
    };
    let cancel = async {
        while setup.flash.live.status().is_none() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        setup.fake.lock().unwrap().trouble = trouble;
        tokio::time::sleep(POLL * 2).await;
        setup.operation.cancellation().cancel();
    };
    let cancelled = async { tokio::join!(run.execute(|_| {}), cancel).0 };
    let result = tokio::time::timeout(Duration::from_secs(10), cancelled).await;
    let result = result.unwrap_or_else(|_| panic!("{trouble:?} keeps the app waiting"));
    assert_eq!(
        matches!(result, Err(Error::Cancelled)),
        trouble != Trouble::Fails
    );
    assert_eq!(run.jobs.get("song"), None);
    setup
}

#[cfg(unix)]
#[tokio::test]
async fn a_service_ends_unless_it_confirms_that_a_cancelled_song_stopped() {
    for trouble in [Trouble::Computes, Trouble::Fails, Trouble::Hangs] {
        let setup = cancelled_in(trouble, Duration::from_millis(500)).await;
        assert!(!setup.flash.service.is_running(), "{trouble:?}");
        assert!(!setup.actions().contains(&"delete".into()), "{trouble:?}");
    }
    let setup = cancelled_in(Trouble::None, Duration::from_secs(5)).await;
    assert!(setup.flash.service.is_running());
    assert_eq!(setup.actions(), ["stop", "delete"]);
}

#[tokio::test]
async fn a_service_that_is_gone_is_not_waited_for() {
    let setup = Setup::new(vec![]).await;
    setup.fake.lock().unwrap().trouble = Trouble::Fails;
    let run = setup.run();
    let ended = tokio::time::timeout(Duration::from_secs(2), run.discard("session")).await;
    assert!(ended.is_ok());
}

#[tokio::test]
async fn the_engine_receives_the_settings_of_a_rendition() {
    let mut setup = Setup::new(finished_script()).await;
    setup.params["flash"] = json!({"redo": 32, "streaming": false});
    let (_, _, meta) = setup.run().execute(|_| {}).await.unwrap();
    let sent = setup.fake.lock().unwrap().created[0].clone();
    assert_eq!(
        (&sent["redo"], &sent["streaming"]),
        (&json!(32), &json!(false))
    );
    assert_eq!(meta["flash"]["streaming"], false);
}

#[tokio::test]
async fn stop_and_keep_exports_a_marked_draft() {
    let frames = SECONDS * 48_000;
    let setup = Setup::new(vec![("running", vec![audio(1, frames)])]).await;
    let run = setup.run();
    let stop = async {
        while setup
            .flash
            .live
            .status()
            .is_none_or(|live| live.frames == 0)
        {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let keep = super::super::live::Control::StopAndKeep;
        setup
            .flash
            .live
            .control("another song", keep)
            .await
            .unwrap_err();
        setup.flash.live.control("song", keep).await.unwrap();
    };
    let (result, ()) = tokio::join!(run.execute(|_| {}), stop);
    assert_eq!(result.unwrap().2["flash"]["draft"], true);
    assert_eq!(setup.actions(), ["stop"]);
}

#[tokio::test]
async fn an_extension_sends_its_length_and_text_and_a_retake_does_not() {
    use super::super::{retake::tests::store, service::Engine};
    for (extend, expected) in [
        (
            true,
            json!({"seconds": 50.0, "seed": 7, "extend": {"duration": 90.0, "lyrics": "[Verse]\nHallo Öl"}}),
        ),
        (false, json!({"seconds": 50.0, "seed": 7})),
    ] {
        let mut setup = Setup::new(finished_script()).await;
        store(&setup.db, "source", Engine::Native);
        setup.params["duration"] = 90.0.into();
        setup.params["flash"] =
            json!({"retake": {"song_id": "source", "seconds": 50.0, "extend": extend}});
        // The publisher's service never continues a song of the native engine.
        let refused = setup.run().execute(|_| {}).await.unwrap_err();
        assert_eq!(refused.to_string(), "flash_retake_unavailable");
        let (_, _, meta) = setup.native_run().execute(|_| {}).await.unwrap();
        assert_eq!(setup.fake.lock().unwrap().created, [expected]);
        assert_eq!(meta["flash"]["retake"]["song_id"], "source");
    }
}

/// The engine gets the kept music instead of a request that writes it anew.
#[tokio::test]
async fn another_quality_renders_the_kept_music_and_names_it() {
    use super::super::{music::tests::save, service::Engine};
    let mut setup = Setup::new(finished_script()).await;
    setup.params["inference_steps"] = 32.into();
    setup.params["flash"] = json!({"streaming": false});
    setup.params[RERENDERED] = json!("source");
    // The first session of the synthetic service.
    save(
        &setup.db,
        Engine::Native,
        &format!("{:032x}", 1),
        &[4, 8, 15],
    );
    save(&setup.db, Engine::Native, "source", &[4, 8, 15]);
    let (_, _, meta) = setup.native_run().execute(|_| {}).await.unwrap();
    assert_eq!(setup.fake.lock().unwrap().created, [json!({"steps": 32})]);
    let layout = Layout::new(&setup.db.root);
    let source = music::fingerprint(Engine::Native, &layout, "source").unwrap();
    assert_eq!(meta["flash"]["music"], source);
    assert_eq!(meta["flash"]["streaming"], false);
}

#[tokio::test]
async fn an_engine_that_cannot_render_kept_music_asks_for_its_update() {
    let mut setup = Setup::new(finished_script()).await;
    setup.params[RERENDERED] = json!("source");
    setup.fake.lock().unwrap().outdated = true;
    let refused = setup.native_run().execute(|_| {}).await.unwrap_err();
    assert_eq!(refused.to_string(), "flash_engine_outdated");
    assert_eq!(setup.created(), 0);
}

/// The source keeps a description of 1,000 characters that this request does not mention.
#[tokio::test]
async fn an_extension_whose_text_the_engine_finds_too_long_says_so() {
    use super::super::{retake::tests::store, service::Engine};
    let mut setup = Setup::new(finished_script()).await;
    store(&setup.db, "source", Engine::Native);
    setup.params["duration"] = 90.0.into();
    setup.params["lyrics"] = "x".repeat(3500).into();
    setup.params["flash"] =
        json!({"retake": {"song_id": "source", "seconds": 50.0, "extend": true}});
    let request: crate::types::GenerateRequest =
        serde_json::from_value(setup.params.clone()).unwrap();
    crate::flash::validate_text(&request, "Warm jazz").unwrap();
    setup.fake.lock().unwrap().refusal =
        Some("The description and lyrics must fit 4096 characters with their headings");
    let refused = setup.native_run().execute(|_| {}).await.unwrap_err();
    assert_eq!(refused.to_string(), "flash_text_too_long");
    assert_eq!(setup.created(), 0);
}

#[tokio::test]
async fn failures_name_the_reason_and_memory_errors_are_recognised() {
    for (reason, expected) in [
        (
            "CUDA out of memory. Tried to allocate",
            "flash_out_of_memory",
        ),
        (
            "[malloc] Unable to allocate 40000000000 bytes.",
            "flash_out_of_memory",
        ),
        (
            "[metal::malloc] Resource limit (499000) exceeded.",
            "ACE Music v1 Flash: [metal::malloc] Resource limit (499000) exceeded.",
        ),
        ("bad plan", "ACE Music v1 Flash: bad plan"),
        (
            "The model wrote no new music past the old end",
            "flash_no_new_music",
        ),
    ] {
        let error = json!({"seq": 1, "event": "error", "message": reason});
        let setup = Setup::new(vec![("failed", vec![error])]).await;
        let result = setup.run().execute(|_| {}).await;
        assert_eq!(result.unwrap_err().to_string(), expected);
    }
}

#[tokio::test]
async fn audio_shorter_than_the_confirmed_length_is_rejected() {
    let setup = Setup::new(vec![("complete", vec![audio(1, 480_000)])]).await;
    let result = setup.run().execute(|_| {}).await;
    assert_eq!(result.unwrap_err().to_string(), "flash_audio_invalid");
}

#[test]
fn repeated_and_late_events_change_nothing() {
    let mut track = Track::default();
    for event in [
        audio(5, 96_000),
        audio(5, 10),
        audio(4, 10),
        audio(6, 48_000),
    ] {
        track.apply(serde_json::from_value(event).unwrap());
    }
    assert_eq!((track.cursor, track.frames), (6, 96_000));
}

#[test]
fn pages_are_read_until_the_stream_is_drained() {
    let page = |count: u64| -> super::super::api::Events {
        let events: Vec<_> = (1..=count).map(|seq| audio(seq, seq)).collect();
        serde_json::from_value(json!({"events": events, "status": "complete"})).unwrap()
    };
    assert!(page(256).is_full());
    assert!(!page(255).is_full());
}

#[test]
fn options_reach_the_documented_request_fields() {
    let request = create_request(&json!({
        "model_input": "Piano", "lyrics": "[Instrumental]", "instrumental": true, "seed": 1,
        "duration": 120.0, "inference_steps": 8, "cfg_scale": 2.0,
        "flash": {"auto_duration": true, "compose": true, "bpm": 90.0, "keyscale": " ",
                  "language": "de", "score_semitones": 3}
    }))
    .unwrap();
    assert_eq!(request.lyrics, "");
    assert_eq!(
        (request.duration, request.max_duration),
        (None, Some(120.0))
    );
    assert_eq!((request.steps, request.cfg_scale), (8, 2.0));
    assert_eq!((request.abc, request.bpm), (Some(true), Some(90.0)));
    assert_eq!((request.keyscale, request.score_semitones), (None, None));

    let request = create_request(&json!({
        "caption": "Piano", "seed": 1, "duration": 10.0,
        "flash": {"compose": true, "score": "K:C\nCDEF|", "score_semitones": 3}
    }))
    .unwrap();
    assert_eq!((request.abc, request.score_semitones), (None, Some(3)));
    assert_eq!(request.duration, Some(10.0));
}

#[test]
fn model_settings_are_sent_only_when_they_were_chosen() {
    let body = |flash: Value| {
        let params = json!({"caption": "Piano", "seed": 1, "duration": 10.0, "flash": flash});
        serde_json::to_value(create_request(&params).unwrap()).unwrap()
    };
    assert_eq!(
        body(Value::Null),
        json!({"caption": "Piano", "lyrics": "", "seed": 1, "duration": 10.0, "steps": 16, "cfg_scale": 1.0})
    );
    let settings = json!({
        "score": "K:C\nCDEF|", "score_octaves": 1,
        "plan_caption": "warm jazz", "plan_caption_prompt": true,
        "sampling": {"abc": {"temperature": 0.5}, "music": {"top_k": 50, "window": 0}},
        "sampler": "ab3", "redo": 32, "streaming": false
    });
    let sent = body(settings.clone());
    for (name, value) in settings.as_object().unwrap() {
        assert_eq!(&sent[name], value, "{name}");
    }
    let without_effect = body(json!({"score_octaves": 1, "plan_caption": "  "}));
    assert_eq!(without_effect, body(Value::Null));
}
