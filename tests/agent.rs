use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use gamma::{Agent, Completion, Llm, Message};

const SYSTEM_PROMPT: &str = "system prompt";

#[derive(Clone, Default)]
struct FakeLlm {
    replies: Arc<Mutex<VecDeque<anyhow::Result<Completion>>>>,
    requests: Arc<Mutex<Vec<Vec<Message>>>>,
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
        self.requests.lock().unwrap()[request].clone()
    }
}

#[async_trait(?Send)]
impl Llm for FakeLlm {
    async fn send(&self, messages: &[Message]) -> anyhow::Result<Completion> {
        self.requests.lock().unwrap().push(messages.to_vec());

        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("the fake LLM has no more replies")
    }
}

fn text(content: &str) -> anyhow::Result<Completion> {
    Ok(Completion {
        content: content.to_string(),
    })
}

fn agent(llm: &FakeLlm) -> Agent {
    Agent::new(Box::new(llm.clone()), SYSTEM_PROMPT)
}

fn roles(messages: &[Message]) -> Vec<&'static str> {
    messages
        .iter()
        .map(|m| match m {
            Message::System { .. } => "system",
            Message::User { .. } => "user",
            Message::Assistant { .. } => "assistant",
        })
        .collect()
}

#[tokio::test]
async fn reply_is_returned() {
    let llm = FakeLlm::new(vec![text("hello")]);
    let mut agent = agent(&llm);

    let reply = agent.chat("hi").await.unwrap();

    assert_eq!(reply, "hello");
    assert_eq!(llm.request_count(), 1);

    let messages = llm.messages(0);
    assert_eq!(roles(&messages), ["system", "user"]);
    assert_eq!(messages[0].content(), SYSTEM_PROMPT);
    assert_eq!(messages[1].content(), "hi");
}

#[tokio::test]
async fn second_turn_sees_the_first_one() {
    let llm = FakeLlm::new(vec![text("hello"), text("fine")]);
    let mut agent = agent(&llm);

    agent.chat("hi").await.unwrap();
    agent.chat("how are you?").await.unwrap();

    let messages = llm.messages(1);
    assert_eq!(roles(&messages), ["system", "user", "assistant", "user"]);
    assert_eq!(messages[2].content(), "hello");
    assert_eq!(messages[3].content(), "how are you?");
}

#[tokio::test]
async fn failed_turn_is_removed_from_the_history() {
    let llm = FakeLlm::new(vec![Err(anyhow::anyhow!("server down")), text("hello")]);
    let mut agent = agent(&llm);

    let error = agent.chat("first").await.unwrap_err();
    assert_eq!(error.to_string(), "server down");

    agent.chat("second").await.unwrap();

    let messages = llm.messages(1);
    assert_eq!(roles(&messages), ["system", "user"]);
    assert_eq!(messages[1].content(), "second");
}

#[tokio::test]
async fn compact_replaces_the_history_with_the_summary() {
    let llm = FakeLlm::new(vec![text("hello"), text("the summary"), text("after")]);
    let mut agent = agent(&llm);

    agent.chat("hi").await.unwrap();
    agent.compact().await.unwrap();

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
    let mut agent = agent(&llm);

    agent.chat("hi").await.unwrap();
    agent.compact().await.unwrap_err();
    agent.chat("next").await.unwrap();

    assert_eq!(
        roles(&llm.messages(2)),
        ["system", "user", "assistant", "user"]
    );
}
