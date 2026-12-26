//! Protocol 2026-07-28 features: cache hints, skills, MRTR elicitation and native tasks.
use super::{fixture, MusicServer};
use crate::types::GenerateRequest;
use rmcp::{
    model::*,
    service::{serve_directly, RequestContext, RunningService},
    ClientHandler, ErrorData, RoleClient, RoleServer,
};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tauri::test::MockRuntime;

/// A scripted client that answers every elicitation with `answer` (or declines without one).
#[derive(Clone)]
struct Client {
    version: ProtocolVersion,
    elicitation: bool,
    tasks: bool,
    answer: Option<Value>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Client {
    fn modern() -> Self {
        Self {
            version: ProtocolVersion::V_2026_07_28,
            elicitation: false,
            tasks: false,
            answer: None,
            asked: Arc::default(),
        }
    }

    fn answering(answer: Option<Value>) -> Self {
        Self {
            elicitation: true,
            answer,
            ..Self::modern()
        }
    }

    fn questions(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl ClientHandler for Client {
    fn get_info(&self) -> ClientConfig {
        let capabilities = match (self.elicitation, self.tasks) {
            (true, _) => ClientCapabilities::builder().enable_elicitation().build(),
            (false, true) => ClientCapabilities::builder().enable_tasks().build(),
            (false, false) => ClientCapabilities::default(),
        };
        let mut info = ClientConfig::new(capabilities, Implementation::new("test-client", "1"));
        info.protocol_version = self.version.clone();
        info
    }

    async fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _: RequestContext<RoleClient>,
    ) -> Result<ElicitResult, ErrorData> {
        if let ElicitRequestParams::FormElicitationParams { message, .. } = request {
            self.asked.lock().unwrap().push(message);
        }
        Ok(match &self.answer {
            Some(content) => {
                ElicitResult::new(ElicitationAction::Accept).with_content(content.clone())
            }
            None => ElicitResult::new(ElicitationAction::Decline),
        })
    }
}

type Connection = RunningService<RoleClient, Client>;

/// Connect without a handshake, as protocol 2026-07-28 peers do after discovery.
fn connect(server: MusicServer<MockRuntime>, client: Client) -> Connection {
    let (server_io, client_io) = tokio::io::duplex(1 << 20);
    let mut server_peer = InitializeResult::default();
    server_peer.protocol_version = client.version.clone();
    server_peer.capabilities = rmcp::ServerHandler::get_info(&server).capabilities;
    let running =
        serve_directly::<RoleServer, _, _, _, _>(server, server_io, Some(client.get_info()));
    tokio::spawn(async move {
        let _ = running.waiting().await;
    });
    serve_directly::<RoleClient, _, _, _, _>(client, client_io, Some(server_peer.into()))
}

fn call(name: &'static str, args: Value) -> CallToolRequestParams {
    CallToolRequestParams::new(name).with_arguments(args.as_object().unwrap().clone())
}

fn terminal_song(server: &MusicServer<MockRuntime>) -> String {
    let state = &server.state;
    let id = state
        .db
        .enqueue(&GenerateRequest {
            prompt: "Keep or delete".into(),
            title: "Farewell".into(),
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    state.db.cancel_song(&id).unwrap();
    id
}

fn lyrics_song(server: &MusicServer<MockRuntime>) -> String {
    server
        .state
        .db
        .enqueue(&GenerateRequest {
            prompt: "A song".into(),
            instrumental: false,
            lyrics: "New words".into(),
            ..Default::default()
        })
        .unwrap()
        .remove(0)
}

#[tokio::test]
async fn catalogs_carry_private_cache_hints_titles_and_skills() {
    let (_root, server) = fixture();
    let client = connect(server, Client::modern());
    let tools = client.list_tools(None).await.unwrap();
    assert_eq!(tools.ttl_ms, Some(5 * 60 * 1000));
    assert_eq!(tools.cache_scope, Some(CacheScope::Private));
    let export = tools
        .tools
        .iter()
        .find(|t| t.name == "export_file")
        .unwrap();
    assert_eq!(export.title.as_deref(), Some("Export song or library"));
    assert!(export.input_schema["properties"]["format"]["enum"]
        .as_array()
        .unwrap()
        .contains(&json!("mp3_320")));

    let skills = client.list_skills(None).await.unwrap();
    let names: Vec<_> = skills.skills.iter().map(|s| s.name().to_owned()).collect();
    assert_eq!(names, ["create-music", "stem-mix", "report-problem"]);
    let skill = client
        .read_resource(ReadResourceRequestParams::new(&skills.skills[0].uri))
        .await
        .unwrap();
    assert_eq!(skill.ttl_ms, Some(5 * 60 * 1000));
    let status = client
        .read_resource(ReadResourceRequestParams::new("music://queue"))
        .await
        .unwrap();
    assert_eq!(status.ttl_ms, Some(0), "live state is never fresh");
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn the_user_confirms_a_deletion_the_agent_left_open() {
    let (_root, server) = fixture();
    let state = server.state.clone();
    let id = terminal_song(&server);
    let client = Client::answering(Some(json!({"confirm":true})));
    let connection = connect(server, client.clone());
    let result = connection
        .call_tool(call("delete_song", json!({"id":id})))
        .await
        .unwrap();
    assert_ne!(result.is_error, Some(true), "{result:?}");
    assert!(state.db.song(&id).is_err());
    assert_eq!(client.questions().len(), 1);
    assert!(client.questions()[0].contains("\"Farewell\""));
    connection.cancel().await.unwrap();
}

#[tokio::test]
async fn the_user_decides_whether_a_master_is_removed() {
    for (answer, kept) in [(Some(json!({"confirm":true})), false), (None, true)] {
        let (_root, server) = super::versions::studio();
        let state = server.state.clone();
        let master = super::versions::finish_master(&state);
        let client = Client::answering(answer);
        let connection = connect(server, client.clone());
        let result = connection
            .call_tool(call(
                "remove_master",
                json!({"id":super::versions::SONG,"master_id":master}),
            ))
            .await
            .unwrap();
        assert_eq!(result.is_error == Some(true), kept, "{result:?}");
        let song = state.db.song(super::versions::SONG).unwrap();
        assert_eq!(song.master.is_some(), kept);
        assert!(client.questions()[0].contains("\"Harbour\""));
        connection.cancel().await.unwrap();
    }
}

#[tokio::test]
async fn a_declined_question_changes_nothing() {
    let (_root, server) = fixture();
    let state = server.state.clone();
    let id = terminal_song(&server);
    let connection = connect(server, Client::answering(None));
    let result = connection
        .call_tool(call("delete_song", json!({"id":id})))
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(true));
    assert!(state.db.song(&id).is_ok());
    connection.cancel().await.unwrap();
}

#[tokio::test]
async fn clients_without_elicitation_keep_the_explicit_argument_contract() {
    for client in [
        Client::modern(),
        Client {
            version: ProtocolVersion::V_2025_11_25,
            ..Client::answering(Some(json!({"confirm":true})))
        },
    ] {
        let (_root, server) = fixture();
        let state = server.state.clone();
        let id = terminal_song(&server);
        let connection = connect(server, client.clone());
        let result = connection
            .call_tool(call("delete_song", json!({"id":id})))
            .await
            .unwrap();
        assert_eq!(result.is_error, Some(true));
        assert!(format!("{:?}", result.content).contains("confirm=true"));
        assert!(state.db.song(&id).is_ok());
        assert!(client.questions().is_empty());
        connection.cancel().await.unwrap();
    }
}

/// Exports must land outside the fixture's app data directory.
fn export_directory() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[tokio::test]
async fn the_user_decides_whether_an_export_replaces_a_file() {
    let (_root, server) = fixture();
    let exports = export_directory();
    let id = lyrics_song(&server);
    let destination = exports.path().join("lyrics.txt");
    std::fs::write(&destination, "Old words").unwrap();
    let client = Client::answering(Some(json!({"overwrite":true})));
    let connection = connect(server, client.clone());
    let result = connection
        .call_tool(call(
            "export_file",
            json!({"kind":"lyrics","id":id,"destination":destination}),
        ))
        .await
        .unwrap();
    assert_ne!(result.is_error, Some(true), "{result:?}");
    assert!(client.questions()[0].contains("already exists"));
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while std::fs::read_to_string(&destination).unwrap() != "New words" {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    connection.cancel().await.unwrap();
}

#[tokio::test]
async fn task_clients_follow_background_operations_as_native_tasks() {
    let (_root, server) = fixture();
    let exports = export_directory();
    let id = lyrics_song(&server);
    let destination = exports.path().join("lyrics.txt");
    let connection = connect(
        server,
        Client {
            tasks: true,
            ..Client::modern()
        },
    );
    let response = connection
        .call_tool_once(call(
            "export_file",
            json!({"kind":"lyrics","id":id,"destination":destination}),
        ))
        .await
        .unwrap();
    let CallToolResponse::Task(created) = response else {
        panic!("expected a task, got {response:?}");
    };
    let task_id = created.task.task_id;
    let finished = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        loop {
            let task = connection
                .get_task(GetTaskParams::new(&task_id))
                .await
                .unwrap()
                .task;
            if task.status().is_terminal() {
                return task;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let TaskPayload::Completed { result } = finished.payload else {
        panic!("export did not complete: {finished:?}");
    };
    assert_eq!(
        result["structuredContent"]["result"]["path"],
        json!(destination)
    );
    let operations = connection
        .call_tool(call("get_operations", json!({"operation_id":task_id})))
        .await
        .unwrap();
    assert_eq!(
        operations.structured_content.unwrap()["result"]["operations"][0]["status"],
        "completed"
    );
    assert!(connection
        .get_task(GetTaskParams::new("missing"))
        .await
        .is_err());
    connection.cancel().await.unwrap();
}
