use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use gamma::tools::{Tool, ToolRegistry, ToolSpec};
use gamma::{Agent, Channel, Completion, Llm, Message, ToolCall, UserChannel};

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
    async fn send(&self, messages: &[Message], tools: &[ToolSpec]) -> anyhow::Result<Completion> {
        self.requests.lock().unwrap().push(Request {
            messages: messages.to_vec(),
            tools: tools.iter().map(|t| t.name.clone()).collect(),
        });

        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("the fake LLM has no more replies")
    }
}

struct FakeUi {
    approve: bool,
    seen: Mutex<Vec<(String, String)>>,
}

impl FakeUi {
    fn new(approve: bool) -> Arc<Self> {
        Arc::new(Self {
            approve,
            seen: Mutex::default(),
        })
    }
}

impl UserChannel for FakeUi {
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
    reply.map(|c| Completion { total_tokens, ..c })
}

fn completion(content: &str, tool_calls: Vec<ToolCall>) -> anyhow::Result<Completion> {
    Ok(Completion {
        content: content.to_string(),
        tool_calls,
        total_tokens: 0,
    })
}

fn agent(llm: &FakeLlm, ui: Channel) -> Agent {
    let mut tools = ToolRegistry::new();
    tools.register(Echo);
    tools.register(Fail);

    Agent::new(
        Box::new(llm.clone()),
        ui,
        SYSTEM_PROMPT,
        tools,
        CONTEXT_SIZE,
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
    let mut agent = agent(&llm, allow());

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
    let mut agent = agent(&llm, allow());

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
    let mut agent = agent(&llm, ui.clone());

    agent.chat("run echo").await.unwrap();

    assert_eq!(
        *ui.seen.lock().unwrap(),
        [("echo".to_string(), "{}".to_string())]
    );
}

#[tokio::test]
async fn denied_tool_is_not_executed() {
    let llm = FakeLlm::new(vec![tool_call("call-1", "echo", "{}"), text("ok")]);
    let mut agent = agent(&llm, deny());

    agent.chat("run echo").await.unwrap();

    assert_eq!(
        tool_outputs(&llm.messages(1)),
        [(
            "call-1".to_string(),
            "User has blocked the execution".to_string()
        )]
    );
}

#[tokio::test]
async fn unknown_tool_is_reported_with_the_call_id() {
    let llm = FakeLlm::new(vec![tool_call("call-7", "missing", "{}"), text("ok")]);
    let mut agent = agent(&llm, allow());

    agent.chat("run missing").await.unwrap();

    assert_eq!(
        tool_outputs(&llm.messages(1)),
        [("call-7".to_string(), "Unknown tool: missing".to_string())]
    );
}

#[tokio::test]
async fn iteration_limit_keeps_the_work_in_the_history() {
    let mut replies: Vec<_> = (0..10)
        .map(|i| tool_call(&format!("call-{i}"), "echo", "{}"))
        .collect();
    replies.push(text("continued"));

    let llm = FakeLlm::new(replies);
    let mut agent = agent(&llm, allow());

    let notice = agent.chat("loop").await.unwrap();
    assert!(
        notice.contains("stopped after 10 tool iterations"),
        "{notice}"
    );
    assert_eq!(llm.request_count(), 10);

    let reply = agent.chat("continue").await.unwrap();
    assert_eq!(reply, "continued");

    let messages = llm.messages(10);
    assert_eq!(messages.len(), 23);
    assert_eq!(tool_outputs(&messages).len(), 10);
}

#[tokio::test]
async fn failed_turn_is_removed_from_the_history() {
    let llm = FakeLlm::new(vec![
        tool_call("call-1", "echo", "{}"),
        Err(anyhow::anyhow!("server down")),
        text("hello"),
    ]);
    let mut agent = agent(&llm, allow());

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
    let mut agent = agent(&llm, allow());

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
async fn failed_compact_keeps_the_history() {
    let llm = FakeLlm::new(vec![
        text("hello"),
        Err(anyhow::anyhow!("server down")),
        text("after"),
    ]);
    let mut agent = agent(&llm, allow());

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
    let mut agent = agent(&llm, allow());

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
    let mut agent = agent(&llm, allow());

    let reply = agent.chat("run fail").await.unwrap();

    assert_eq!(reply, "sorry");
    assert_eq!(
        tool_outputs(&llm.messages(1)),
        [("call-1".to_string(), "disk full".to_string())]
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
    let mut agent = agent(&llm, allow());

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
