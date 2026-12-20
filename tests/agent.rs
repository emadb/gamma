use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use gamma::tools::{Tool, ToolRegistry, ToolSpec};
use gamma::{Agent, Channel, Completion, Llm, Message, SessionStore, ToolCall, UserChannel};

mod common;
use common::TempDir;

const SYSTEM_PROMPT: &str = "system prompt";
const CONTEXT_SIZE: u32 = 32000;

struct Request {
    messages: Vec<Message>,
    tools: Vec<String>,
}

#[derive(Clone, Default)]
struct FakeLlm {
    replies: Arc<Mutex<VecDeque<anyhow::Result<Completion>>>>,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl FakeLlm {
    fn new(replies: Vec<anyhow::Result<Completion>>) -> Self {
        Self {
            replies: Arc::new(Mutex::new(replies.into())),
            requests: Arc::default(),
        }
    }

    fn request_count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    fn messages(&self, request: usize) -> Vec<Message> {
        self.requests.lock().unwrap()[request].messages.clone()
    }

    fn tools(&self, request: usize) -> Vec<String> {
        self.requests.lock().unwrap()[request].tools.clone()
    }
}

#[async_trait(?Send)]
impl Llm for FakeLlm {
    async fn send(
        &self,
        messages: &[Message],
        tools: &[ToolSpec],
        on_token: &(dyn for<'a> Fn(&'a str) + Sync),
    ) -> anyhow::Result<Completion> {
        self.requests.lock().unwrap().push(Request {
            messages: messages.to_vec(),
            tools: tools.iter().map(|t| t.name.clone()).collect(),
        });

        let reply = self
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("the fake LLM has no more replies");

        if let Ok(completion) = &reply {
            on_token(&completion.content);
        }
        reply
    }
}

struct FakeUi {
    approve: bool,
    seen: Mutex<Vec<(String, String)>>,
    printed: Mutex<String>,
}

impl FakeUi {
    fn new(approve: bool) -> Arc<Self> {
        Arc::new(Self {
            approve,
            seen: Mutex::default(),
            printed: Mutex::default(),
        })
    }
}

impl UserChannel for FakeUi {
    fn print_token(&self, token: &str) {
        self.printed.lock().unwrap().push_str(token);
    }
    fn print_tool(&self, tool: &str) {
        self.printed.lock().unwrap().push_str(tool);
    }

    fn ask_permission(&self, call: &ToolCall) -> bool {
        self.seen
            .lock()
            .unwrap()
            .push((call.name.clone(), call.arguments.clone()));
        self.approve
    }
}

struct Echo;

#[async_trait]
impl Tool for Echo {
    fn name(&self) -> &'static str {
        "echo"
    }

    fn description(&self) -> &'static str {
        "Returns the arguments"
    }
    fn is_read_only(&self) -> bool {
        false
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({ "type": "object" })
    }

    async fn execute(&self, args: &str) -> anyhow::Result<String> {
        Ok(format!("echo: {args}"))
    }
}

struct Fail;

#[async_trait]
impl Tool for Fail {
    fn name(&self) -> &'static str {
        "fail"
    }

    fn description(&self) -> &'static str {
        "Always fails"
    }

    fn is_read_only(&self) -> bool {
        false
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({ "type": "object" })
    }

    async fn execute(&self, _args: &str) -> anyhow::Result<String> {
        anyhow::bail!("disk full")
    }
}

fn text(content: &str) -> anyhow::Result<Completion> {
    completion(content, vec![])
}

fn tool_call(id: &str, name: &str, arguments: &str) -> anyhow::Result<Completion> {
    let call = ToolCall {
        id: id.to_string(),
        name: name.to_string(),
        arguments: arguments.to_string(),
    };

    completion("", vec![call])
}

fn call(id: &str, name: &str) -> ToolCall {
    ToolCall {
        id: id.to_string(),
        name: name.to_string(),
        arguments: "{}".to_string(),
    }
}

fn with_tokens(reply: anyhow::Result<Completion>, total_tokens: u32) -> anyhow::Result<Completion> {
    reply.map(|c| Completion {
        total_tokens: Some(total_tokens),
        ..c
    })
}

fn completion(content: &str, tool_calls: Vec<ToolCall>) -> anyhow::Result<Completion> {
    Ok(Completion {
        content: content.to_string(),
        tool_calls,
        total_tokens: Some(0),
    })
}

fn agent(llm: &FakeLlm, ui: Channel, sessions: &TempDir) -> Agent {
    let mut tools = ToolRegistry::new();
    tools.register(Echo);
    tools.register(Fail);

    Agent::new(
        Box::new(llm.clone()),
        ui,
        SYSTEM_PROMPT,
        tools,
        CONTEXT_SIZE,
        SessionStore::new(sessions.path()).unwrap(),
    )
}

fn allow() -> Channel {
    FakeUi::new(true)
}

fn deny() -> Channel {
    FakeUi::new(false)
}

fn tool_outputs(messages: &[Message]) -> Vec<(String, String)> {
    messages
        .iter()
        .filter_map(|m| match m {
            Message::Tool {
                tool_call_id,
                content,
            } => Some((tool_call_id.clone(), content.clone())),
            _ => None,
        })
        .collect()
}

fn roles(messages: &[Message]) -> Vec<&'static str> {
    messages
        .iter()
        .map(|m| match m {
            Message::System { .. } => "system",
            Message::User { .. } => "user",
            Message::Assistant { .. } => "assistant",
            Message::Tool { .. } => "tool",
        })
        .collect()
}

#[tokio::test]
async fn reply_without_tool_calls_is_returned() {
    let llm = FakeLlm::new(vec![text("hello")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    let reply = agent.chat("hi").await.unwrap();

    assert_eq!(reply, "hello");
    assert_eq!(llm.request_count(), 1);
    assert_eq!(llm.tools(0), ["echo", "fail"]);

    let messages = llm.messages(0);
    assert_eq!(roles(&messages), ["system", "user"]);
    assert_eq!(messages[0].content(), SYSTEM_PROMPT);
    assert_eq!(messages[1].content(), "hi");
}

#[tokio::test]
async fn approved_tool_output_reaches_the_model() {
    let llm = FakeLlm::new(vec![tool_call("call-1", "echo", "{\"a\":1}"), text("done")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    let reply = agent.chat("run echo").await.unwrap();

    assert_eq!(reply, "done");

    let messages = llm.messages(1);
    assert_eq!(roles(&messages), ["system", "user", "assistant", "tool"]);
    assert_eq!(
        tool_outputs(&messages),
        [("call-1".to_string(), "echo: {\"a\":1}".to_string())]
    );
}

#[tokio::test]
async fn approval_receives_the_tool_call() {
    let ui = FakeUi::new(true);

    let llm = FakeLlm::new(vec![tool_call("call-1", "echo", "{}"), text("done")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, ui.clone(), &sessions);

    agent.chat("run echo").await.unwrap();

    assert_eq!(
        *ui.seen.lock().unwrap(),
        [("echo".to_string(), "{}".to_string())]
    );
}

#[tokio::test]
async fn denied_tool_is_not_executed() {
    let llm = FakeLlm::new(vec![tool_call("call-1", "echo", "{}"), text("ok")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, deny(), &sessions);

    agent.chat("run echo").await.unwrap();

    assert_eq!(
        tool_outputs(&llm.messages(1)),
        [(
            "call-1".to_string(),
            "The user doesn’t want to proceed with this tool use. The tool use was rejected. \
             STOP what you are doing and wait for the user to tell you how to proceed."
                .to_string()
        )]
    );
}

#[tokio::test]
async fn unknown_tool_is_reported_with_the_call_id() {
    let llm = FakeLlm::new(vec![tool_call("call-7", "missing", "{}"), text("ok")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    agent.chat("run missing").await.unwrap();

    assert_eq!(
        tool_outputs(&llm.messages(1)),
        [(
            "call-7".to_string(),
            "Unknown tool: missing. Available tools: echo, fail".to_string()
        )]
    );
}

#[tokio::test]
async fn iteration_limit_keeps_the_work_in_the_history() {
    let mut replies: Vec<_> = (0..50)
        .map(|i| tool_call(&format!("call-{i}"), "echo", "{}"))
        .collect();
    replies.push(text("continued"));

    let llm = FakeLlm::new(replies);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    let notice = agent.chat("loop").await.unwrap();
    assert!(
        notice.contains("stopped after 50 tool iterations"),
        "{notice}"
    );
    assert_eq!(llm.request_count(), 50);

    let reply = agent.chat("continue").await.unwrap();
    assert_eq!(reply, "continued");

    let messages = llm.messages(50);
    assert_eq!(messages.len(), 103);
    assert_eq!(tool_outputs(&messages).len(), 50);
}

#[tokio::test]
async fn failed_turn_is_removed_from_the_history() {
    let llm = FakeLlm::new(vec![
        tool_call("call-1", "echo", "{}"),
        Err(anyhow::anyhow!("server down")),
        text("hello"),
    ]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    let error = agent.chat("first").await.unwrap_err();
    assert_eq!(error.to_string(), "server down");

    agent.chat("second").await.unwrap();

    let messages = llm.messages(2);
    assert_eq!(roles(&messages), ["system", "user"]);
    assert_eq!(messages[1].content(), "second");
}

#[tokio::test]
async fn compact_replaces_the_history_with_the_summary() {
    let llm = FakeLlm::new(vec![text("hello"), text("the summary"), text("after")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    agent.chat("hi").await.unwrap();
    agent.compact().await.unwrap();

    assert!(llm.tools(1).is_empty());
    assert_eq!(
        roles(&llm.messages(1)),
        ["system", "user", "assistant", "user"]
    );

    agent.chat("next").await.unwrap();

    let messages = llm.messages(2);
    assert_eq!(roles(&messages), ["system", "user", "user"]);
    assert_eq!(messages[0].content(), SYSTEM_PROMPT);
    assert_eq!(messages[1].content(), "the summary");
    assert_eq!(messages[2].content(), "next");
}

#[tokio::test]
async fn reply_is_printed_but_the_summary_is_not() {
    let ui = FakeUi::new(true);
    let llm = FakeLlm::new(vec![text("hello"), text("the summary")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, ui.clone(), &sessions);

    agent.chat("hi").await.unwrap();
    agent.compact().await.unwrap();

    assert_eq!(*ui.printed.lock().unwrap(), "hello");
}

#[tokio::test]
async fn failed_compact_keeps_the_history() {
    let llm = FakeLlm::new(vec![
        text("hello"),
        Err(anyhow::anyhow!("server down")),
        text("after"),
    ]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    agent.chat("hi").await.unwrap();
    agent.compact().await.unwrap_err();
    agent.chat("next").await.unwrap();

    assert_eq!(
        roles(&llm.messages(2)),
        ["system", "user", "assistant", "user"]
    );
}

#[tokio::test]
async fn several_tool_calls_in_one_reply_run_in_order() {
    let calls = vec![call("call-1", "echo"), call("call-2", "echo")];
    let llm = FakeLlm::new(vec![completion("", calls), text("done")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    agent.chat("run twice").await.unwrap();

    let messages = llm.messages(1);
    assert_eq!(
        roles(&messages),
        ["system", "user", "assistant", "tool", "tool"]
    );
    assert_eq!(
        tool_outputs(&messages),
        [
            ("call-1".to_string(), "echo: {}".to_string()),
            ("call-2".to_string(), "echo: {}".to_string()),
        ]
    );
}

#[tokio::test]
async fn tool_error_is_sent_to_the_model() {
    let llm = FakeLlm::new(vec![tool_call("call-1", "fail", "{}"), text("sorry")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    let reply = agent.chat("run fail").await.unwrap();

    assert_eq!(reply, "sorry");
    assert_eq!(
        tool_outputs(&llm.messages(1)),
        [("call-1".to_string(), "Error: disk full".to_string())]
    );
}

#[tokio::test]
async fn old_tool_outputs_are_pruned_above_80_percent_of_the_context() {
    const PRUNED: &str = "[output removed to free up context: call the tool again if needed]";

    let mut replies: Vec<_> = (0..5)
        .map(|i| tool_call(&format!("call-{i}"), "echo", "{}"))
        .collect();
    replies.push(with_tokens(tool_call("call-5", "echo", "{}"), 30_000));
    replies.push(text("done"));

    let llm = FakeLlm::new(replies);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    agent.chat("go").await.unwrap();

    let before = tool_outputs(&llm.messages(5));
    assert!(before.iter().all(|(_, content)| content != PRUNED));

    let after = tool_outputs(&llm.messages(6));
    let contents: Vec<&str> = after.iter().map(|(_, c)| c.as_str()).collect();
    assert_eq!(
        contents,
        [
            PRUNED, "echo: {}", "echo: {}", "echo: {}", "echo: {}", "echo: {}"
        ]
    );
}

fn session_files(dir: &TempDir) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    files
}

fn write_session(dir: &TempDir, name: &str, history: &[Message]) {
    let json = serde_json::to_string(history).unwrap();
    std::fs::write(dir.path().join(name), json).unwrap();
}

#[tokio::test]
async fn chat_saves_the_conversation() {
    let llm = FakeLlm::new(vec![text("hello")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    agent.chat("hi").await.unwrap();

    let files = session_files(&sessions);
    assert_eq!(files.len(), 1);

    let saved: Vec<Message> =
        serde_json::from_str(&std::fs::read_to_string(&files[0]).unwrap()).unwrap();
    assert_eq!(roles(&saved), ["system", "user", "assistant"]);
    assert_eq!(saved[1].content(), "hi");
    assert_eq!(saved[2].content(), "hello");
}

#[tokio::test]
async fn resume_continues_the_saved_conversation() {
    let sessions = TempDir::new("sessions");
    let first = FakeLlm::new(vec![text("hello")]);
    agent(&first, allow(), &sessions).chat("hi").await.unwrap();

    let second = FakeLlm::new(vec![text("welcome back")]);
    let mut agent = agent(&second, allow(), &sessions);
    let restored = agent.resume().unwrap();
    agent.chat("next").await.unwrap();

    assert!(restored.is_some());
    let messages = second.messages(0);
    assert_eq!(roles(&messages), ["system", "user", "assistant", "user"]);
    assert_eq!(messages[1].content(), "hi");
    assert_eq!(messages[2].content(), "hello");
    assert_eq!(messages[3].content(), "next");
}

#[tokio::test]
async fn resume_without_a_saved_session_keeps_the_conversation() {
    let llm = FakeLlm::new(vec![text("hello")]);
    let sessions = TempDir::new("sessions");
    let mut agent = agent(&llm, allow(), &sessions);

    let restored = agent.resume().unwrap();
    agent.chat("hi").await.unwrap();

    assert!(restored.is_none());
    assert_eq!(roles(&llm.messages(0)), ["system", "user"]);
}

#[tokio::test]
async fn selected_session_is_used_and_invalid_selection_preserves_history() {
    let sessions = TempDir::new("selected-session");
    write_session(
        &sessions,
        "session-100.json",
        &[Message::User {
            content: "chosen".into(),
        }],
    );
    write_session(
        &sessions,
        "session-200.json",
        &[Message::User {
            content: "latest".into(),
        }],
    );
    let llm = FakeLlm::new(vec![text("continued")]);
    let mut agent = agent(&llm, allow(), &sessions);

    agent.resume_session("session-100").unwrap();
    assert!(agent.resume_session("missing").is_err());
    agent.chat("next").await.unwrap();
    assert_eq!(llm.messages(0)[0].content(), "chosen");
    assert_eq!(llm.messages(0)[1].content(), "next");
}

#[tokio::test]
async fn resume_picks_the_most_recent_session() {
    let sessions = TempDir::new("sessions");
    let user = |content: &str| Message::User {
        content: content.to_string(),
    };
    write_session(&sessions, "session-1700000000.json", &[user("older")]);
    write_session(&sessions, "session-1800000000.json", &[user("newer")]);

    let llm = FakeLlm::new(vec![text("ok")]);
    let mut agent = agent(&llm, allow(), &sessions);
    let restored = agent.resume().unwrap().unwrap();
    agent.chat("next").await.unwrap();

    assert!(restored.ends_with("session-1800000000.json"), "{restored}");
    assert_eq!(llm.messages(0)[0].content(), "newer");
}
