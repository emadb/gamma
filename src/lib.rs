mod agent;
mod context;
mod highlighter;
mod llm;
mod message;
mod openai;
mod session_store;
mod skills;
mod system_prompt;
pub mod tools;
mod user_channel;

pub use agent::Agent;
pub use highlighter::PromptHelper;
pub use llm::Llm;
pub use message::{Completion, Message, ToolCall};
pub use openai::client::Client;
pub use session_store::{SessionInfo, SessionStore};
pub use skills::{
    SKILLS_DIR, SkillSpec, get_skill, load_skills, parse_skill_command, skill_prompt,
};
pub use system_prompt::build_system_prompt;
pub use user_channel::{Channel, TerminalChannel, UserChannel, render_tool_output};
