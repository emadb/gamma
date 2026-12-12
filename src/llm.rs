use async_trait::async_trait;

use crate::message::{Completion, Message};

#[async_trait(?Send)]
pub trait Llm: Send + Sync {
    async fn send(&self, messages: &[Message]) -> anyhow::Result<Completion>;
}
