#[derive(Default)]
pub struct TerminalChannel;

impl TerminalChannel {
    pub fn new() -> Self {
        Self
    }
    pub fn error(&self, msg: &str) {
        eprintln!("{msg}");
    }
}
