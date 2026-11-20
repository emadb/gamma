use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::style::Stylize;

use crate::message::ToolCall;

pub trait UserChannel: Send + Sync {
    fn print_token(&self, token: &str);
    fn print_tool(&self, output: &str);
    fn ask_permission(&self, call: &ToolCall) -> bool;

}

pub type Channel = Arc<dyn UserChannel>;

#[derive(Default)]
pub struct TerminalChannel {
    yolo_on: AtomicBool,
}

impl TerminalChannel {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn info(&self, msg: &str) {
        println!("{}", msg.cyan());
    }
    pub fn error(&self, msg: &str) {
        eprintln!("{}", msg.red());
    }
    pub fn set_yolo_on(&self) {
        self.yolo_on.store(true, Ordering::Relaxed);
    }
    pub fn set_yolo_off(&self) {
        self.yolo_on.store(false, Ordering::Relaxed);
    }
}

impl UserChannel for TerminalChannel {
    fn print_token(&self, token: &str) {
        print!("{token}");
        let _ = std::io::stdout().flush();
    }
    fn print_tool(&self, msg: &str) {
        println!("{}", msg.dark_grey());
    }

    fn ask_permission(&self, call: &ToolCall) -> bool {
        if self.yolo_on.load(Ordering::Relaxed) {
            return true;
        }

        let term = console::Term::stdout();
        print!(
            "{}",
            format!(
                "\nProceed with the execution of {} with these arguments: {}? [y/N]",
                call.name, call.arguments
            )
            .bold()
            .yellow()
        );
        let _ = std::io::stdout().flush();

        match term.read_char() {
            Ok(c) => {
                let _ = term.write_line(&c.to_string());
                c == 'y'
            }
            _ => false,
        }
    }
}
