//! End-to-end tests of the agent loop with a fake LLM.
//! The tests observe the agent through the requests that the model receives.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use gamma::tools::{Tool, ToolRegistry, ToolSpec};
use gamma::{Agent, ApproveFn, Completion, Llm, Message, ToolCall, Usage};

const SYSTEM_PROMPT: &str = "system prompt";
const CONTEXT_SIZE: u32 = 32000;

struct Request {
    messages: Vec<Message>,
    tools: Vec<String>,
}

/// Returns the prepared replies in order and records each request.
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

#[async_trait]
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

/// Returns its arguments as output.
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

fn completion(content: &str, tool_calls: Vec<ToolCall>) -> anyhow::Result<Completion> {
    Ok(Completion {
        message: Message::Assistant {
            content: content.to_string(),
            tool_calls,
        },
        usage: Usage { total_tokens: 0 },
    })
}

fn agent(llm: &FakeLlm, approve: ApproveFn) -> Agent {
    let mut tools = ToolRegistry::new();
    tools.register(Echo);

    Agent::new(
        Box::new(llm.clone()),
        approve,
        SYSTEM_PROMPT,
        tools,
        CONTEXT_SIZE,
    )
}

fn allow() -> ApproveFn {
    Box::new(|_| true)
}

fn deny() -> ApproveFn {
    Box::new(|_| false)
}

/// The tool outputs in a request, as (tool_call_id, content).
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
    assert_eq!(llm.tools(0), ["echo"]);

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
    let seen = Arc::new(Mutex::new(Vec::new()));
    let recorder = Arc::clone(&seen);
    let approve: ApproveFn = Box::new(move |call| {
        recorder
            .lock()
            .unwrap()
            .push((call.name.clone(), call.arguments.clone()));
        true
    });

    let llm = FakeLlm::new(vec![tool_call("call-1", "echo", "{}"), text("done")]);
    let mut agent = agent(&llm, approve);

    agent.chat("run echo").await.unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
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

    // system + user + 10 * (assistant + tool) + user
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

    // The summary request has the full history and no tools.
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
