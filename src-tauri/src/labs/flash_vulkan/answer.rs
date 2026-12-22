//! What the engine says about a run: one JSON object on standard output and an exit code.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{Map, Value};

/// The facts of a finished run that the app keeps. Everything else in the answer is dropped.
#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub(super) struct Answer {
    /// Name of the graphics card that ran the model.
    #[serde(rename(deserialize = "driver"), skip_serializing)]
    pub graphics_card: String,
    pub seconds: Seconds,
    pub audio_graphs: Graphs,
    #[serde(default)]
    pub peak_working_set_bytes: Option<u64>,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub(super) struct Seconds {
    prepare: Option<f64>,
    language: Option<f64>,
    dit: Option<f64>,
    decoder: Option<f64>,
    total: Option<f64>,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub(super) struct Graphs {
    dit: Graph,
    decoder: Graph,
}

#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
struct Graph {
    weight_bytes: Option<u64>,
    compute_bytes: Option<u64>,
    cpu_compute_bytes: Option<u64>,
    vulkan_nodes: Option<u64>,
    cpu_nodes: Option<u64>,
}

/// The answer to a check of the graphics card.
#[derive(Deserialize)]
struct Verdict {
    available: bool,
    #[serde(rename = "description")]
    graphics_card: String,
}

#[derive(Deserialize)]
struct Refusal {
    error: RefusalCode,
}

#[derive(Deserialize)]
struct RefusalCode {
    code: String,
    #[serde(default)]
    message: String,
}

/// Longest text of the engine that a test report repeats.
const MAX_TEXT_CHARS: usize = 300;

/// Serde would also read a struct from a plain list of values. An answer has to be an object.
fn object<T: DeserializeOwned>(stdout: &[u8]) -> Option<T> {
    let answer: Map<String, Value> = serde_json::from_slice(stdout).ok()?;
    serde_json::from_value(answer.into()).ok()
}

/// Read a finished run or name why it failed.
pub(super) fn read(exit_code: Option<i32>, stdout: &[u8]) -> Result<Answer, &'static str> {
    if exit_code == Some(0) {
        return object(stdout).ok_or("flash_vulkan_invalid_answer");
    }
    Err(refusal(exit_code, stdout))
}

/// Read the name of a suitable graphics card or name why the check failed.
pub(super) fn read_check(exit_code: Option<i32>, stdout: &[u8]) -> Result<String, &'static str> {
    if exit_code != Some(0) {
        return Err(refusal(exit_code, stdout));
    }
    object::<Verdict>(stdout)
        .filter(|verdict| verdict.available)
        .map(|verdict| verdict.graphics_card)
        .ok_or("flash_vulkan_invalid_answer")
}

/// Name why a call of the engine failed.
fn refusal(exit_code: Option<i32>, stdout: &[u8]) -> &'static str {
    let refusal = object::<Refusal>(stdout);
    let code = refusal.as_ref().map(|refusal| refusal.error.code.as_str());
    match (code, exit_code) {
        (Some("draft_required" | "invalid_request"), _) | (None, Some(2)) => {
            "flash_vulkan_invalid_request"
        }
        (Some("device_unavailable"), _) | (None, Some(3)) => "flash_vulkan_device_unavailable",
        (Some("model_invalid"), _) | (None, Some(4)) => "flash_vulkan_model_invalid",
        (Some("output_failed"), _) | (None, Some(5)) => "flash_vulkan_output_failed",
        (Some("inference_failed"), _) | (None, Some(6)) => "flash_vulkan_inference_failed",
        _ => "flash_vulkan_crashed",
    }
}

/// Why the engine rejected the graphics card. Any other message can quote the request and stays private.
pub(super) fn device_message(stdout: &[u8]) -> Option<String> {
    let error = object::<Refusal>(stdout)?.error;
    (error.code == "device_unavailable").then(|| without_paths(&error.message))
}

/// Folder names can contain spaces, so the end of a path is unknown. Everything from its start is cut.
pub(super) fn without_paths(message: &str) -> String {
    let mut words = Vec::new();
    for word in message.split_whitespace() {
        if word.contains(['/', '\\']) {
            words.push("[...]");
            break;
        }
        words.push(word);
    }
    words.join(" ").chars().take(MAX_TEXT_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failure(exit_code: Option<i32>, stdout: &str) -> &'static str {
        read(exit_code, stdout.as_bytes()).unwrap_err()
    }

    #[test]
    fn every_documented_failure_has_its_own_message() {
        for (exit_code, code, expected) in [
            (2, "draft_required", "flash_vulkan_invalid_request"),
            (2, "invalid_request", "flash_vulkan_invalid_request"),
            (3, "device_unavailable", "flash_vulkan_device_unavailable"),
            (4, "model_invalid", "flash_vulkan_model_invalid"),
            (5, "output_failed", "flash_vulkan_output_failed"),
            (6, "inference_failed", "flash_vulkan_inference_failed"),
        ] {
            let answer = format!(
                r#"{{"available":false,"error":{{"code":"{code}","message":"/Users/x"}}}}"#
            );
            assert_eq!(failure(Some(exit_code), &answer), expected);
            assert_eq!(failure(Some(exit_code), "not json"), expected);
        }
    }

    #[test]
    fn a_crash_leaves_no_answer_to_read() {
        for exit_code in [Some(1), Some(-1_073_741_819), Some(134), None] {
            assert_eq!(failure(exit_code, ""), "flash_vulkan_crashed");
        }
        let unknown = r#"{"error":{"code":"surprise"}}"#;
        assert_eq!(failure(Some(1), unknown), "flash_vulkan_crashed");
    }

    #[test]
    fn a_check_needs_more_than_a_successful_exit() {
        let suitable = br#"{"available":true,"description":"Radeon"}"#;
        assert_eq!(read_check(Some(0), suitable).as_deref(), Ok("Radeon"));
        for answer in [
            "",
            "{}",
            "[true]",
            r#"[true,"Radeon"]"#,
            r#"{"available":true}"#,
            r#"{"available":true,"driver":"Radeon"}"#,
            r#"{"available":false,"description":"Radeon"}"#,
        ] {
            let refused = read_check(Some(0), answer.as_bytes());
            assert_eq!(refused, Err("flash_vulkan_invalid_answer"), "{answer}");
        }
        let refused = read_check(Some(3), suitable);
        assert_eq!(refused, Err("flash_vulkan_device_unavailable"));
    }

    fn device_message_for(code: &str, message: &str) -> Option<String> {
        let answer = serde_json::json!({"error": {"code": code, "message": message}});
        device_message(answer.to_string().as_bytes())
    }

    #[test]
    fn only_a_rejected_graphics_card_explains_itself() {
        let reason = "Vulkan attention is unavailable.";
        assert_eq!(
            device_message_for("device_unavailable", reason).as_deref(),
            Some(reason)
        );
        for code in [
            "invalid_request",
            "model_invalid",
            "output_failed",
            "inference_failed",
        ] {
            assert_eq!(device_message_for(code, reason), None, "{code}");
        }
        assert_eq!(device_message(b""), None);
    }

    #[test]
    fn a_device_message_loses_paths_and_excess_length() {
        for path in [
            r"C:\Users\Max Muster\x.dll",
            "/Users/max/My Songs/x",
            r"\\?\C:\Max",
            "'/home/max'",
        ] {
            let message = format!("Cannot open {path}: denied for Max");
            assert_eq!(
                device_message_for("device_unavailable", &message).unwrap(),
                "Cannot open [...]"
            );
        }
        let long = device_message_for("device_unavailable", &"ä".repeat(1_000)).unwrap();
        assert_eq!(long.chars().count(), MAX_TEXT_CHARS);
    }

    #[test]
    fn success_without_a_valid_answer_is_a_failure() {
        let listed = r#"["Radeon",[1,1,1,1,1],[[1,1,1,1,1],[1,1,1,1,1]],1]"#;
        for answer in ["", "{", "{}", "[]", listed, r#"{"seconds":1}"#] {
            assert_eq!(failure(Some(0), answer), "flash_vulkan_invalid_answer");
        }
    }
}
