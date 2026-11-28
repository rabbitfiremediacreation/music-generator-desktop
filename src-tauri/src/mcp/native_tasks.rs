//! Present background operations as MCP tasks (SEP-2663) without a second registry.
//!
//! Tools that start a background operation keep returning an `operation_id` to clients without the
//! tasks extension. Clients that declare `io.modelcontextprotocol/tasks` instead receive a task
//! whose id is that operation id, so `tasks/get`, `tasks/cancel`, `get_operations` and
//! `cancel_job` observe and control the same work.
use rmcp::{
    model::{CallToolResult, ContentBlock, CreateTaskResult, DetailedTask, Task, TaskPayload},
    service::RequestContext,
    ErrorData, RoleServer,
};
use serde_json::{json, Value};

/// Suggested client polling cadence; operations report coarse phases, not fine-grained progress.
const POLL_INTERVAL_MS: u64 = 1_000;

/// Whether the client declared the tasks extension for this request.
pub(super) fn supported(context: &RequestContext<RoleServer>) -> bool {
    context
        .client_capabilities()
        .is_some_and(|capabilities| capabilities.supports_tasks())
}

/// The operation id of a tool result that just accepted background work.
pub(super) fn accepted_operation(result: &Value) -> Option<&str> {
    result["operation_id"]
        .as_str()
        .filter(|_| result["status"] == "running")
}

/// Seed task state returned from `tools/call` in place of the accepted operation.
pub(super) fn created(operation: &Value) -> Result<CreateTaskResult, ErrorData> {
    Ok(CreateTaskResult::new(task(
        operation,
        Status::of(operation)?,
    )))
}

/// Describe an operation as a task, carrying the final tool result once it has finished.
pub(super) fn detailed(operation: &Value) -> Result<DetailedTask, ErrorData> {
    let status = Status::of(operation)?;
    let payload = match status {
        Status::Working(_) => TaskPayload::Working,
        Status::Completed => TaskPayload::Completed {
            result: tool_result(CallToolResult::structured(
                json!({"result":operation["result"]}),
            ))?,
        },
        // Domain failures are tool errors, exactly as a synchronous call would report them.
        Status::Failed => TaskPayload::Completed {
            result: tool_result(CallToolResult::error(vec![ContentBlock::text(
                operation["error"]
                    .as_str()
                    .unwrap_or("MCP operation failed"),
            )]))?,
        },
        Status::Cancelled => TaskPayload::Cancelled,
    };
    Ok(DetailedTask::new(task(operation, status), payload))
}

/// Operation registry states folded into the task lifecycle.
enum Status {
    Working(Option<String>),
    Completed,
    Failed,
    Cancelled,
}

impl Status {
    fn of(operation: &Value) -> Result<Self, ErrorData> {
        Ok(match operation["status"].as_str() {
            Some("running") => Self::Working(
                operation["progress"]["phase"]
                    .as_str()
                    .map(|phase| format!("{} {phase}", operation["kind"].as_str().unwrap_or(""))),
            ),
            Some("cancelling") => Self::Working(Some("Cancellation requested".into())),
            Some("completed") => Self::Completed,
            Some("failed") => Self::Failed,
            Some("cancelled") => Self::Cancelled,
            _ => {
                return Err(ErrorData::internal_error(
                    "Unknown MCP operation state",
                    None,
                ))
            }
        })
    }

    fn task_status(&self) -> rmcp::model::TaskStatus {
        use rmcp::model::TaskStatus;
        match self {
            Self::Working(_) => TaskStatus::Working,
            Self::Completed | Self::Failed => TaskStatus::Completed,
            Self::Cancelled => TaskStatus::Cancelled,
        }
    }
}

fn task(operation: &Value, status: Status) -> Task {
    let created = operation["created_at"].as_str().unwrap_or_default();
    let updated = operation["updated_at"].as_str().unwrap_or(created);
    let mut task = Task::new(
        operation["operation_id"].as_str().unwrap_or_default(),
        status.task_status(),
        created,
        updated,
    )
    .with_poll_interval_ms(POLL_INTERVAL_MS);
    if let Status::Working(Some(message)) = status {
        task = task.with_status_message(message.trim());
    }
    task
}

fn tool_result(result: CallToolResult) -> Result<serde_json::Map<String, Value>, ErrorData> {
    match serde_json::to_value(result) {
        Ok(Value::Object(object)) => Ok(object),
        _ => Err(ErrorData::internal_error("Invalid tool result", None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::TaskStatus;

    fn operation(status: &str) -> Value {
        json!({"operation_id":"op","kind":"export_file","status":status,
            "created_at":"2026-11-28T10:00:00Z","updated_at":"2026-11-28T10:00:05Z",
            "progress":{"phase":"exporting"},"result":{"path":"/tmp/song.mp3"},"error":"disk full"})
    }

    #[test]
    fn only_freshly_accepted_operations_become_tasks() {
        assert_eq!(accepted_operation(&operation("running")), Some("op"));
        assert_eq!(accepted_operation(&operation("completed")), None);
        assert_eq!(accepted_operation(&json!({"id":"song"})), None);
    }

    #[test]
    fn running_operations_report_their_phase_and_timestamps() {
        let created = created(&operation("running")).unwrap();
        assert_eq!(created.task.task_id, "op");
        assert_eq!(created.task.status, TaskStatus::Working);
        assert_eq!(
            created.task.status_message.as_deref(),
            Some("export_file exporting")
        );
        assert_eq!(created.task.last_updated_at, "2026-11-28T10:00:05Z");
        assert_eq!(created.task.poll_interval_ms, Some(POLL_INTERVAL_MS));
    }

    #[test]
    fn finished_operations_carry_the_tool_result() {
        let completed = detailed(&operation("completed")).unwrap();
        let TaskPayload::Completed { result } = completed.payload else {
            panic!("completed task without result");
        };
        assert_eq!(
            result["structuredContent"]["result"]["path"],
            "/tmp/song.mp3"
        );
        let failed = detailed(&operation("failed")).unwrap();
        assert_eq!(failed.status(), TaskStatus::Completed);
        let TaskPayload::Completed { result } = failed.payload else {
            panic!("failed task without result");
        };
        assert_eq!(result["isError"], true);
        assert_eq!(result["content"][0]["text"], "disk full");
        assert_eq!(
            detailed(&operation("cancelled")).unwrap().status(),
            TaskStatus::Cancelled
        );
        assert_eq!(
            detailed(&operation("cancelling")).unwrap().status(),
            TaskStatus::Working
        );
    }
}
