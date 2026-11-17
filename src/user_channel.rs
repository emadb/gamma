use std::io::Write;
use std::sync::Arc;

use crossterm::style::Stylize;

use crate::message::ToolCall;

pub trait UserChannel: Send + Sync {
    fn print_token(&self, token: &str);
    fn ask_permission(&self, call: &ToolCall) -> bool;
}

pub type Channel = Arc<dyn UserChannel>;

pub struct TerminalChannel;

impl TerminalChannel {
    pub fn info(&self, msg: &str) {
        println!("{}", msg.cyan());
    }
    pub fn error(&self, msg: &str) {
        eprintln!("{}", msg.red());
    }
}

impl UserChannel for TerminalChannel {
    fn print_token(&self, token: &str) {
        print!("{token}");
        let _ = std::io::stdout().flush();
    }

    fn ask_permission(&self, call: &ToolCall) -> bool {
        let term = console::Term::stdout();
        print!(
            "{}",
            format!(
                "Proceed with the execution of {} with these arguments: {}? [y/N]",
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
