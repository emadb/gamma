//! End-to-end tests of the file tools on a temporary directory.

use std::fs;
use std::path::{Path, PathBuf};

use gamma::tools::{Edit, Ls, ReadFile, Tool, WriteFile};
use serde_json::json;

/// A directory that is removed when the test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("gamma-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();

        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn write_file_creates_the_file() {
    let dir = TempDir::new("write");
    let tool = WriteFile::new(dir.path().to_path_buf());

    let args = json!({ "file": "a.txt", "content": "one\ntwo\n" }).to_string();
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
        .execute(&json!({ "file_name": "a.txt" }).to_string())
        .await
        .unwrap();

    assert_eq!(output, "    1\tone\n    2\ttwo");
}

#[tokio::test]
async fn read_file_reports_a_missing_file() {
    let dir = TempDir::new("read-missing");
    let tool = ReadFile::new(dir.path().to_path_buf());

    let error = tool
        .execute(&json!({ "file_name": "missing.txt" }).to_string())
        .await
        .unwrap_err();

    assert!(format!("{error:#}").contains("missing.txt"), "{error:#}");
}

#[tokio::test]
async fn edit_replaces_a_unique_snippet() {
    let dir = TempDir::new("edit");
    let file = dir.path().join("a.txt");
    fs::write(&file, "alpha beta gamma").unwrap();

    let args = json!({ "file": file, "old_text": "beta", "new_text": "delta" }).to_string();
    Edit::new().execute(&args).await.unwrap();

    assert_eq!(fs::read_to_string(&file).unwrap(), "alpha delta gamma");
}

#[tokio::test]
async fn edit_rejects_an_ambiguous_snippet() {
    let dir = TempDir::new("edit-ambiguous");
    let file = dir.path().join("a.txt");
    fs::write(&file, "beta beta").unwrap();

    let args = json!({ "file": file, "old_text": "beta", "new_text": "delta" }).to_string();
    let error = Edit::new().execute(&args).await.unwrap_err();

    assert!(error.to_string().contains("matched 2 times"), "{error}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "beta beta");
}

#[tokio::test]
async fn edit_rejects_a_missing_snippet() {
    let dir = TempDir::new("edit-missing");
    let file = dir.path().join("a.txt");
    fs::write(&file, "alpha").unwrap();

    let args = json!({ "file": file, "old_text": "beta", "new_text": "delta" }).to_string();
    let error = Edit::new().execute(&args).await.unwrap_err();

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
