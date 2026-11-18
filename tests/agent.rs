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
        })
        .collect()
}

#[tokio::test]
async fn reply_is_returned() {
    let llm = FakeLlm::new(vec![text("hello")]);
    let agent = agent(&llm);

    let reply = agent.chat("hi").await.unwrap();

    assert_eq!(reply, "hello");
    assert_eq!(llm.request_count(), 1);

    let messages = llm.messages(0);
    assert_eq!(roles(&messages), ["system", "user"]);
    assert_eq!(messages[0].content(), SYSTEM_PROMPT);
    assert_eq!(messages[1].content(), "hi");
}

#[tokio::test]
async fn each_turn_is_independent() {
    let llm = FakeLlm::new(vec![text("hello"), text("fine")]);
    let agent = agent(&llm);

    agent.chat("hi").await.unwrap();
    agent.chat("how are you?").await.unwrap();

    let messages = llm.messages(1);
    assert_eq!(roles(&messages), ["system", "user"]);
    assert_eq!(messages[1].content(), "how are you?");
}

#[tokio::test]
async fn error_is_returned() {
    let llm = FakeLlm::new(vec![Err(anyhow::anyhow!("server down"))]);
    let agent = agent(&llm);

    let error = agent.chat("hi").await.unwrap_err();

    assert_eq!(error.to_string(), "server down");
}
