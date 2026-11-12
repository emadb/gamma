# Gamma

Gamma is an AI agent designed to assist with development tasks, specifically development. It integrates with an OpenAI-compatible API (e.g., Local LLMs via Ollama, or OpenAI's official API) to perform file operations, execute shell commands, and interact with your codebase.

## Features

- **File System Interaction**: Read, write, and list files.
- **Search Capabilities**: Integrated `grep` functionality to find patterns across the project.
- **Shell Execution**: Ability to run shell commands.
- **Code Editing**: Targeted tool for modifying file content.
- **Interactive CLI**: A clean command-line interface for real-time interaction.

## Tech Stack

- **Language**: Rust
- **Async Runtime**: Tokio
- **Networking**: Reqwest
- **Serialization**: Serde / Schemars

## Getting Started

### Prerequisites

- Rust and Cargo installed ([rustup.rs](https://rustup.rs/))
- An OpenAI-compatible API server (e.g., running at `http://localhost:8080/v1/`)

### Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd gamma
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

### Running the Agent

Ensure your API server is running, then execute the binary:

```bash
cargo run
```

Type your request (e.g., "List the files in the src directory" or "Edit the main.rs file to add a new function"). Type `/quit` to exit.

## Tool Registry

The agent is equipped with the following tools:

- `Ls`: List directory contents.
- `ReadFile`: Read contents of a specific file.
- `WriteFile`: Write content to a file (overwrites existing).
- `Grep`: Search for strings using grep.
- `ShellCommand`: Execute arbitrary shell commands.
- `Edit`: Replace specific snippets of text in files.

## Configuration

The system prompt is currently set to:
`"You are an expert javascript developer"`

You can modify this in `src/main.rs` to change the agent's persona or expertise.
