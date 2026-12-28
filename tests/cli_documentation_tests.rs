//! Integration tests that verify documented README.md examples work correctly
//! These tests prevent documentation drift by testing actual documented commands

use std::io::Write;
use std::process::Command;
use tempfile::NamedTempFile;

fn create_test_file(content: &str, extension: &str) -> NamedTempFile {
    let mut file = tempfile::Builder::new()
        .suffix(extension)
        .tempfile()
        .unwrap();
    file.write_all(content.as_bytes()).unwrap();
    file
}

fn run_batless(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_batless"))
        .args(args)
        .output()
        .expect("Failed to execute batless")
}

#[test]
fn test_basic_file_viewing() {
    let file = create_test_file("fn main() {}\n", ".rs");
    let output = run_batless(&[file.path().to_str().unwrap()]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("main"));
}

#[test]
fn test_plain_mode() {
    let file = create_test_file("test content\n", ".txt");

    // Test --mode=plain
    let output = run_batless(&["--mode=plain", file.path().to_str().unwrap()]);
    assert!(output.status.success());

    // Test --plain shorthand
    let output = run_batless(&["--plain", file.path().to_str().unwrap()]);
    assert!(output.status.success());
}

#[test]
fn test_json_mode() {
    let file = create_test_file("test\n", ".txt");
    let output = run_batless(&["--mode=json", file.path().to_str().unwrap()]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("valid json");

    assert!(json["file"].is_string());
    assert!(json["lines"].is_array());
}

#[test]
fn test_max_lines_limit() {
    let file = create_test_file("line1\nline2\nline3\nline4\nline5\n", ".txt");
    let output = run_batless(&["--max-lines=3", file.path().to_str().unwrap()]);

    assert!(output.status.success());
}

#[test]
fn test_max_bytes_limit() {
    let file = create_test_file("test content here\n", ".txt");
    // Need to also set max-lines to avoid conflict
    let output = run_batless(&[
        "--max-bytes=1024",
        "--max-lines=10",
        file.path().to_str().unwrap(),
    ]);

    assert!(output.status.success());
}

#[test]
fn test_combined_limits() {
    let file = create_test_file("line1\nline2\nline3\n", ".txt");
    let output = run_batless(&[
        "--max-lines=100",
        "--max-bytes=5000",
        file.path().to_str().unwrap(),
    ]);

    assert!(output.status.success());
}

#[test]
fn test_language_override() {
    let file = create_test_file("test\n", ".unknown");
    let output = run_batless(&["--language=python", file.path().to_str().unwrap()]);

    assert!(output.status.success());
}

#[test]
fn test_list_languages() {
    let output = run_batless(&["--list-languages"]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Rust") || stdout.contains("Python"));
}

#[test]
fn test_line_numbers_with_plain() {
    let file = create_test_file("line1\nline2\nline3\n", ".txt");

    // Test -n with --plain
    let output = run_batless(&["-n", "--plain", file.path().to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("1\t") || stdout.contains("     1\t"));

    // Test --number with --mode=plain
    let output = run_batless(&["--number", "--mode=plain", file.path().to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("1\t") || stdout.contains("     1\t"));
}

#[test]
fn test_number_nonblank_with_plain() {
    let file = create_test_file("line1\n\nline3\n", ".txt");

    // Test -b with --plain
    let output = run_batless(&["-b", "--plain", file.path().to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();

    // Should have line numbers for non-blank lines
    assert!(stdout.contains("1\t") || stdout.contains("     1\t"));
}

#[test]
fn test_number_nonblank_default_mode() {
    let file = create_test_file("first\n \n\n\t\nlast\n", ".txt");
    let config = create_test_file("{}", ".json");

    // README documents `batless -b file` without --plain
    let output = run_batless(&[
        "--config",
        config.path().to_str().unwrap(),
        "-b",
        file.path().to_str().unwrap(),
    ]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();

    assert_eq!(
        stdout,
        "     1\tfirst\n     2\t \n\n     3\t\t\n     4\tlast\n"
    );
}

#[test]
fn test_number_nonblank_crlf() {
    let input = "first\r\n\r\n\nlast\r\n";
    let expected = "     1\tfirst\r\n     2\t\r\n\n     3\tlast\r\n";
    let file = create_test_file(input, ".txt");
    let config = create_test_file("{}", ".json");
    let args = ["--config", config.path().to_str().unwrap(), "-b"];
    let output = run_batless(&[args[0], args[1], args[2], file.path().to_str().unwrap()]);
    assert!(output.status.success());
    assert_eq!(output.stdout, expected.as_bytes());

    let mut child = Command::new(env!("CARGO_BIN_EXE_batless"))
        .args(args)
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, expected.as_bytes());

    let output = run_batless(&[
        args[0],
        args[1],
        args[2],
        "--mode=json",
        file.path().to_str().unwrap(),
    ]);
    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["lines"], serde_json::json!(["first", "", "", "last"]));
}

#[test]
fn test_line_numbers_default_mode() {
    let file = create_test_file("line1\nline2\n", ".txt");

    // Default mode is now plain, so -n shows line numbers without --plain
    let output = run_batless(&["-n", file.path().to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();

    // Default mode is plain, so line numbers ARE shown
    assert!(stdout.contains("1\t") || stdout.contains("     1\t"));
}

#[test]
fn test_pattern_flag_rejected() {
    let file = create_test_file("test\n", ".txt");
    let output = run_batless(&["--pattern", "TODO", file.path().to_str().unwrap()]);

    // Should exit with error (exit code 1)
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("pattern searching") || stderr.contains("search tools"));
}

#[test]
fn test_list_flag_rejected() {
    let output = run_batless(&["--list"]);

    // Should exit with error (exit code 1)
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("list files") || stderr.contains("file listing"));
}

#[test]
fn test_range_flag_rejected() {
    let file = create_test_file("test\n", ".txt");
    let output = run_batless(&["-r", "10:50", file.path().to_str().unwrap()]);

    // Should error on unknown flag
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("unexpected argument") || stderr.contains("error"));
}

#[test]
fn test_unbuffered_flag_ignored() {
    let file = create_test_file("test\n", ".txt");
    let output = run_batless(&["--plain", "--unbuffered", file.path().to_str().unwrap()]);

    // Should succeed (flag ignored for compatibility)
    assert!(output.status.success());
}

#[test]
fn test_version_flag() {
    let output = run_batless(&["--version"]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("batless"));
}

#[test]
fn test_version_json_flag() {
    let output = run_batless(&["--version-json"]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("valid json");

    assert!(json["version"].is_string());
}
