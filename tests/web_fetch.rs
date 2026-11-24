use gamma::tools::{Tool, WebFetch};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn server_replying(response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/page"))
        .respond_with(response)
        .mount(&server)
        .await;
    server
}

async fn fetch(url: &str) -> anyhow::Result<String> {
    let args = json!({ "url": url }).to_string();
    WebFetch::new().execute(&args).await
}

#[tokio::test]
async fn web_fetch_converts_html_to_markdown() {
    let html = "<html><head><style>body {}</style></head><body>\
        <h1>Title</h1><script>evil()</script>\
        <pre><code class=\"language-rust\">fn a&lt;T&gt;() {}</code></pre>\
        </body></html>";
    let server =
        server_replying(ResponseTemplate::new(200).set_body_raw(html, "text/html; charset=utf-8"))
            .await;

    let output = fetch(&format!("{}/page", server.uri())).await.unwrap();

    assert!(output.contains("# Title"), "{output}");
    assert!(output.contains("```rust\nfn a<T>() {}\n```"), "{output}");
    assert!(!output.contains("evil()"), "{output}");
    assert!(!output.contains("body {}"), "{output}");
}

#[tokio::test]
async fn web_fetch_returns_non_html_content_unchanged() {
    let markdown = "# Title\n\nUse `foo_bar` and *x*.\n\n```rust\nfn a<T>() {}\n```\n";
    let server =
        server_replying(ResponseTemplate::new(200).set_body_raw(markdown, "text/plain")).await;

    let output = fetch(&format!("{}/page", server.uri())).await.unwrap();

    assert_eq!(output, markdown);
}

#[tokio::test]
async fn web_fetch_reports_http_errors() {
    let server =
        server_replying(ResponseTemplate::new(404).set_body_raw("<h1>Not found</h1>", "text/html"))
            .await;

    let error = fetch(&format!("{}/page", server.uri())).await.unwrap_err();

    assert!(error.to_string().contains("404"), "{error}");
}

#[tokio::test]
async fn web_fetch_rejects_an_invalid_url() {
    let error = fetch("not a url").await.unwrap_err();

    assert!(error.to_string().contains("relative URL"), "{error}");
}

#[tokio::test]
async fn web_fetch_rejects_non_http_schemes() {
    for url in ["file:///etc/hosts", "ftp://example.com/file"] {
        assert!(fetch(url).await.is_err(), "{url} should be rejected");
    }
}

#[test]
fn web_fetch_asks_for_approval() {
    assert!(!WebFetch::new().is_read_only());
}
