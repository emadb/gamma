//! End-to-end tests of the OpenAI-compatible client against a fake HTTP server.

use gamma::tools::ToolSpec;
use std::sync::Mutex;

use gamma::{Client, Completion, Llm, Message, ToolCall};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn server_replying(response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(response)
        .mount(&server)
        .await;

    server
}

fn client(server: &MockServer) -> Client {
    Client::new(&format!("{}/v1/", server.uri()), "test-model", None)
}

/// A server-sent-events stream: one `data:` line per chunk, then `[DONE]`.
fn sse(chunks: &[Value]) -> ResponseTemplate {
    let mut body: String = chunks.iter().map(|c| format!("data: {c}\n\n")).collect();
    body.push_str("data: [DONE]\n\n");

    ResponseTemplate::new(200).set_body_raw(body, "text/event-stream")
}

/// Streams the message as a single delta, followed by the usage chunk.
fn reply(message: &Value) -> ResponseTemplate {
    sse(&[
        json!({ "choices": [{ "index": 0, "delta": message }] }),
        json!({ "choices": [], "usage": { "total_tokens": 123 } }),
    ])
}

fn user(content: &str) -> Vec<Message> {
    vec![Message::User {
        content: content.to_string(),
    }]
}

async fn send(server: &MockServer, messages: &[Message]) -> anyhow::Result<Completion> {
    client(server).send(messages, &[], &|_| {}).await
}

/// The JSON body of the only request the server received.
async fn request_body(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);

    serde_json::from_slice(&requests[0].body).unwrap()
}

#[tokio::test]
async fn request_contains_messages_and_tools_in_openai_format() {
    let server = server_replying(reply(&json!({ "role": "assistant", "content": "ok" }))).await;
    let messages = vec![
        Message::System {
            content: "be brief".to_string(),
        },
        Message::User {
            content: "list files".to_string(),
        },
        Message::Assistant {
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "call-1".to_string(),
                name: "list_files".to_string(),
                arguments: "{\"path\":\".\"}".to_string(),
            }],
        },
        Message::Tool {
            tool_call_id: "call-1".to_string(),
            content: "a.txt".to_string(),
        },
    ];
    let tools = vec![ToolSpec {
        name: "list_files".to_string(),
        description: "List files".to_string(),
        parameters: json!({ "type": "object" }),
    }];

    client(&server)
        .send(&messages, &tools, &|_| {})
        .await
        .unwrap();

    let body = request_body(&server).await;
    assert_eq!(body["stream"], true);
    assert_eq!(
        body["messages"],
        json!([
            { "role": "system", "content": "be brief" },
            { "role": "user", "content": "list files" },
            {
                "role": "assistant",
                "content": "",
                "tool_calls": [{
                    "id": "call-1",
                    "type": "function",
                    "function": { "name": "list_files", "arguments": "{\"path\":\".\"}" }
                }]
            },
            { "role": "tool", "content": "a.txt", "tool_call_id": "call-1" }
        ])
    );
    assert_eq!(
        body["tools"],
        json!([{
            "type": "function",
            "function": {
                "name": "list_files",
                "description": "List files",
                "parameters": { "type": "object" }
            }
        }])
    );
}

#[tokio::test]
async fn text_reply_becomes_a_completion() {
    let server = server_replying(reply(&json!({ "role": "assistant", "content": "hello" }))).await;

    let completion = send(&server, &user("hi")).await.unwrap();

    assert_eq!(completion.content, "hello");
    assert!(completion.tool_calls.is_empty());
    assert_eq!(completion.total_tokens, 123);
}

#[tokio::test]
async fn streamed_tokens_are_passed_on_in_order() {
    let server = server_replying(sse(&[
        json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": "Hel" } }] }),
        json!({ "choices": [{ "index": 0, "delta": { "content": "lo" } }] }),
    ]))
    .await;
    let tokens = Mutex::new(Vec::new());

    let completion = client(&server)
        .send(&user("hi"), &[], &|t| {
            tokens.lock().unwrap().push(t.to_string())
        })
        .await
        .unwrap();

    assert_eq!(*tokens.lock().unwrap(), ["Hel", "lo"]);
    assert_eq!(completion.content, "Hello");
}

#[tokio::test]
async fn tool_calls_reply_becomes_tool_calls() {
    let server = server_replying(reply(&json!({
        "role": "assistant",
        "content": null,
        "tool_calls": [{
            "index": 0,
            "id": "call-9",
            "type": "function",
            "function": { "name": "read_file", "arguments": "{\"file_name\":\"a.txt\"}" }
        }]
    })))
    .await;

    let completion = send(&server, &user("read a.txt")).await.unwrap();

    assert_eq!(completion.content, "");
    assert_eq!(completion.tool_calls.len(), 1);
    let call = &completion.tool_calls[0];
    assert_eq!(call.id, "call-9");
    assert_eq!(call.name, "read_file");
    assert_eq!(call.arguments, "{\"file_name\":\"a.txt\"}");
}

#[tokio::test]
async fn server_error_status_is_an_error() {
    let server = server_replying(ResponseTemplate::new(500)).await;

    let Err(error) = send(&server, &user("hi")).await else {
        panic!("a 500 response must be an error");
    };

    assert_eq!(error.to_string(), "Server error: Ok(\"\")");
}

#[tokio::test]
async fn reply_without_choices_is_an_error() {
    let body = json!({ "choices": [], "usage": { "total_tokens": 1 } });
    let server = server_replying(ResponseTemplate::new(200).set_body_json(body)).await;

    let result = send(&server, &user("hi")).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn unreachable_server_is_an_error() {
    let server = MockServer::start().await;
    let client = client(&server);
    drop(server);

    let result = client.send(&user("hi"), &[], &|_| {}).await;

    assert!(result.is_err());
}
