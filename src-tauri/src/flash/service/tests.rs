use super::*;
use axum::{routing::get, Json, Router};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

/// Answer like a service on `port` and count every request beyond the two identity checks.
async fn impostor(identity: Value, config: Value) -> (u16, Arc<AtomicUsize>) {
    let other = Arc::new(AtomicUsize::new(0));
    let counter = other.clone();
    let router = Router::new()
        .route("/api/identity", get(move || async move { Json(identity) }))
        .route(
            "/api/service/config",
            get(move || async move { Json(config) }),
        )
        .fallback(move || async move {
            counter.fetch_add(1, Ordering::SeqCst);
            "unexpected"
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (port, other)
}

fn launch(data: &Path) -> (Layout, Launch) {
    let layout = Layout::new(data);
    let launch = Launch::new(&layout, &data.join("models"), "ace-music-flash-mlx-4bit").unwrap();
    (layout, launch)
}

#[test]
fn the_service_is_started_with_explicit_app_owned_paths() {
    let (layout, launch) = launch(Path::new("/data"));
    let arguments = launch.arguments(&layout.sessions(), 24_000);
    for pair in [["--port", "24000"], ["--model", "flash"], ["--bits", "4"]] {
        assert!(
            arguments.windows(2).any(|window| window == pair),
            "{pair:?}"
        );
    }
    assert!(!arguments.iter().any(|argument| argument == "--host"));
    assert!(Launch::new(&layout, Path::new("/m"), "ace-music-flash-unknown").is_err());
}

/// A helper that lives until its control pipe closes, like the real supervisor.
#[cfg(unix)]
fn helper(script: &str) -> OwnedProcess {
    let child = std::process::Command::new("/bin/sh")
        .args(["-c", script])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    OwnedProcess::from_child(child)
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn foreign_services_receive_no_user_data_and_keep_running() {
    let data = tempfile::tempdir().unwrap();
    let (layout, launch) = launch(data.path());
    for (service, out, script) in [
        ("another", json!(layout.sessions()), "read line"),
        ("acemusic", json!("/somewhere/else"), "read line"),
        // Even matching paths are not enough when the started process has ended.
        ("acemusic", json!(layout.sessions()), "exit 0"),
    ] {
        let (port, other) = impostor(
            json!({"service": service, "version": release::VERSION}),
            json!({"out": out, "models": launch.models}),
        )
        .await;
        let mut process = helper(script);
        while script == "exit 0" && process.alive().unwrap() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let client = Client::new(port).unwrap();
        let mut running = Running {
            launch: launch.clone(),
            process,
            client: client.clone(),
            port,
            verified: false,
        };
        assert_eq!(running.verify(&layout).await.unwrap(), Ownership::Foreign);
        drop(running);
        assert_eq!(other.load(Ordering::SeqCst), 0);
        assert_eq!(client.identity().await.unwrap().service, service);
    }
}

/// Contract test against the official v0.3.2 program with its own synthetic model fixture.
///
/// Set `FLASH_CONTRACT_PROGRAM` to a script that runs `acemusic "$@"` with the fixture, and
/// `MUSIC_ENGINE_QA_SUPERVISOR` to a built app binary. See docs/ace-music-flash.md.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the official service program and its model fixture"]
async fn official_service_contract() {
    let program = std::env::var("FLASH_CONTRACT_PROGRAM").expect("FLASH_CONTRACT_PROGRAM");
    let data = tempfile::tempdir().unwrap();
    let (layout, mut launch) = launch(data.path());
    launch.program = program.into();
    launch.precision.clear();
    std::fs::create_dir_all(&launch.models).unwrap();
    let cancel = CancellationToken::new();
    let service = Service::default();
    let client = service.start(&layout, &launch, &cancel).await.unwrap();
    let port = service.running.lock().unwrap().as_ref().unwrap().port;
    assert!(
        TcpStream::connect_timeout(&lan_address(port), Duration::from_secs(1)).is_err(),
        "the service must listen on loopback only"
    );

    let request = crate::flash::api::Create {
        caption: "contract".into(),
        lyrics: "[Verse]\nla".into(),
        seed: 3,
        steps: 16,
        cfg_scale: 1.0,
        duration: Some(4.0),
        max_duration: None,
        abc: None,
        score: None,
        score_semitones: None,
        bpm: Some(90.0),
        keyscale: Some("A minor".into()),
        timesignature: Some("4".into()),
        language: Some("en".into()),
    };
    let session = client.create(&request).await.unwrap();
    let (mut cursor, mut frames) = (0, 0);
    let status = loop {
        let page = client.events(&session.id, cursor).await.unwrap();
        for event in page.events {
            assert!(event.seq > cursor);
            cursor = event.seq;
            if let crate::flash::api::EventKind::Audio { end } = event.kind {
                frames = end;
            }
        }
        if matches!(page.status, crate::flash::api::Status::Complete) {
            break page.status;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(status, crate::flash::api::Status::Complete);
    assert_eq!(client.pcm(&session.id, 0, 100).await.unwrap().len(), 800);
    let wav = client.wav(&session.id).await.unwrap();
    let seconds = crate::audio_facts::duration(&wav).unwrap();
    assert!((seconds - frames as f64 / 48_000.0).abs() < 0.5);
    let retake = client.retake(&session.id, 2.0, 9).await.unwrap();
    assert_ne!(retake.id, session.id);
    let seeds: Vec<_> = client.recent().await.unwrap();
    assert!(seeds.iter().any(|listed| listed.seed == Some(9)));
    client.delete(&session.id).await.unwrap();
    assert!(client.session(&session.id).await.unwrap().is_none());

    let started = Instant::now();
    service.stop();
    assert!(started.elapsed() < SHUTDOWN_TIMEOUT);
    assert!(client.identity().await.is_err());
}

/// The address other devices would use, or a closed loopback port when there is no network.
fn lan_address(port: u16) -> SocketAddr {
    let probe = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    let local = probe
        .connect("192.0.2.1:9")
        .and_then(|()| probe.local_addr());
    match local {
        Ok(address) if !address.ip().is_loopback() => SocketAddr::new(address.ip(), port),
        _ => SocketAddr::from((Ipv4Addr::LOCALHOST, 1)),
    }
}

fn native_profiles() -> Vec<crate::catalog::ProviderProfile> {
    let profiles = crate::catalog::catalog().profiles;
    let native = |profile: &crate::catalog::ProviderProfile| {
        profile.selection.provider == super::super::PROVIDER && !profile.capabilities.flash_service
    };
    profiles.into_iter().filter(native).collect()
}

#[test]
fn native_variants_are_experimental_and_use_only_official_files() {
    let source = crate::catalog::catalog();
    let profiles = native_profiles();
    assert_eq!(profiles.len(), 2);
    for profile in profiles {
        let variant = &profile.selection.synthesis;
        assert!(profile.experimental && profile.runtime_note.is_some());
        let launch = Launch::native(Path::new("/p"), "1", Path::new("/m"), variant).unwrap();
        let bits = &launch.precision[1];
        assert!(variant.ends_with(&format!("{bits}bit")));
        let service = format!("ace-music-flash-mlx-{bits}bit");
        let official = source
            .profiles
            .iter()
            .find(|profile| profile.selection.synthesis == service)
            .unwrap();
        assert_eq!(profile.files, official.files);
        assert!(profile.platforms.iter().all(|target| target.os == "macos"));
    }
    assert!(Launch::native(
        Path::new("/p"),
        "1",
        Path::new("/m"),
        "ace-music-flash-mlx-4bit"
    )
    .is_err());
}

#[test]
fn the_native_engine_is_started_as_a_service_with_its_own_songs() {
    let layout = Layout::new(Path::new("/data"));
    let variant = "ace-music-flash-native-8bit";
    let launch = Launch::native(
        Path::new("/app/flash-mlx"),
        "0.1.0",
        Path::new("/m"),
        variant,
    )
    .unwrap();
    let sessions = launch.engine.sessions(&layout);
    assert_ne!(sessions, layout.sessions());
    assert!(sessions.starts_with(layout.root()));
    let arguments = launch.arguments(&sessions, 24_000);
    assert_eq!(arguments[0], "serve");
    for pair in [["--port", "24000"], ["--bits", "8"]] {
        assert!(
            arguments.windows(2).any(|window| window == pair),
            "{pair:?}"
        );
    }
    assert!(!arguments.iter().any(|argument| argument == "--model"));
    assert_eq!(
        (launch.engine.name(), launch.version.as_str()),
        ("flash-mlx", "0.1.0")
    );
    assert_eq!(Engine::of_runtime("flash-mlx"), Engine::Native);
    assert_eq!(Engine::of_runtime("acemusic"), Engine::Official);
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[test]
fn the_native_engine_needs_the_license_and_its_program_but_no_python() {
    use super::super::consent;
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let hardware = crate::hardware::Hardware {
        ram_bytes: 64 << 30,
        platform: "macos",
        ..crate::hardware::inspect().clone()
    };
    let profile = &native_profiles()[0];
    let check = || {
        profile
            .ensure_runtime(path, path, &hardware)
            .map_err(|error| error.to_string())
    };
    let program = profile.runtime.executable(path);
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::write(&program, b"x").unwrap();
    assert_eq!(check().unwrap_err(), consent::REQUIRED);
    consent::accept_for_test(path);
    assert!(check().is_ok());
    std::fs::remove_file(&program).unwrap();
    assert_eq!(check().unwrap_err(), "engine_install_required");
}

#[test]
fn the_native_engine_takes_transposition_and_retakes() {
    for flash in [
        json!({"bpm": 90, "score": "K:C\nCDEF|"}),
        json!({"score": "K:C\nCDEF|", "score_semitones": 2}),
        json!({"retake": {"song_id": "a", "seconds": 4.0}}),
    ] {
        let request = crate::types::GenerateRequest {
            prompt: "Warm jazz".into(),
            instrumental: true,
            duration: 30.0,
            flash: Some(serde_json::from_value(flash).unwrap()),
            ..Default::default()
        };
        let capabilities = &native_profiles()[0].capabilities;
        assert!(crate::generation_limits::validate_request(&request, capabilities).is_ok());
    }
}
