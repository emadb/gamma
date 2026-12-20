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

`git diff 03-context 04-system-prompt` shows exactly what a step adds. On each step branch, the "Next step" section at the end of the README describes the exercise for the following step. `09-colors` is the last step; `main` continues beyond it with features that the steps do not cover, so it has no "Next step" section.

## Features

- **Streaming**: the model's answer is printed token by token as it arrives (server-sent events).
- **Colored terminal UI**: the `Γ` prompt, user input, info, errors and approval requests use distinct colors.
- **Prompt completion**: `Tab` completes slash commands and skill names. Type `@` followed by part of a filename and press `Tab` to fuzzy-search project files; the selected reference is inserted as a plain relative path. Hidden files and ignored files are excluded.
- **Expandable tool output**: tool results show their tool name and a compact preview by default. `/tools expand` replays the last turn's full displayed results and expands future results; `/tools collapse` returns to compact previews. This does not change the output sent to the model.
- **Session browser**: `/sessions` lists saved sessions newest first with the first prompt and message count; `/resume` lets you choose one without losing the original session file.
- **File system tools**: list, read, write and edit files.
- **Search**: ripgrep-style search across the project (respects `.gitignore`).
- **Web pages**: `web_fetch` downloads a page (documentation, README, API reference); HTML is converted to Markdown, other content is returned as is.
- **Shell execution**: run shell commands non-interactively (no stdin, no pager, no colors), with a 60-second timeout that kills the command and every process it started.
- **Project sandbox**: the file tools resolve every path against the working directory and refuse paths that point outside it (for example `../secret.txt`).
- **Approval before every write**: read-only tools (`list_files`, `read_file`, `grep`) run without asking. The agent asks for confirmation (`y/N`) before `write_file`, `edit_files`, `shell_command` and `web_fetch`. `/yolo on` skips the confirmation and approves every call until `/yolo off`.
- **Environment**: the system prompt always includes an *Environment* section (working directory, platform, date, git branch and number of changed files).
- **Project instructions**: if an `AGENTS.md` file exists in the working directory, its content is appended to the system prompt.
- **Skills**: task-specific instructions loaded from `.gamma/skills/` (see [Skills](#skills)).
- **Context management**:
  - token usage is tracked after every model response; when the server does not report usage, it is estimated as one token every 4 characters of history;
  - a tool output longer than 20,000 characters is truncated (first quarter and last three quarters are kept) and the full output is saved to `.gamma/tool-output/<call-id>.txt`, so the model can read it with `read_file`;
  - when usage exceeds 80% of the context size, old tool outputs are pruned (the 10 most recent messages are kept intact);
  - `/compact` replaces the whole conversation with a model-written summary.
- **Sessions**: the conversation is saved after every turn to `.gamma/sessions/`; resume a selected session or use `/resume latest` for the most recent one.
- **Tool loop limit**: a single turn stops after 50 tool iterations; send another message to continue.
- **Errors the model can act on**: an unknown tool name returns the list of available tools, and invalid arguments return the expected JSON schema.

## Tech Stack

- **Language**: Rust (edition 2024)
- **Async runtime**: Tokio
- **HTTP**: Reqwest
- **Serialization**: Serde / Schemars
- **Search**: `grep` and `ignore` crates (the ripgrep libraries)
- **HTML to Markdown**: `htmd`
- **Streaming**: `reqwest-sse`, `tokio-stream`
- **CLI**: Rustyline (line editing and history), Console, Crossterm (colors)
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
| `/help` | Show commands and input shortcuts. |
| `/compact` | Summarize the conversation and restart the context from the summary. |
| `/sessions` | List saved sessions with IDs, prompt previews and message counts. |
| `/resume` | List sessions and select a number; Enter or Ctrl+C cancels. |
| `/resume <id>` | Restore a session ID from `/sessions` (without the `.json` suffix). |
| `/resume latest` | Restore the most recent session. |
| `/tools` or `/tools expand` | Replay the last turn's tool results and expand future results. |
| `/tools collapse` | Replay compact previews and collapse future results (the default). |
| `/skill <name> [prompt]` | Run a skill explicitly, with an optional prompt (see [Skills](#skills)). |
| `/yolo on` | Approve every tool call without asking (use with care: shell commands run unchecked). |
| `/yolo off` | Ask for approval before every tool call again (the default).       |
| `/quit`    | Exit (`Ctrl+C` and `Ctrl+D` work too).                               |

### Interactive UX

Press `Tab` to complete a slash command or a name after `/skill `. For file references, type for example `Read @srcma` and press `Tab`: Gamma matches the query characters in order against relative paths. Multiple matches use Rustyline's completion menu. Paths containing whitespace are excluded to avoid inserting ambiguous references. Completion inserts only a path, not file contents; the agent can read it with its normal tools.

Tool previews show at most five lines, with at most 160 characters per line. Use `/tools expand` after a turn to inspect its results, including errors. Results longer than the existing 20,000-character context limit still point to the saved full output. Expansion is a scrollback replay, not an in-place fullscreen toggle.

The session picker shows the first user prompt (up to 80 characters), not the complete transcript. Selecting a session continues its history in the current run's session file, leaving the source intact. Existing JSON sessions remain compatible; unreadable or malformed sessions are reported explicitly.

### Multi-line input

`Enter` sends the prompt. `Alt+Enter` (`Option+Enter` on macOS, with Option set to act as Meta/Esc+) and `Ctrl+J` insert a newline, so a prompt can be split into sections.

Most terminals send the same byte for `Enter` and `Shift+Enter`, so Gamma cannot tell them apart by itself. To use `Shift+Enter` for a newline, map it in the terminal to send a line feed (`\n`, the same byte as `Ctrl+J`):

| Terminal | Configuration |
|----------|---------------|
| iTerm2 | Settings → Profiles → Keys → Key Mappings → `+`: shortcut `Shift+Return`, action "Send Text with 'vim' Special Chars", text `\n` |
| Ghostty | `keybind = shift+enter=text:\n` |
| kitty | `map shift+enter send_text all \n` |
| WezTerm | `{ key = "Enter", mods = "SHIFT", action = wezterm.action.SendString("\n") }` in `config.keys` |
| Alacritty | `[keyboard]` `bindings = [{ key = "Enter", mods = "Shift", chars = "\n" }]` |
| VS Code terminal | `keybindings.json`: `{ "key": "shift+enter", "command": "workbench.action.terminal.sendSequence", "args": { "text": "\n" }, "when": "terminalFocus" }` |

macOS Terminal.app cannot remap `Shift+Enter`; use `Ctrl+J` or `Option+Enter` (Settings → Profiles → Keyboard → "Use Option as Meta key").

## Tools

| Tool            | Approval | Description                                                              |
|-----------------|----------|--------------------------------------------------------------------------|
| `list_files`    | no       | Tree-like listing of a directory, capped at 500 entries.                 |
| `read_file`     | no       | Read a file as numbered lines. `offset` and `limit` select a range; at most 2000 lines per call. |
| `grep`          | no       | Search a regular expression across files, capped at 200 matches; paths are relative to the project. |
| `write_file`    | yes      | Create or overwrite a file, creating missing parent directories.        |
| `edit_files`    | yes      | Replace an exact snippet of text; the snippet must be unique in the file. |
| `shell_command` | yes      | Run a shell command (60-second timeout).                                 |
| `web_fetch`     | yes      | Fetch an `http`/`https` URL (30-second timeout, at most 5 redirects). HTML is converted to Markdown, other content types are returned unchanged; HTTP errors are reported as errors. |

The file tools take a `path` argument relative to the project root.

`web_fetch` asks for approval because a request can send data out (for example a URL that contains a secret read from the project). It does not yet block local or private addresses (`localhost`, LAN hosts, cloud metadata endpoints), so check the URL before approving.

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

`/skill <name> [prompt]` runs a skill explicitly: Gamma reads its `SKILL.md` again, and sends the model one message with the skill's instructions (without the front matter), its directory and the text after the name, if any. Without a name, or with an unknown one, Gamma prints the available skills and sends nothing.

## Project Layout

```
src/
  main.rs            CLI loop and commands
  lib.rs             Library crate root: module list and public exports
  message.rs         `Message`, `ToolCall` and `Completion` types
  user_channel.rs    `UserChannel` trait (port to the user) and its terminal adapter:
                     streamed tokens, tool approval prompt, info and error messages
  highlighter.rs     Rustyline helper: prompt colors, command/skill and fuzzy file completion
  agent.rs           Agent loop: model calls, tool execution, compact, resume
  context.rs         Conversation history, token tracking, pruning
  session_store.rs   Session persistence, listing and selection in .gamma/sessions/
  system_prompt.rs   System prompt built from AGENTS.md and skills
  skills.rs          SKILL.md discovery and parsing, `/skill` command parsing and message
  llm.rs             `Llm` trait (port to the model provider)
  openai/            OpenAI-compatible streaming client (adapter)
  tools/             Tool trait, registry, path resolution and tool implementations
tests/
  agent.rs           Agent loop, compact and session tests with a fake LLM
  tools.rs           Tool tests on a temporary directory
  web_fetch.rs       web_fetch tests against a fake HTTP server (wiremock)
  openai_client.rs   OpenAI client tests against a fake HTTP server (wiremock)
  system_prompt.rs   AGENTS.md and skills in the system prompt
  skills.rs          `/skill` command parsing and the explicit skill message
  ux.rs              Prompt completion, tool previews and session browser tests
  common/            Shared test helpers (temporary directory)
```

Tests never touch the repo's `.gamma/` directory: sessions, `AGENTS.md` and skills are read from a temporary directory passed to `SessionStore::new`, `load_skills` and `build_system_prompt`.

## Configuration

The settings are constants in `src/main.rs`:

| Constant        | Meaning                                                        |
|-----------------|----------------------------------------------------------------|
| `SYSTEM_PROMPT` | Base system prompt: how to work, verification, safety and communication rules. |
| `CONTEXT_SIZE`  | Model context size in tokens (`32000`); pruning starts at 80%. |
| `LLM_URL`       | Base URL of the OpenAI-compatible API, ending with `/v1/`.     |
| `MODEL_NAME`    | Model (or Azure deployment) name sent in every request.        |
| `SESSIONS_DIR`  | Directory where sessions are saved (`.gamma/sessions`).        |

`main.rs` contains two ready-made pairs of `LLM_URL` / `MODEL_NAME`, one for Azure OpenAI and one for a local server (`http://localhost:8080/v1/`, model `gemma-4`); comment out the one you do not use.

| Environment variable | Meaning                                                              |
|----------------------|----------------------------------------------------------------------|
| `API_KEY`            | Optional. When set, it is sent as `Authorization: Bearer <API_KEY>`. |

## Development

```bash
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
```
