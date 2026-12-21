use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

fn cli() -> Command {
    Command::cargo_bin("neuralbridge").expect("binary builds")
}

#[test]
fn version_is_printed() {
    cli()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("NeuralBridge 0.1.0"));
}

#[test]
fn i18n_check_works_with_an_isolated_data_dir() {
    let dir = tempfile::tempdir().unwrap();
    let output = cli()
        .args(["i18n", "check", "--json", "--data-dir"])
        .arg(dir.path())
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["issues"].as_array().unwrap().len(), 0);
}

#[test]
fn unknown_command_uses_stable_error_code() {
    let dir = tempfile::tempdir().unwrap();
    let output = cli()
        .args(["not-a-command", "--json", "--data-dir"])
        .arg(dir.path())
        .assert()
        .code(2)
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "usage_unknown_command");
}

#[test]
fn missing_snapshot_is_reported_without_side_effects() {
    let dir = tempfile::tempdir().unwrap();
    let output = cli()
        .args(["hw", "show", "--json", "--data-dir"])
        .arg(dir.path())
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let value: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["error"]["code"], "hardware_snapshot_missing");
}
