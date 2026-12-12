use gamma::{Client, Completion, Llm, Message};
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

fn reply(message: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{ "index": 0, "message": message }]
    }))
}

fn user(content: &str) -> Vec<Message> {
    vec![Message::User {
        content: content.to_string(),
    }]
}

async fn send(server: &MockServer, messages: &[Message]) -> anyhow::Result<Completion> {
    client(server).send(messages).await
}

async fn request_body(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);

    serde_json::from_slice(&requests[0].body).unwrap()
}

#[tokio::test]
async fn request_contains_messages_in_openai_format() {
    let server = server_replying(reply(&json!({ "role": "assistant", "content": "ok" }))).await;
    let messages = vec![
        Message::System {
            content: "be brief".to_string(),
        },
        Message::User {
            content: "hi".to_string(),
        },
        Message::Assistant {
            content: "hello".to_string(),
        },
    ];

    send(&server, &messages).await.unwrap();

    let body = request_body(&server).await;
    assert_eq!(body["model"], "test-model");
    assert_eq!(body["stream"], false);
    assert_eq!(
        body["messages"],
        json!([
            { "role": "system", "content": "be brief" },
            { "role": "user", "content": "hi" },
            { "role": "assistant", "content": "hello" }
        ])
    );
}

#[tokio::test]
async fn text_reply_becomes_a_completion() {
    let server = server_replying(reply(&json!({ "role": "assistant", "content": "hello" }))).await;

    let completion = send(&server, &user("hi")).await.unwrap();

    assert_eq!(completion.content, "hello");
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
    let body = json!({ "choices": [] });
    let server = server_replying(ResponseTemplate::new(200).set_body_json(body)).await;

    let result = send(&server, &user("hi")).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn unreachable_server_is_an_error() {
    let server = MockServer::start().await;
    let client = client(&server);
    drop(server);

    let result = client.send(&user("hi")).await;

    assert!(result.is_err());
}
