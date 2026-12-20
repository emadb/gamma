use gamma::{Message, PromptHelper, SessionStore, render_tool_output};

mod common;
use common::TempDir;

#[test]
fn completes_commands_skills_and_fuzzy_file_references_at_the_cursor() {
    let dir = TempDir::new("completion");
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/main.rs"), "").unwrap();
    std::fs::write(dir.path().join("src/model.rs"), "").unwrap();
    let helper = PromptHelper::new(dir.path().to_path_buf(), vec!["review".into()]);

    assert_eq!(
        helper.candidates("/res", 4).1,
        ["/resume", "/resume latest"]
    );
    assert_eq!(
        helper.candidates("/skill rev", 10),
        (7, vec!["review".into()])
    );
    assert_eq!(
        helper.candidates("Read @smrs next", 10),
        (5, vec!["src/main.rs".into(), "src/model.rs".into()])
    );
    assert_eq!(
        helper.candidates("Read @main", 10),
        (5, vec!["src/main.rs".into()])
    );
    assert!(helper.candidates("ordinary prompt", 15).1.is_empty());
    assert!(helper.candidates("Read @missing", 13).1.is_empty());
    assert!(helper.candidates("é", 1).1.is_empty());
    assert_eq!(
        helper.candidates("Read\u{2003}@main", 12),
        (7, vec!["src/main.rs".into()])
    );
}

#[test]
fn file_completion_excludes_hidden_and_ignored_files() {
    let dir = TempDir::new("ignored-completion");
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    std::fs::write(dir.path().join(".gitignore"), "ignored.rs\n").unwrap();
    std::fs::write(dir.path().join("ignored.rs"), "").unwrap();
    std::fs::write(dir.path().join(".secret.rs"), "").unwrap();
    std::fs::write(dir.path().join("visible.rs"), "").unwrap();
    let helper = PromptHelper::new(dir.path().to_path_buf(), vec![]);

    assert_eq!(helper.candidates("@", 1), (0, vec!["visible.rs".into()]));
}

#[test]
fn tool_preview_bounds_lines_and_unicode_width_without_changing_expanded_output() {
    let output = format!("{}\n2\n3\n4\n5\n6\n7", "é".repeat(200));
    let preview = render_tool_output(&output, false);
    assert_eq!(preview.lines().count(), 6);
    assert_eq!(preview.lines().next().unwrap().chars().count(), 160);
    assert!(!preview.contains("\n6\n"));
    assert!(preview.contains("/tools expand"));
    assert_eq!(render_tool_output(&output, true), output);
    assert_eq!(render_tool_output("short\noutput", false), "short\noutput");
    assert_eq!(render_tool_output(&"x".repeat(160), false), "x".repeat(160));
}

#[test]
fn lists_and_loads_sessions_with_previews_and_rejects_unknown_ids() {
    let dir = TempDir::new("session-list");
    let store = SessionStore::new(dir.path()).unwrap();
    for (id, prompt) in [
        ("session-100", "first\n  task"),
        ("session-200", "second task"),
    ] {
        std::fs::write(
            dir.path().join(format!("{id}.json")),
            serde_json::to_string(&vec![Message::User {
                content: prompt.into(),
            }])
            .unwrap(),
        )
        .unwrap();
    }
    std::fs::write(dir.path().join("unrelated.json"), "not a session").unwrap();
    std::fs::create_dir(dir.path().join("session-999.json")).unwrap();

    let sessions = store.list().unwrap();
    assert_eq!(
        sessions.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["session-200", "session-100"]
    );
    assert_eq!(sessions[1].preview, "first task");
    assert_eq!(sessions[1].messages, 1);
    assert_eq!(
        store.load_id("session-100").unwrap()[0].content(),
        "first\n  task"
    );
    assert!(store.load_id("../session-100").is_err());
    assert!(store.load_id("unknown").is_err());
    assert!(
        store
            .load()
            .unwrap()
            .unwrap()
            .0
            .ends_with("session-200.json")
    );
}

#[test]
fn reports_corrupt_sessions_without_overwriting_them() {
    let dir = TempDir::new("corrupt-session");
    let store = SessionStore::new(dir.path()).unwrap();
    std::fs::write(dir.path().join("session-100.json"), "broken").unwrap();
    assert!(format!("{:#}", store.list().err().unwrap()).contains("session-100.json"));
    assert!(store.load_id("session-100").is_err());
}

#[test]
fn separate_stores_do_not_overwrite_sessions_created_in_the_same_second() {
    let dir = TempDir::new("unique-sessions");
    let first = SessionStore::new(dir.path()).unwrap();
    let second = SessionStore::new(dir.path()).unwrap();
    first
        .save(&[Message::User {
            content: "first".into(),
        }])
        .unwrap();
    second
        .save(&[Message::User {
            content: "second".into(),
        }])
        .unwrap();
    assert_eq!(first.list().unwrap().len(), 2);
}
