# Gamma

Gamma is an AI coding agent for the terminal. It talks to an OpenAI-compatible API (for example a local LLM served by llama.cpp or Ollama, or OpenAI's official API) and uses a set of tools to read, search and edit your codebase and to run shell commands.

## Features

- **File system tools**: list, read, write and edit files.
- **Search**: ripgrep-style search across the project (respects `.gitignore`).
- **Shell execution**: run shell commands, with a 60-second timeout.
- **Approval before every tool call**: the agent asks for confirmation (`y/N`) before executing any tool.
- **Project instructions**: if an `AGENTS.md` file exists in the working directory, its content is appended to the system prompt.
- **Skills**: task-specific instructions loaded from `.gamma/skills/` (see [Skills](#skills)).
- **Context management**:
  - token usage is tracked after every model response;
  - when usage exceeds 80% of the context size, old tool outputs are pruned (the 10 most recent messages are kept intact);
  - `/compact` replaces the whole conversation with a model-written summary.
- **Sessions**: the conversation is saved after every turn to `.gamma/sessions/`, and `/resume` restores the most recent session.
- **Tool loop limit**: a single turn stops after 10 tool iterations; send another message to continue.

## Tech Stack

- **Language**: Rust (edition 2024)
- **Async runtime**: Tokio
- **HTTP**: Reqwest
- **Serialization**: Serde / Schemars
- **Search**: `grep` and `ignore` crates (the ripgrep libraries)
- **CLI**: Rustyline (line editing and history), Console

## Getting Started

### Prerequisites

- Rust and Cargo installed ([rustup.rs](https://rustup.rs/))
- An OpenAI-compatible API server listening at `http://localhost:8080/v1/`

### Installation

```bash
git clone <repository-url>
cd gamma
cargo build --release
```

### Running the Agent

Start your API server, then run the agent from the directory of the project you want to work on:

```bash
cargo run
```

Type a request, for example "List the files in the src directory" or "Add a new function to main.rs".

### Commands

| Command    | Description                                                        |
|------------|--------------------------------------------------------------------|
| `/compact` | Summarize the conversation and restart the context from the summary. |
| `/resume`  | Restore the most recent session saved in `.gamma/sessions/`.        |
| `/quit`    | Exit (`Ctrl+C` and `Ctrl+D` work too).                               |

## Tools

| Tool            | Description                                                              |
|-----------------|--------------------------------------------------------------------------|
| `list_files`    | Tree-like listing of a directory, capped at 500 entries.                 |
| `read_file`     | Read a file as numbered lines, capped at 2000 lines.                     |
| `write_file`    | Create or overwrite a file.                                              |
| `edit_files`    | Replace an exact snippet of text; the snippet must be unique in the file. |
| `grep`          | Search a string or regular expression across files.                     |
| `shell_command` | Run a shell command (60-second timeout).                                 |

## Skills

A skill is a directory under `.gamma/skills/` that contains a `SKILL.md` file with a YAML front matter:

```markdown
---
name: code-review
description: Review the changes since a fixed point ...
---

Instructions for the task...
```

At startup Gamma lists every skill's name, description and path in the system prompt. When a request matches a skill's description, the model reads the `SKILL.md` with `read_file` and follows it. Files referenced inside a skill are relative to the skill's directory.

## Project Layout

```
src/
  main.rs            CLI loop, commands and tool approval prompt
  agent.rs           Agent loop: model calls, tool execution, compact, resume
  context.rs         Conversation history, token tracking, pruning
  session_store.rs   Session persistence in .gamma/sessions/
  system_prompt.rs   System prompt built from AGENTS.md and skills
  skills.rs          SKILL.md discovery and parsing
  llm.rs             `Llm` trait (port to the model provider)
  openai/            OpenAI-compatible client (adapter)
  tools/             Tool trait, registry and tool implementations
tests/
  agent.rs           Agent loop, compact and session tests with a fake LLM
  tools.rs           Tool tests on a temporary directory
  openai_client.rs   OpenAI client tests against a fake HTTP server (wiremock)
  system_prompt.rs   AGENTS.md and skills in the system prompt
  common/            Shared test helpers (temporary directory)
```

Tests never touch the repo's `.gamma/` directory: sessions, `AGENTS.md` and skills are read from a temporary directory passed to `SessionStore::new` and `build_system_prompt`.

## Configuration

The settings are constants in `src/main.rs`:

| Constant        | Default                         | Meaning                                  |
|-----------------|---------------------------------|------------------------------------------|
| `SYSTEM_PROMPT` | `"You are an expert javascript developer"` | Base persona of the agent.   |
| `CONTEXT_SIZE`  | `32000`                         | Model context size in tokens; pruning starts at 80%. |
| `LLM_URL`       | `http://localhost:8080/v1/`     | Base URL of the OpenAI-compatible API.   |

## Development

```bash
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
```
