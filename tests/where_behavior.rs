mod support;

use predicates::prelude::*;
use r#ref::{model::CitationKey, repository::Repository};
use std::fs;

// Scenario: a configured PDF is usable from a nested working directory.
// Requirements: REQ-119, REQ-120
#[test]
fn prints_only_the_requested_path() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let repo = Repository::init(&root).unwrap();
    fs::write(
        repo.root().join("config.yaml"),
        "version: 1\npdf_directories: [my papers]\n",
    )
    .unwrap();
    let key = CitationKey::new("Foo123").unwrap();
    let source = root.join("input.pdf");
    fs::write(&source, b"paper").unwrap();
    repo.add(
        &key,
        &support::sample("Paper", "Doe", Some(2024)),
        Some(&source),
    )
    .unwrap();
    let cwd = root.join("draft");
    fs::create_dir(&cwd).unwrap();
    let pdf = root.join(".ref/my papers/Foo123.pdf");
    for args in [
        vec!["where", "Foo123"],
        vec!["where", "--absolute", "Foo123"],
    ] {
        support::command(&cwd)
            .args(args)
            .assert()
            .success()
            .stdout(format!("{}\n", pdf.display()))
            .stderr("");
    }
    let relative = std::path::PathBuf::from("..")
        .join(".ref")
        .join("my papers")
        .join("Foo123.pdf");
    support::command(&cwd)
        .args(["where", "Foo123", "--relative"])
        .assert()
        .success()
        .stdout(format!("{}\n", relative.display()))
        .stderr("");
    let result = support::command(&cwd)
        .args(["--json", "where", "Foo123"])
        .assert()
        .success();
    let json: serde_json::Value = serde_json::from_slice(&result.get_output().stdout).unwrap();
    assert_eq!(json["command"], "where");
    assert_eq!(json["result"]["citation_key"], "Foo123");
    assert_eq!(json["result"]["source_pdf_path"], pdf.to_str().unwrap());

    for empty in [true, false] {
        if empty {
            fs::write(&pdf, b"").unwrap();
        } else {
            fs::remove_file(&pdf).unwrap();
        }
        support::command(&cwd)
            .args(["where", "Foo123"])
            .assert()
            .code(1)
            .stdout("")
            .stderr(predicate::str::contains("source PDF"));
    }
}

// Scenario: lookup failures and invalid usage have distinct shell statuses.
// Requirement: REQ-120
#[test]
fn errors_never_print_a_path() {
    let temp = tempfile::tempdir().unwrap();
    let repo = Repository::init(temp.path()).unwrap();
    support::add(
        &repo,
        "Foo123",
        &support::sample("Paper", "Doe", Some(2024)),
    );
    for key in ["Foo123", "Unknown", "../invalid"] {
        support::command(temp.path())
            .args(["where", key])
            .assert()
            .code(1)
            .stdout("")
            .stderr(predicate::str::contains("error:"));
    }
    support::command(temp.path())
        .args(["where", "Foo123", "--relative", "--absolute"])
        .assert()
        .code(2)
        .stdout("");
}
