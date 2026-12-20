use std::io::Write;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::style::Stylize;

use crate::message::ToolCall;

pub trait UserChannel: Send + Sync {
    fn print_token(&self, token: &str);
    fn print_tool(&self, output: &str);
    fn print_tool_result(&self, _call: &ToolCall, output: &str) {
        self.print_tool(output);
    }
    fn ask_permission(&self, call: &ToolCall) -> bool;
}

pub type Channel = Arc<dyn UserChannel>;

#[derive(Default)]
pub struct TerminalChannel {
    yolo_on: AtomicBool,
    tools_expanded: AtomicBool,
    last_tools: Mutex<Vec<String>>,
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

    pub fn begin_turn(&self) {
        self.last_tools
            .lock()
            .expect("tool output lock poisoned")
            .clear();
    }

    pub fn show_tools(&self, expanded: bool) {
        self.tools_expanded.store(expanded, Ordering::Relaxed);
        self.info(if expanded {
            "[Tool output expanded]"
        } else {
            "[Tool output collapsed]"
        });
        for output in self
            .last_tools
            .lock()
            .expect("tool output lock poisoned")
            .iter()
        {
            println!("{}", render_tool_output(output, expanded).dark_grey());
        }
    }
}

pub fn render_tool_output(output: &str, expanded: bool) -> String {
    if expanded {
        return output.to_string();
    }
    let mut preview = String::new();
    let mut truncated = false;
    for (index, line) in output.lines().enumerate() {
        if index == 5 {
            truncated = true;
            break;
        }
        if index > 0 {
            preview.push('\n');
        }
        if line.chars().count() > 160 {
            preview.extend(line.chars().take(157));
            preview.push_str("...");
            truncated = true;
        } else {
            preview.push_str(line);
        }
    }
    if truncated {
        preview.push_str("\n[output collapsed; /tools expand shows the last turn]");
    }
    preview
}

impl UserChannel for TerminalChannel {
    fn print_token(&self, token: &str) {
        print!("{token}");
        let _ = std::io::stdout().flush();
    }
    fn print_tool(&self, msg: &str) {
        self.last_tools
            .lock()
            .expect("tool output lock poisoned")
            .push(msg.to_string());
        println!(
            "{}",
            render_tool_output(msg, self.tools_expanded.load(Ordering::Relaxed)).dark_grey()
        );
    }

    fn print_tool_result(&self, call: &ToolCall, output: &str) {
        println!();
        self.print_tool(&format!("[{}]\n{output}", call.name));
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
