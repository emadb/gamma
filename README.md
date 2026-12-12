# Gamma

Gamma is an AI coding agent for the terminal. It talks to an OpenAI-compatible API (for example a local LLM served by llama.cpp or Ollama, OpenAI's official API, or Azure OpenAI) and uses a set of tools to read, search and edit your codebase and to run shell commands.

## Workshop

This repository is the base of a workshop where you build a coding agent from scratch, one feature at a time. Each step has a branch that contains all the features up to and including that step:

| Branch | Feature added |
|--------|---------------|
| `01-chat` | One prompt in, one reply out, through an OpenAI-compatible API |
| `02-loop` | The REPL loop |
| `03-context` | Conversation history and `/compact` |
| `04-system-prompt` | System prompt with the environment and `AGENTS.md` project instructions |
| `05-tools` | Tools, approval, the agent loop, token tracking and pruning |
| `06-session` | Sessions saved after every turn, `/resume` |
| `07-stream` | Token streaming |
| `08-skill` | Skills |
| `09-colors` | Colored terminal UI |

If you fall behind, save your work and switch to the branch of the last completed step:

```bash
git switch -c my-work        # keep your changes on a branch of your own (or: git stash)
git switch 04-system-prompt
```

`git diff 03-context 04-system-prompt` shows exactly what a step adds. The "Next step" section at the end of this README describes the exercise for the following step.

## Features

- **File system tools**: list, read, write and edit files.
- **Search**: ripgrep-style search across the project (respects `.gitignore`).
- **Shell execution**: run shell commands, with a 60-second timeout.
- **Approval before every tool call**: the agent asks for confirmation (`y/N`) before executing any tool.
- **System prompt**: a base persona plus an `# Environment` section (working directory, platform, date, git branch and number of changed files); if an `AGENTS.md` file exists in the working directory, its content is appended as project instructions.
- **Context management**:
  - token usage is tracked after every model response;
  - when usage exceeds 80% of the context size, old tool outputs are pruned (the 10 most recent messages are kept intact);
  - `/compact` replaces the whole conversation with a model-written summary.
- **Tool loop limit**: a single turn stops after 10 tool iterations; send another message to continue.

## Tech Stack

- **Language**: Rust (edition 2024)
- **Async runtime**: Tokio
- **HTTP**: Reqwest
- **Serialization**: Serde / Schemars
- **Search**: `grep` and `ignore` crates (the ripgrep libraries)
- **CLI**: Rustyline (line editing and history), Console
- **Tests**: Wiremock (fake HTTP server)

## Getting Started

### Prerequisites

- Rust and Cargo installed ([rustup.rs](https://rustup.rs/))
- An OpenAI-compatible API endpoint: a local server (for example `http://localhost:8080/v1/`) or a hosted one such as Azure OpenAI
- For a hosted provider, an API key in the `API_KEY` environment variable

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

For a provider that requires authentication, export the key first; it is sent as a `Bearer` token:

```bash
export API_KEY=<your-key>
cargo run
```

Type a request, for example "List the files in the src directory" or "Add a new function to main.rs".

### Commands

| Command    | Description                                                        |
|------------|--------------------------------------------------------------------|
| `/compact` | Summarize the conversation and restart the context from the summary. |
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

## Project Layout

```
src/
  main.rs            CLI loop and commands
  user_channel.rs    `UserChannel` trait (port to the user) and its terminal adapter:
                     tool approval prompt, info and error messages
  agent.rs           Agent loop: model calls, tool execution, compact
  context.rs         Conversation history, token tracking, pruning
  system_prompt.rs   System prompt built from AGENTS.md
  llm.rs             `Llm` trait (port to the model provider)
  openai/            OpenAI-compatible client (adapter)
  tools/             Tool trait, registry and tool implementations
tests/
  agent.rs           Agent loop and compact tests with a fake LLM
  tools.rs           Tool tests on a temporary directory
  openai_client.rs   OpenAI client tests against a fake HTTP server (wiremock)
  system_prompt.rs   AGENTS.md in the system prompt
  common/            Shared test helpers (temporary directory)
```

Tests never touch the repo's files: `AGENTS.md` is read from a temporary directory passed to `build_system_prompt`.

## Configuration

The settings are constants in `src/main.rs`:

| Constant        | Meaning                                                        |
|-----------------|----------------------------------------------------------------|
| `SYSTEM_PROMPT` | Base persona of the agent (`"You are a coding assistant"`). |
| `CONTEXT_SIZE`  | Model context size in tokens (`32000`); pruning starts at 80%. |
| `LLM_URL`       | Base URL of the OpenAI-compatible API, ending with `/v1/`.     |
| `MODEL_NAME`    | Model (or Azure deployment) name sent in every request.        |

`main.rs` contains two ready-made pairs of `LLM_URL` / `MODEL_NAME`, one for Azure OpenAI and one for a local server (`http://localhost:8080/v1/`, model `gemma-4`, the active one); comment out the one you do not use.

| Environment variable | Meaning                                                              |
|----------------------|----------------------------------------------------------------------|
| `API_KEY`            | Optional. When set, it is sent as `Authorization: Bearer <API_KEY>`. |

## Development

```bash
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
```

## Next step: sessions

When the agent exits, the conversation is lost. Save it and let the user restore it:

- after every turn, write the whole history as JSON to `.gamma/sessions/session-<unix timestamp>.json` (derive `Serialize`/`Deserialize` on `Message` and `ToolCall`);
- add a `/resume` command that loads the most recent session file and replaces the current history with it;
- keep the sessions directory injectable, so tests can use a temporary directory instead of the repo's `.gamma/`.
