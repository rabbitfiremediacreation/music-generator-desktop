use super::{
    debug, elicitation::Interaction, explanation::explanation, library, native_tasks, operations,
    surface,
};
use crate::{error, state::AppState};
use rmcp::{model::*, ErrorData};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};
use tauri::{AppHandle, Runtime};

mod handler;

/// Read by agents whose client keeps the tool list from before an app update.
pub(super) const OUTDATED_TOOLS: &str = "If your tool list was loaded before an app update, it may lack tools and arguments. Reload it or reconnect the MCP server before you conclude that the app cannot do something.";

pub struct MusicServer<R: Runtime> {
    state: Arc<AppState>,
    app: AppHandle<R>,
}

struct Definition {
    tool: Tool,
    validator: jsonschema::Validator,
}

fn definitions() -> &'static BTreeMap<String, Definition> {
    static TOOLS: OnceLock<BTreeMap<String, Definition>> = OnceLock::new();
    TOOLS.get_or_init(|| {
        surface::tools()
            .into_iter()
            .map(|value| {
                let validator = jsonschema::validator_for(&value["inputSchema"])
                    .expect("MCP tool schemas must be valid");
                let tool = published(value);
                (tool.name.to_string(), Definition { tool, validator })
            })
            .collect()
    })
}

/// The tool as clients see it. Claude Code drops tools whose schema lists alternatives at the top
/// level, so only the validator of the app knows these and the description names them.
fn published(mut definition: Value) -> Tool {
    let schema = definition["inputSchema"]
        .as_object_mut()
        .expect("MCP tool schemas are objects");
    schema.retain(|key, _| !matches!(key.as_str(), "oneOf" | "anyOf" | "allOf"));
    serde_json::from_value(definition).expect("MCP tool definition")
}

/// How the current client wants long work and missing decisions delivered.
pub(super) struct Delivery {
    pub interaction: Interaction,
    pub tasks: bool,
}

impl<R: Runtime> MusicServer<R> {
    pub fn new(state: Arc<AppState>, app: AppHandle<R>) -> Self {
        Self { state, app }
    }

    /// Whether clients see this tool. The debug tools depend on a switch only the user can turn on.
    fn offers(&self, name: &str) -> bool {
        !debug::NAMES.contains(&name) || debug::enabled(&self.state)
    }

    pub(super) async fn dispatch(&self, name: &str, args: Value) -> error::Result<Value> {
        surface::call(self, name, args).await
    }

    pub(super) async fn dispatch_internal(&self, name: &str, args: Value) -> error::Result<Value> {
        if self.state.runtime.is_shutdown() {
            return Err(error::message("Music Generator is shutting down"));
        }
        if let Some(result) = library::call(name, args.clone(), self.state.clone(), &self.app).await
        {
            return result;
        }
        if let Some(result) = debug::call(name, &args, &self.state).await {
            return result;
        }
        if let Some(result) = operations::call(name, args, self.state.clone(), &self.app).await {
            return result;
        }
        Err(error::message("Unknown tool"))
    }

    /// Run a public tool for a caller that can neither answer questions nor follow tasks.
    // Every caller is a Unix-only integration test; Windows CI denies dead code.
    #[cfg(all(test, unix))]
    pub(super) async fn invoke(
        &self,
        name: &str,
        args: Value,
    ) -> Result<CallToolResult, ErrorData> {
        Ok(tool_result(self.execute(name, args).await?))
    }

    /// Run a public tool and shape the outcome for the client's negotiated features.
    pub(super) async fn respond(
        &self,
        name: &str,
        mut args: Value,
        delivery: Delivery,
    ) -> Result<CallToolResponse, ErrorData> {
        if let Err(declined) = delivery.interaction.apply(&mut args) {
            return Ok(tool_result(Err(error::message(format!(
                "The user declined {}; nothing was changed",
                declined.0
            ))))
            .into());
        }
        let outcome = self.execute(name, args).await?;
        if let Some(question) = outcome
            .as_ref()
            .err()
            .and_then(|error| delivery.interaction.ask(error))
        {
            return Ok(question.into());
        }
        if delivery.tasks {
            if let Some(id) = outcome
                .as_ref()
                .ok()
                .and_then(native_tasks::accepted_operation)
            {
                let operation = self.operation(id).await?;
                return Ok(CallToolResponse::Task(native_tasks::created(&operation)?));
            }
        }
        Ok(tool_result(outcome).into())
    }

    /// Validate arguments against the published schema before any side effect.
    async fn execute(&self, name: &str, args: Value) -> Result<error::Result<Value>, ErrorData> {
        let definition = definitions().get(name).ok_or_else(|| {
            ErrorData::invalid_params(format!("Unknown tool: {name}. {OUTDATED_TOOLS}"), None)
        })?;
        if let Err(error) = definition.validator.validate(&args) {
            if name == "suggest_music_from_images" {
                return Ok(Err(error::message("Expected 1–5 base64 JPEG frames (up to 96 KiB each) and a duration of up to 900 seconds")));
            }
            return Ok(Err(error::message(format!(
                "Invalid arguments at {}: {error}. {OUTDATED_TOOLS}",
                error.instance_path()
            ))));
        }
        Ok(self.dispatch(name, args).await)
    }

    /// Read one background operation; unknown ids are invalid task parameters.
    pub(super) async fn operation(&self, id: &str) -> Result<Value, ErrorData> {
        self.dispatch_internal("get_operation", json!({"operation_id":id}))
            .await
            .map_err(|error| ErrorData::invalid_params(error.to_string(), None))
    }
}

fn tool_result(outcome: error::Result<Value>) -> CallToolResult {
    match outcome {
        Ok(value) => CallToolResult::structured(json!({"result": value})),
        Err(error) => CallToolResult::error(vec![ContentBlock::text(explanation(&error))]),
    }
}

#[cfg(all(test, unix))]
mod tests;
