# Gamma

Gamma is an AI coding agent for the terminal. It talks to an OpenAI-compatible API (for example a local LLM served by llama.cpp or Ollama, OpenAI's official API, or Azure OpenAI) and keeps the conversation history across turns.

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

- **Conversation history**: every turn is sent with the previous ones, so the model remembers the conversation. A failed turn is removed from the history.
- **`/compact`**: replaces the whole conversation with a model-written summary.

## Tech Stack

- **Language**: Rust (edition 2024)
- **Async runtime**: Tokio
- **HTTP**: Reqwest
- **Serialization**: Serde
- **CLI**: Rustyline (line editing and history)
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

Type a question, for example "How do I read a file line by line in Rust?".

### Commands

| Command    | Description                                                        |
|------------|--------------------------------------------------------------------|
| `/compact` | Summarize the conversation and restart the context from the summary. |
| `/quit`    | Exit (`Ctrl+C` and `Ctrl+D` work too).                               |

## Project Layout

```
src/
  main.rs            CLI loop and commands
  user_channel.rs    Terminal output for error messages
  agent.rs           Agent: model calls and compact
  context.rs         Conversation history
  llm.rs             `Llm` trait (port to the model provider)
  openai/            OpenAI-compatible client (adapter)
tests/
  agent.rs           Agent and compact tests with a fake LLM
  openai_client.rs   OpenAI client tests against a fake HTTP server (wiremock)
```

## Configuration

The settings are constants in `src/main.rs`:

| Constant        | Meaning                                                        |
|-----------------|----------------------------------------------------------------|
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

## Next step: system prompt

Today the model receives only the conversation. Tell it who it is, where it runs and how the project works:

- add the `system` role to `Message`; the `Context` starts with the system message, and `/compact` keeps it in front of the summary;
- build the system prompt from a base persona (`"You are a coding assistant"`) followed by an `# Environment` section: working directory, platform, date, and, inside a git repository, the current branch and the number of changed files;
- if the working directory contains an `AGENTS.md` file, append its content under a `# Project instructions (AGENTS.md)` heading;
- read `AGENTS.md` from a directory passed as a parameter, so tests can use a temporary directory.
