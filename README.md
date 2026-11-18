# Gamma

Gamma is an AI coding agent for the terminal. It talks to an OpenAI-compatible API (for example a local LLM served by llama.cpp or Ollama, OpenAI's official API, or Azure OpenAI). Each prompt is answered on its own: the agent does not remember earlier turns yet.

## Workshop

This repository is the base of a workshop where you build a coding agent from scratch, one feature at a time. Each step has a branch that contains all the features up to and including that step:

| Branch | Feature added |
|--------|---------------|
| `01-chat` | One prompt in, one reply out, through an OpenAI-compatible API |
| `02-loop` | The REPL loop |
| `03-system-prompt` | System prompt and `AGENTS.md` project instructions |
| `04-context` | Conversation history and `/compact` |
| `05-tools` | Tools, approval, the agent loop, token tracking and pruning |
| `06-session` | Sessions saved after every turn, `/resume` |
| `07-stream` | Token streaming |
| `08-skill` | Skills |
| `09-colors` | Colored terminal UI (same code as `main`) |

If you fall behind, save your work and switch to the branch of the last completed step:

```bash
git switch -c my-work        # keep your changes on a branch of your own (or: git stash)
git switch 04-context
```

`git diff 03-system-prompt 04-context` shows exactly what a step adds. The "Next step" section at the end of this README describes the exercise for the following step.

## Features

- **Project instructions**: if an `AGENTS.md` file exists in the working directory, its content is appended to the system prompt.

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
| `/quit`    | Exit (`Ctrl+C` and `Ctrl+D` work too).                               |

## Project Layout

```
src/
  main.rs            CLI loop and commands
  user_channel.rs    Terminal output for error messages
  agent.rs           Agent: sends the system prompt and the user prompt to the model
  system_prompt.rs   System prompt built from AGENTS.md
  llm.rs             `Llm` trait (port to the model provider)
  openai/            OpenAI-compatible client (adapter)
tests/
  agent.rs           Agent tests with a fake LLM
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
| `LLM_URL`       | Base URL of the OpenAI-compatible API, ending with `/v1/`.     |
| `MODEL_NAME`    | Model (or Azure deployment) name sent in every request.        |

`main.rs` contains two ready-made pairs of `LLM_URL` / `MODEL_NAME`, one for Azure OpenAI and one for a local server (`http://localhost:8080/v1/`, model `gemma-4`); comment out the one you do not use.

| Environment variable | Meaning                                                              |
|----------------------|----------------------------------------------------------------------|
| `API_KEY`            | Optional. When set, it is sent as `Authorization: Bearer <API_KEY>`. |

## Development

```bash
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
```

## Next step: context

Today every prompt is sent alone, so the model forgets the previous turns. Keep the conversation:

- a `Context` that holds the history: the system prompt, then every user and assistant message (add the `assistant` role to `Message`);
- send the whole history on every turn, and append the reply to it;
- if a turn fails, remove its user message from the history;
- a `/compact` command that asks the model to summarize the conversation and restarts the history from that summary.
