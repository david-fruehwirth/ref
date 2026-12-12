mod support;

use predicates::str::contains;
use r#ref::{model::CitationKey, repository::Repository};
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Barrier, thread};
use support::{add, command, sample};
use tempfile::TempDir;

const FIELDS: &str = r#"custom_fields:
  status: {type: string, enum: [new, done], description: Review status}
  score: {type: integer, minimum: 0, maximum: 5}
  included: {type: boolean}
  cust-label: {type: string}
"#;
const YAML: &str = ".ref/refs/Paper/ref.yaml";

fn project(fields: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let repo = Repository::init(dir.path()).unwrap();
    add(&repo, "Paper", &sample("Evidence", "Smith", Some(2024)));
    configure(dir.path(), fields);
    dir
}

fn configure(root: &Path, fields: &str) {
    fs::write(
        root.join(".ref/config.yaml"),
        format!("version: 1\n{fields}\n"),
    )
    .unwrap();
}

fn result(root: &Path, args: &[&str]) -> Value {
    let assertion = command(root)
        .arg("--json")
        .args(args)
        .assert()
        .success()
        .stderr("");
    let doc: Value = serde_json::from_slice(&assertion.get_output().stdout).unwrap();
    assert_eq!(doc["schema_version"], 1);
    assert_eq!(doc["command"], args[0]);
    assert_eq!(doc["operation_status"], "success");
    doc["result"].clone()
}

// Scenario: legacy maps are optional, nearest repositories and manual edits win.
// Requirements: REQ-121, REQ-126, REQ-127, REQ-130
#[test]
fn legacy_and_nested_repositories() {
    let dir = project("");
    let root = dir.path();
    for arg in ["Paper", "--list-fields"] {
        command(root)
            .args(["custom", arg])
            .assert()
            .success()
            .stdout("");
    }
    assert_eq!(result(root, &["show", "Paper"])["custom"], json!({}));
    let inner = root.join("chapter");
    fs::create_dir(&inner).unwrap();
    let repo = Repository::init(&inner).unwrap();
    add(&repo, "Paper", &sample("Other", "Doe", Some(2025)));
    let sub = inner.join("text");
    fs::create_dir(&sub).unwrap();
    fs::write(
        inner.join(YAML),
        "type: article\ntitle: Test\nauthors: []\ncustom: {z: 4, a: false}\n",
    )
    .unwrap();
    command(&sub)
        .args(["custom", "Paper"])
        .assert()
        .success()
        .stdout("a: false\nz: 4\n");
    assert_eq!(result(root, &["custom", "Paper"])["custom"], json!({}));
    for key in ["Pap", "Missing", "../Paper"] {
        command(&sub)
            .args(["custom", key])
            .assert()
            .code(1)
            .stdout("");
    }
}

// Scenario: typed writes round-trip, shell reads preserve whitespace and listings are sorted.
// Requirements: REQ-124, REQ-125, REQ-126, REQ-127, REQ-130
#[test]
fn typed_reads_writes_and_listings() {
    let dir = project(FIELDS);
    let root = dir.path();
    let bib = command(root)
        .arg("export")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    for (name, input, expected) in [
        ("status", "done", json!("done")),
        ("score", "5", json!(5)),
        ("score", "+0", json!(0)),
        ("included", "false", json!(false)),
        ("cust-label", "", json!("")),
    ] {
        let written = result(root, &["custom", "Paper", name, input]);
        assert_eq!(
            written,
            json!({"citation_key":"Paper","property_key":name,"value":expected})
        );
        assert_eq!(result(root, &["custom", "Paper", name]), written);
    }
    command(root)
        .args(["custom", "Paper", "cust-batch", "001", "--lenient"])
        .assert()
        .success()
        .stdout("")
        .stderr("");
    let expected =
        json!({"cust-batch":"001","cust-label":"","included":false,"score":0,"status":"done"});
    assert_eq!(result(root, &["show", "Paper"])["custom"], expected);
    assert_eq!(
        result(root, &["custom", "Paper"]),
        json!({"citation_key":"Paper","custom":expected})
    );
    command(root)
        .args(["custom", "Paper"])
        .assert()
        .success()
        .stdout("cust-batch: 001\ncust-label: \"\"\nincluded: false\nscore: 0\nstatus: done\n");
    command(root)
        .args(["custom", "Paper", "included"])
        .assert()
        .success()
        .stdout("false\n");
    command(root)
        .args(["custom", "Paper", "cust-label"])
        .assert()
        .success()
        .stdout("\n");
    let label = "  abc\nnext line  ";
    command(root)
        .args(["custom", "Paper", "cust-label", label])
        .assert()
        .success()
        .stdout("");
    command(root)
        .args(["custom", "Paper", "cust-label"])
        .assert()
        .success()
        .stdout(format!("{label}\n"));
    command(root)
        .args(["custom", "Paper"])
        .assert()
        .success()
        .stdout(contains("cust-label: \"  abc\\nnext line  \"\n"));
    command(root).arg("export").assert().success().stdout(bib);
    assert_eq!(
        result(root, &["search", "001"])["matching_reference_count"],
        0
    );
}

// Scenario: field discovery reports types and constraints, including signed limits.
// Requirements: REQ-122, REQ-124, REQ-126, REQ-127
#[test]
fn field_listing_and_integer_limits() {
    let dir = project(FIELDS);
    let root = dir.path();
    command(root).args(["custom","--list-fields"]).assert().success()
        .stdout("cust-label: string\nincluded: boolean\nscore: integer minimum=0 maximum=5\nstatus: string enum=[\"new\",\"done\"] — Review status\n");
    let fields = result(root, &["custom", "--list-fields"]);
    assert_eq!(
        fields["custom_fields"]["status"],
        json!({"type":"string","description":"Review status","enum":["new","done"]})
    );
    assert_eq!(
        fields["custom_fields"]["score"],
        json!({"type":"integer","minimum":0,"maximum":5})
    );
    configure(root, "custom_fields: {n: {type: integer}}");
    for limit in [i64::MIN, i64::MAX] {
        assert_eq!(
            result(root, &["custom", "Paper", "n", "--", &limit.to_string()])["value"],
            limit
        );
        assert_eq!(result(root, &["custom", "Paper", "n"])["value"], limit);
    }
    for value in [
        "-9223372036854775809",
        "9223372036854775808",
        "1.2",
        "0xff",
        " 2",
    ] {
        command(root)
            .args(["custom", "Paper", "n", "--", value])
            .assert()
            .code(1)
            .stdout("");
    }
}

// Scenario: strict, lenient and usage failures leave the original document unchanged.
// Requirements: REQ-123, REQ-124, REQ-125, REQ-127, REQ-129
#[test]
fn rejected_inputs_and_json_failures() {
    let dir = project(FIELDS);
    let root = dir.path();
    let original = fs::read(root.join(YAML)).unwrap();
    command(root)
        .args(["custom", "Paper", "batch", "001"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains("--lenient"));
    for (property, value) in [
        ("status", "Done"),
        ("score", "6"),
        ("included", "True"),
        ("title", "other"),
        ("citation-key", "x"),
        ("pdf-filename", "x"),
        ("container_title", "x"),
        ("custom", "x"),
        ("a--b", "x"),
        ("Bad", "x"),
        ("x-", "x"),
        ("1value", "x"),
    ] {
        command(root)
            .args(["custom", "Paper", property, value, "--lenient"])
            .assert()
            .code(1)
            .stdout("");
    }
    for (args, code) in [
        (vec!["custom", "Paper", "unset"], 1),
        (vec!["custom", "Paper", "score", "--lenient"], 2),
        (vec!["custom", "Paper", "--lenient"], 2),
        (vec!["custom", "--list-fields", "--lenient"], 2),
        (vec!["custom", "--list-fields", "Paper"], 2),
        (vec!["custom"], 2),
    ] {
        let output = command(root)
            .args(args)
            .arg("--json")
            .assert()
            .code(code)
            .stdout("");
        let error: Value = serde_json::from_slice(&output.get_output().stderr).unwrap();
        assert_eq!(error["schema_version"], 1);
        assert_eq!(error["operation_status"], "failure");
        assert_eq!(error["command"], "custom");
        assert!(error["error"]["message"].is_string());
    }
    assert_eq!(fs::read(root.join(YAML)).unwrap(), original);
}

// Scenario: invalid definitions fail discovery and writes, including duplicate YAML keys.
// Requirements: REQ-122, REQ-123, REQ-128, REQ-129
#[test]
fn invalid_declarations_identify_the_field() {
    let dir = project("");
    let root = dir.path();
    let original = fs::read(root.join(YAML)).unwrap();
    for fields in [
        "[]",
        "null",
        "{title: {type: string}}",
        "{wrong-field: {}}",
        "{wrong-field: {type: number}}",
        "{wrong-field: {type: string, pattern: xx}}",
        "{wrong-field: {type: integer, minimum: 5, maximum: 2}}",
        "{wrong-field: {type: string, minimum: 5}}",
        "{wrong-field: {type: string, description: true}}",
        "{wrong-field: {type: integer, minimum: 2, enum: [1]}}",
        "{wrong-field: {type: boolean, enum: [yes]}}",
        "{wrong-field: {type: string, enum: []}}",
        "{wrong-field: {type: string, enum: [a, a]}}",
        "{wrong-field: {type: string, type: integer}}",
        "{wrong-field: {type: string}, wrong-field: {type: boolean}}",
    ] {
        configure(root, &format!("custom_fields: {fields}"));
        let field = if fields.contains("wrong-field:") {
            "wrong-field"
        } else if fields.contains("title") {
            "title"
        } else {
            "custom_fields"
        };
        command(root)
            .args(["custom", "--list-fields"])
            .assert()
            .code(1)
            .stdout("")
            .stderr(contains("config.yaml"))
            .stderr(contains(field));
        command(root)
            .args(["custom", "Paper", "foo", "x", "--lenient"])
            .assert()
            .code(1)
            .stdout("");
        let output = command(root)
            .args(["doctor", "--no-network"])
            .assert()
            .code(1)
            .stdout(contains("config.yaml"))
            .stdout(contains(field));
        assert!(
            !String::from_utf8_lossy(&output.get_output().stdout).contains("configuration valid")
        );
    }
    assert_eq!(fs::read(root.join(YAML)).unwrap(), original);
}

// Scenario: malformed stored data identifies the reference and cannot be overwritten.
// Requirements: REQ-122, REQ-123, REQ-128, REQ-129, REQ-130
#[test]
fn invalid_stored_data_is_diagnosed() {
    let dir = project("");
    let root = dir.path();
    let original = fs::read_to_string(root.join(YAML)).unwrap();
    for (bad, expected) in [
        ("custom: null", "custom"),
        ("custom: []", "custom"),
        ("custom: {pdf-sha256: invalid}", "pdf-sha256"),
        ("custom: {x-key: [], value: true}", "x-key"),
        ("custom: {x-key: null}", "x-key"),
        ("custom: {x-key: 1.2}", "x-key"),
        ("custom: {x-key: {}}", "x-key"),
        ("custom: {x-key: a, x-key: b}", "x-key"),
        ("custom: {}\ncustom: {}", "custom"),
        ("unknown: true", "unknown"),
    ] {
        let text = format!("{original}{bad}\n");
        fs::write(root.join(YAML), &text).unwrap();
        command(root)
            .args(["doctor", "--no-network"])
            .assert()
            .code(1)
            .stdout(contains("Paper"))
            .stdout(contains("ref.yaml"))
            .stdout(contains(expected));
        command(root)
            .args(["custom", "Paper", "other", "v", "--lenient"])
            .assert()
            .code(1)
            .stdout("");
        assert_eq!(fs::read_to_string(root.join(YAML)).unwrap(), text);
    }
}

// Scenario: users can inspect and repair stale declarations independently, then remove definitions.
// Requirements: REQ-121, REQ-125, REQ-126, REQ-128
#[test]
fn schema_changes_do_not_coerce_stored_values() {
    let dir = project("");
    let root = dir.path();
    command(root)
        .args(["custom", "Paper", "score", "4", "--lenient"])
        .assert()
        .success();
    let file = root.join(YAML);
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, format!("{text}  included: 2\n")).unwrap();
    configure(root, FIELDS);
    assert_eq!(result(root, &["custom", "Paper", "score"])["value"], "4");
    command(root)
        .args(["doctor", "--no-network"])
        .assert()
        .code(1)
        .stdout(contains("custom.score: expected integer"))
        .stdout(contains("custom.included: expected boolean"));
    result(root, &["custom", "Paper", "score", "4"]);
    assert_eq!(result(root, &["custom", "Paper", "included"])["value"], 2);
    result(root, &["custom", "Paper", "included", "false"]);
    command(root)
        .args(["doctor", "--no-network"])
        .assert()
        .success();
    configure(root, "custom_fields: {score: {type: integer, maximum: 3}}");
    command(root)
        .args(["doctor", "--no-network"])
        .assert()
        .code(1)
        .stdout(contains("custom.score: expected a maximum of 3"));
    configure(root, "");
    command(root)
        .args(["doctor", "--no-network"])
        .assert()
        .success();
    assert_eq!(result(root, &["custom", "Paper", "score"])["value"], 4);
    command(root)
        .args(["custom", "Paper", "score", "2"])
        .assert()
        .code(1);
}

// Scenario: only the target changes, PDF rewrites preserve custom values and no-op writes preserve the file.
// Requirements: REQ-129, REQ-130
#[test]
fn metadata_and_attachments_survive_updates() {
    let dir = project(FIELDS);
    let root = dir.path();
    let repo = Repository::discover(root).unwrap();
    add(&repo, "Other", &sample("Extra", "Jones", Some(2021)));
    let other = root.join(".ref/refs/Other/ref.yaml");
    let other_before = fs::read(&other).unwrap();
    let key = CitationKey::new("Paper").unwrap();
    let file = root.join(YAML);
    let metadata = fs::read_to_string(&file).unwrap();
    fs::write(&file, format!("{metadata}date: 2024\ntags: []\n")).unwrap();
    let mut before: serde_yaml::Value =
        serde_yaml::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    repo.set_custom(&key, "score", "4", false).unwrap();
    before["custom"] = serde_yaml::from_str("{score: 4}").unwrap();
    let after: serde_yaml::Value =
        serde_yaml::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(before, after);

    let input = root.join("input.pdf");
    fs::write(&input, b"source bytes").unwrap();
    repo.attach(&key, &input).unwrap();
    let attached = repo.load_reference(&key).unwrap();
    assert_eq!(attached.custom["score"], r#ref::custom::Scalar::Integer(4));
    let text = format!(
        "# preserve on no-op\n{}",
        fs::read_to_string(&file).unwrap()
    );
    fs::write(&file, &text).unwrap();
    let modified = fs::metadata(&file).unwrap().modified().unwrap();
    repo.set_custom(&key, "score", "+4", false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), modified);
    repo.set_custom(&key, "included", "false", false).unwrap();
    let updated = repo.load_reference(&key).unwrap();
    assert_eq!(attached.added_at, updated.added_at);
    assert_eq!(attached.pdf_sha256, updated.pdf_sha256);
    assert_eq!(attached.pdf_path, updated.pdf_path);
    assert_eq!(
        fs::read(updated.pdf_path.unwrap()).unwrap(),
        b"source bytes"
    );
    repo.rename(&key, &CitationKey::new("Renamed").unwrap())
        .unwrap();
    assert_eq!(
        result(root, &["custom", "Renamed"])["custom"],
        json!({"score":4,"included":false})
    );
    assert_eq!(fs::read(other).unwrap(), other_before);
}

// Scenario: simultaneous CLI writers either persist both updates or fail one explicitly.
// Requirement: REQ-129
#[test]
fn concurrent_updates_never_lose_a_successful_write() {
    let dir = project(FIELDS);
    let root = dir.path();
    let ready = Barrier::new(2);
    let write = |property: &str, value: &str| {
        let mut cmd = command(root);
        cmd.args(["custom", "Paper", property, value]);
        ready.wait();
        cmd.output().unwrap()
    };
    let (a, b) = thread::scope(|s| {
        let other = s.spawn(|| write("score", "5"));
        (write("included", "true"), other.join().unwrap())
    });
    let properties = result(root, &["custom", "Paper"])["custom"].clone();
    assert!(a.status.success() || b.status.success());
    for (out, key, expected) in [(a, "included", json!(true)), (b, "score", json!(5))] {
        assert!(out.stdout.is_empty());
        if out.status.success() {
            assert_eq!(properties[key], expected);
        } else {
            assert_eq!(out.status.code(), Some(1));
            assert!(!out.stderr.is_empty());
            assert!(properties.get(key).is_none());
        }
    }
}

// Scenario: help and the static schema agree about user-defined fields and reservations.
// Requirements: REQ-123, REQ-131
#[test]
fn schema_and_help_cover_the_public_contract() {
    let dir = project("");
    command(dir.path())
        .args(["custom", "--help"])
        .assert()
        .success()
        .stdout(contains("--list-fields"))
        .stdout(contains("--lenient"))
        .stdout(contains("The `cust-` prefix is permanently reserved"));
    let schema: Value = serde_json::from_str(include_str!("../schema/ref.schema.json")).unwrap();
    let properties = schema["properties"].as_object().unwrap();
    let custom = &properties["custom"];
    assert_eq!(
        custom["additionalProperties"]["type"],
        json!(["string", "integer", "boolean"])
    );
    let reserved = custom["propertyNames"]["not"]["enum"].as_array().unwrap();
    for key in properties.keys() {
        let hyphenated = key.replace('_', "-");
        assert!(reserved.contains(&json!(hyphenated)));
        assert!(r#ref::custom::validate_key(&hyphenated).is_err());
    }
}
