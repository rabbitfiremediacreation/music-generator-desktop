//! What the engine says about a run: one JSON object on standard output and an exit code.
use serde::{Deserialize, Serialize};

/// The facts of a finished run that the app keeps. Everything else in the answer is dropped.
#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub(super) struct Answer {
    /// Name of the graphics card that ran the model.
    #[serde(rename(deserialize = "driver"))]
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

#[derive(Deserialize)]
struct Refusal {
    error: RefusalCode,
}

#[derive(Deserialize)]
struct RefusalCode {
    code: String,
}

/// Read a finished run or name why it failed. The engine's own message is never passed on,
/// because it can contain paths.
pub(super) fn read(exit_code: Option<i32>, stdout: &[u8]) -> Result<Answer, &'static str> {
    if exit_code == Some(0) {
        return serde_json::from_slice(stdout).map_err(|_| "flash_vulkan_invalid_answer");
    }
    Err(refusal(exit_code, stdout))
}

/// Name why a call of the engine failed.
pub(super) fn refusal(exit_code: Option<i32>, stdout: &[u8]) -> &'static str {
    let refusal = serde_json::from_slice::<Refusal>(stdout).ok();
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
    fn success_without_a_valid_answer_is_a_failure() {
        for answer in ["", "{", "{}", "[]", r#"{"driver":1}"#] {
            assert_eq!(failure(Some(0), answer), "flash_vulkan_invalid_answer");
        }
    }
}
