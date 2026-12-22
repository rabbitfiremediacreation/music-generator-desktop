//! The user's engine settings decide which service runs, and it has to prove both.
use super::{lora::running, *};
use serde_json::Value;
use DitPrecision::{Bf16, Bits4, Bits8};

fn native() -> Launch {
    let variant = "ace-music-flash-native-4bit";
    Launch::native(Path::new("/p"), "0.1.0", Path::new("/models"), variant).unwrap()
}

#[test]
fn only_changed_settings_reach_the_engine_and_ask_for_another_service() {
    let plain = native();
    let arguments = |launch: &Launch| launch.arguments(Path::new("/songs"), 24_000);
    let before = arguments(&plain);
    assert!(!before
        .iter()
        .any(|argument| ["--dit-precision", "--low-vram"].contains(&argument.as_str())));
    assert_eq!(plain.clone().with_engine_settings(Bf16, false), plain);
    for (precision, low_vram, added) in [
        (Bits8, false, vec!["--dit-precision", "8-bit"]),
        (Bf16, true, vec!["--low-vram", "true"]),
        (
            Bits4,
            true,
            vec!["--dit-precision", "4-bit", "--low-vram", "true"],
        ),
    ] {
        let changed = plain.clone().with_engine_settings(precision, low_vram);
        assert_ne!(changed, plain);
        assert_eq!(arguments(&changed)[before.len()..], added);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_service_with_other_settings_is_not_used() {
    let ready = |precision: Value| json!({"readiness": "ready", "dit_precision": precision});
    let low_vram = |value: Value| json!({"readiness": "ready", "low_vram": value});
    let failed = Some("flash_engine_settings_failed");
    for (launch, info, expected) in [
        (native(), json!({"readiness": "ready"}), None),
        (native(), ready("BF16".into()), None),
        (native(), ready("4-bit".into()), failed),
        (
            native().with_engine_settings(Bits4, false),
            ready("4-bit".into()),
            None,
        ),
        (native(), low_vram(false.into()), None),
        (native(), low_vram(true.into()), failed),
        (
            native().with_engine_settings(Bf16, true),
            low_vram(true.into()),
            None,
        ),
        (
            native().with_engine_settings(Bf16, true),
            low_vram(false.into()),
            failed,
        ),
        // An engine package from before the settings reports nothing.
        (
            native().with_engine_settings(Bf16, true),
            json!({"readiness": "ready"}),
            failed,
        ),
        (
            native().with_engine_settings(Bits4, false),
            json!({"readiness": "ready"}),
            failed,
        ),
        (
            native().with_engine_settings(Bf16, true),
            json!({"readiness": "failed"}),
            failed,
        ),
    ] {
        let mut running = running(launch, info).await;
        let result = wait_ready(&mut running, &CancellationToken::new()).await;
        let error = result.err().map(|error| error.to_string());
        assert_eq!(error.as_deref(), expected);
    }
}
