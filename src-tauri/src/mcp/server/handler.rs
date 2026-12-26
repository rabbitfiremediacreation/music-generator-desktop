//! MCP protocol surface: capabilities, cache hints, tools, resources, prompts, tasks and skills.
use super::{definitions, Delivery, MusicServer};
use crate::mcp::{debug, elicitation::Interaction, native_tasks, resources, skills};
use rmcp::{
    model::*,
    service::{RequestContext, SubscriptionContext},
    ErrorData, RoleServer, ServerHandler,
};
use serde_json::{json, Value};
use tauri::Runtime;

/// Static catalogs change only with an app update; a short lifetime keeps updates visible.
const CATALOG_TTL_MS: u64 = 5 * 60 * 1000;

/// Mark a static catalog fresh for a while, cacheable only by this client (SEP-2549).
fn cached<T: Cacheable>(result: T) -> T {
    result.cached()
}

/// Catalog results that accept SEP-2549 cache hints.
trait Cacheable {
    /// Bearer-token access makes every result specific to the authorized desktop user.
    fn cached(self) -> Self;
}

macro_rules! cacheable {
    ($($result:ty),*) => {$(
        impl Cacheable for $result {
            fn cached(self) -> Self {
                self.with_ttl_ms(CATALOG_TTL_MS).with_cache_scope(CacheScope::Private)
            }
        }
    )*};
}

cacheable!(
    ListToolsResult,
    ListPromptsResult,
    ListResourcesResult,
    ListResourceTemplatesResult,
    ListSkillsResult,
    GetSkillResult,
    ReadResourceResult
);

impl<R: Runtime> ServerHandler for MusicServer<R> {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_tool_list_changed()
                .enable_resources()
                .enable_prompts()
                .enable_tasks()
                .enable_skills()
                .build(),
        )
        .with_server_info(
            Implementation::new("music-generator", env!("CARGO_PKG_VERSION"))
                .with_title("Music Generator"),
        )
        .with_instructions(resources::INSTRUCTIONS)
    }

    /// Clients may listen for a changed tool list. An app update ends their stream, and opening
    /// it again leads to the new app.
    fn accepted_subscription_filter(
        &self,
        requested: &SubscriptionFilter,
    ) -> Option<SubscriptionFilter> {
        Some(requested.supported_by(&self.get_info().capabilities))
    }

    /// Announce the tool list once, because this client may still know that of an older app.
    /// Afterwards it only changes with the switch for the debug tools.
    async fn listen(&self, subscription: SubscriptionContext) -> Result<(), ErrorData> {
        if subscription.accepted().tools_list_changed != Some(true) {
            subscription.cancelled().await;
            return Ok(());
        }
        let mut settings = debug::SettingsChanges::follow(&self.app);
        let mut offered = debug::enabled(&self.state);
        let _ = subscription.sink().notify_tool_list_changed().await;
        loop {
            tokio::select! {
                () = subscription.cancelled() => return Ok(()),
                () = settings.next() => {}
            }
            let enabled = debug::enabled(&self.state);
            if enabled != offered {
                offered = enabled;
                let _ = subscription.sink().notify_tool_list_changed().await;
            }
        }
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        definitions()
            .get(name)
            .filter(|_| self.offers(name))
            .map(|definition| definition.tool.clone())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(cached(ListToolsResult::with_all_items(
            definitions()
                .values()
                .filter(|definition| self.offers(&definition.tool.name))
                .map(|definition| definition.tool.clone())
                .collect(),
        )))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let delivery = Delivery {
            interaction: Interaction::new(&context, request.input_responses),
            tasks: native_tasks::supported(&context),
        };
        self.respond(
            &request.name,
            Value::Object(request.arguments.unwrap_or_default()),
            delivery,
        )
        .await
    }

    async fn list_resources(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let mut result = resources::list();
        result.resources.extend(skills::resources());
        Ok(cached(result))
    }

    async fn list_resource_templates(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        Ok(cached(resources::templates()))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        if let Some(skill) = skills::read(&request.uri) {
            return Ok(cached(skill).into());
        }
        // Live app state stays uncached: rmcp marks it immediately stale and private.
        let (tool, args) = resources::resolve(&request.uri)?;
        let value = self
            .dispatch_internal(tool, args)
            .await
            .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;
        Ok(
            ReadResourceResult::new(vec![ResourceContents::text(value.to_string(), request.uri)
                .with_mime_type("application/json")])
            .into(),
        )
    }

    async fn list_prompts(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        Ok(cached(resources::prompts()))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        resources::prompt(request).map(Into::into)
    }

    async fn get_task(
        &self,
        request: GetTaskParams,
        _: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, ErrorData> {
        let operation = self.operation(&request.task_id).await?;
        Ok(GetTaskResult::new(native_tasks::detailed(&operation)?))
    }

    async fn update_task(
        &self,
        _: UpdateTaskParams,
        _: RequestContext<RoleServer>,
    ) -> Result<(), ErrorData> {
        Err(ErrorData::invalid_params(
            "Music Generator tasks never wait for input",
            None,
        ))
    }

    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        _: RequestContext<RoleServer>,
    ) -> Result<(), ErrorData> {
        self.dispatch_internal("cancel_operation", json!({"operation_id":request.task_id}))
            .await
            .map(drop)
            .map_err(|error| ErrorData::invalid_params(error.to_string(), None))
    }

    async fn list_skills(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListSkillsResult, ErrorData> {
        Ok(cached(skills::list()))
    }

    async fn get_skill(
        &self,
        request: GetSkillRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<GetSkillResult, ErrorData> {
        skills::get(&request.uri).map(cached)
    }
}
