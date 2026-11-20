use std::fs;

use gamma::tools::{EditFile, Grep, Ls, ReadFile, ShellCommand, Tool, WriteFile};
use serde_json::json;

mod common;
use common::TempDir;

#[tokio::test]
async fn write_file_creates_the_file() {
    let dir = TempDir::new("write");
    let tool = WriteFile::new(dir.path().to_path_buf());

    let args = json!({ "path": "a.txt", "content": "one\ntwo\n" }).to_string();
    tool.execute(&args).await.unwrap();

    assert_eq!(
        fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "one\ntwo\n"
    );
}

#[tokio::test]
async fn read_file_numbers_the_lines_from_one() {
    let dir = TempDir::new("read");
    fs::write(dir.path().join("a.txt"), "one\ntwo\n").unwrap();
    let tool = ReadFile::new(dir.path().to_path_buf());

    let output = tool
        .execute(&json!({ "path": "a.txt" }).to_string())
        .await
        .unwrap();

    assert_eq!(output, "    1\tone\n    2\ttwo");
}

#[tokio::test]
async fn read_file_reports_a_missing_file() {
    let dir = TempDir::new("read-missing");
    let tool = ReadFile::new(dir.path().to_path_buf());

    let error = tool
        .execute(&json!({ "path": "missing.txt" }).to_string())
        .await
        .unwrap_err();

    assert!(format!("{error:#}").contains("missing.txt"), "{error:#}");
}

#[tokio::test]
async fn edit_replaces_a_unique_snippet() {
    let dir = TempDir::new("edit");
    let file = dir.path().join("a.txt");
    fs::write(&file, "alpha beta gamma").unwrap();

    let args = json!({ "path": file, "old_text": "beta", "new_text": "delta" }).to_string();
    EditFile::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    assert_eq!(fs::read_to_string(&file).unwrap(), "alpha delta gamma");
}

#[tokio::test]
async fn edit_rejects_an_ambiguous_snippet() {
    let dir = TempDir::new("edit-ambiguous");
    let file = dir.path().join("a.txt");
    fs::write(&file, "beta beta").unwrap();

    let args = json!({ "path": file, "old_text": "beta", "new_text": "delta" }).to_string();
    let error = EditFile::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("matched 2 times"), "{error}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "beta beta");
}

#[tokio::test]
async fn edit_rejects_a_missing_snippet() {
    let dir = TempDir::new("edit-missing");
    let file = dir.path().join("a.txt");
    fs::write(&file, "alpha").unwrap();

    let args = json!({ "path": file, "old_text": "beta", "new_text": "delta" }).to_string();
    let error = EditFile::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("not found"), "{error}");
}

#[tokio::test]
async fn ls_lists_files_and_directories() {
    let dir = TempDir::new("ls");
    fs::write(dir.path().join("a.txt"), "").unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    let tool = Ls::new(dir.path().to_path_buf());

    let output = tool
        .execute(&json!({ "path": "." }).to_string())
        .await
        .unwrap();

    assert!(output.starts_with("2 entries"), "{output}");
    assert!(
        output.contains("📄 ./a.txt") || output.contains("📄 a.txt"),
        "{output}"
    );
    assert!(
        output.contains("📁 ./sub") || output.contains("📁 sub"),
        "{output}"
    );
}

#[tokio::test]
async fn ls_reports_a_missing_directory() {
    let dir = TempDir::new("ls-missing");
    let tool = Ls::new(dir.path().to_path_buf());

    let result = tool
        .execute(&json!({ "path": "missing" }).to_string())
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn ls_truncates_after_500_entries() {
    let dir = TempDir::new("ls-cap");
    for i in 0..501 {
        fs::write(dir.path().join(format!("f{i}.txt")), "").unwrap();
    }
    let tool = Ls::new(dir.path().to_path_buf());

    let output = tool
        .execute(&json!({ "path": "." }).to_string())
        .await
        .unwrap();

    assert!(output.starts_with("501 entries"), "{output}");
    assert_eq!(output.matches("📄").count(), 500);
    assert!(output.ends_with("(truncated at 500 entries)"), "{output}");
}

#[tokio::test]
async fn read_file_truncates_after_2000_lines() {
    let dir = TempDir::new("read-cap");
    let content: String = (1..=2005).map(|i| format!("line {i}\n")).collect();
    fs::write(dir.path().join("big.txt"), content).unwrap();
    let tool = ReadFile::new(dir.path().to_path_buf());

    let output = tool
        .execute(&json!({ "path": "big.txt" }).to_string())
        .await
        .unwrap();

    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 2001);
    assert_eq!(lines[1999], " 2000\tline 2000");
    assert_eq!(
        lines[2000],
        "[Showing lines 1-2000 of 2005. Use offset=2001 to continue.]"
    );
}

#[tokio::test]
async fn read_file_continues_from_the_offset() {
    let dir = TempDir::new("read-offset");
    let content: String = (1..=10).map(|i| format!("line {i}\n")).collect();
    fs::write(dir.path().join("a.txt"), content).unwrap();
    let tool = ReadFile::new(dir.path().to_path_buf());

    let output = tool
        .execute(&json!({ "path": "a.txt", "offset": 4, "limit": 3 }).to_string())
        .await
        .unwrap();

    assert_eq!(
        output,
        "    4\tline 4\n    5\tline 5\n    6\tline 6\n\
         [Showing lines 4-6 of 10. Use offset=7 to continue.]"
    );
}

#[tokio::test]
async fn read_file_rejects_a_directory() {
    let dir = TempDir::new("read-dir");
    fs::create_dir(dir.path().join("sub")).unwrap();
    let tool = ReadFile::new(dir.path().to_path_buf());

    let error = tool
        .execute(&json!({ "path": "sub" }).to_string())
        .await
        .unwrap_err();

    assert!(error.to_string().contains("is a directory"), "{error}");
}

#[tokio::test]
async fn write_file_overwrites_an_existing_file() {
    let dir = TempDir::new("write-overwrite");
    fs::write(dir.path().join("a.txt"), "old content that is longer").unwrap();
    let tool = WriteFile::new(dir.path().to_path_buf());

    let args = json!({ "path": "a.txt", "content": "new" }).to_string();
    tool.execute(&args).await.unwrap();

    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "new");
}

#[tokio::test]
async fn write_file_rejects_a_directory() {
    let dir = TempDir::new("write-dir");
    fs::create_dir(dir.path().join("sub")).unwrap();
    let tool = WriteFile::new(dir.path().to_path_buf());

    let args = json!({ "path": "sub", "content": "x" }).to_string();
    let error = tool.execute(&args).await.unwrap_err();

    assert!(error.to_string().contains("is a directory"), "{error}");
    assert!(dir.path().join("sub").is_dir());
}

#[tokio::test]
async fn edit_reports_a_missing_file() {
    let dir = TempDir::new("edit-no-file");
    let file = dir.path().join("missing.txt");

    let args = json!({ "path": file, "old_text": "a", "new_text": "b" }).to_string();
    let error = EditFile::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap_err();

    assert!(
        error.to_string().contains("Error while reading file"),
        "{error}"
    );
    assert!(!file.exists());
}

#[tokio::test]
async fn grep_reports_file_line_and_text() {
    let dir = TempDir::new("grep");
    let file = dir.path().join("a.rs");
    fs::write(&file, "fn one() {}\nfn two() {}\n").unwrap();

    let args = json!({ "pattern": "two", "path": dir.path() }).to_string();
    let output = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    assert_eq!(output, "a.rs:2:fn two() {}\n");
}

#[tokio::test]
async fn shell_command_does_not_read_the_agent_stdin() {
    let output = ShellCommand::new()
        .execute(r#"{"command":"read x; echo got:[$x]"}"#)
        .await
        .unwrap();
    assert!(output.contains("got:[]"), "{output}");
}

#[tokio::test]
async fn file_tools_reject_paths_outside_the_root() {
    let dir = TempDir::new("outside");
    let tool = ReadFile::new(dir.path().to_path_buf());

    for path in ["../x", "/etc/hosts", "a/../../x"] {
        let args = json!({ "path": path }).to_string();
        let error = tool.execute(&args).await.unwrap_err();
        assert!(
            error.to_string().contains("outside the project"),
            "{path}: {error}"
        );
    }
}
#[tokio::test]
async fn grep_matches_a_regular_expression() {
    let dir = TempDir::new("grep-regex");
    fs::write(dir.path().join("a.txt"), "id = 42\nname = x\nage = 7\n").unwrap();

    let args = json!({ "pattern": r"= \d+$", "path": dir.path() }).to_string();
    let output = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    assert_eq!(output.lines().count(), 2, "{output}");
    assert!(output.contains(":1:id = 42"), "{output}");
    assert!(output.contains(":3:age = 7"), "{output}");
}

#[tokio::test]
async fn grep_reports_no_matches() {
    let dir = TempDir::new("grep-none");
    fs::write(dir.path().join("a.txt"), "alpha\n").unwrap();

    let args = json!({ "pattern": "beta", "path": dir.path() }).to_string();
    let output = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    assert_eq!(output, "No matches found.");
}

#[tokio::test]
async fn grep_rejects_an_invalid_regex() {
    let dir = TempDir::new("grep-invalid");

    let args = json!({ "pattern": "(unclosed", "path": dir.path() }).to_string();
    let error = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("invalid regex"), "{error}");
}

#[tokio::test]
async fn grep_searches_only_inside_the_path() {
    let dir = TempDir::new("grep-path");
    fs::create_dir(dir.path().join("inside")).unwrap();
    fs::create_dir(dir.path().join("outside")).unwrap();
    fs::write(dir.path().join("inside/a.txt"), "needle\n").unwrap();
    fs::write(dir.path().join("outside/b.txt"), "needle\n").unwrap();

    let args = json!({ "pattern": "needle", "path": dir.path().join("inside") }).to_string();
    let output = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    assert!(output.contains("a.txt"), "{output}");
    assert!(!output.contains("b.txt"), "{output}");
}

#[tokio::test]
async fn grep_skips_files_ignored_by_git() {
    let dir = TempDir::new("grep-gitignore");
    fs::create_dir(dir.path().join(".git")).unwrap();
    fs::write(dir.path().join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(dir.path().join("kept.txt"), "needle\n").unwrap();
    fs::write(dir.path().join("ignored.txt"), "needle\n").unwrap();

    let args = json!({ "pattern": "needle", "path": dir.path() }).to_string();
    let output = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    assert!(output.contains("kept.txt"), "{output}");
    assert!(!output.contains("ignored.txt"), "{output}");
}

#[tokio::test]
async fn grep_stops_after_200_matches() {
    let dir = TempDir::new("grep-cap");
    fs::write(dir.path().join("a.txt"), "needle\n".repeat(300)).unwrap();

    let args = json!({ "pattern": "needle", "path": dir.path() }).to_string();
    let output = Grep::new(dir.path().to_path_buf())
        .execute(&args)
        .await
        .unwrap();

    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 201);
    assert_eq!(
        lines[200],
        "[stopped after 200 matches: refine the pattern]"
    );
}

#[tokio::test]
async fn shell_command_returns_status_stdout_and_stderr() {
    let args = json!({ "command": "echo out; echo err >&2; exit 3" }).to_string();
    let output = ShellCommand::new().execute(&args).await.unwrap();

    assert!(output.contains("exit status: 3"), "{output}");
    assert!(output.contains("stdout:\nout\n"), "{output}");
    assert!(output.contains("stderr:\nerr\n"), "{output}");
}

#[tokio::test]
async fn tools_reject_invalid_arguments() {
    let dir = TempDir::new("invalid-args");
    let root = dir.path().to_path_buf();
    let tools: Vec<Box<dyn Tool>> = vec![
        Box::new(Ls::new(root.clone())),
        Box::new(ReadFile::new(root.clone())),
        Box::new(WriteFile::new(root.clone())),
        Box::new(EditFile::new(root.clone())),
        Box::new(Grep::new(root.clone())),
        Box::new(ShellCommand::new()),
    ];

    for tool in tools {
        let result = tool.execute("{\"unexpected\": 1}").await;
        assert!(
            result.is_err(),
            "{} accepted invalid arguments",
            tool.name()
        );
    }
}
