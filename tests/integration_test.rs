use assert_cmd::prelude::*;
use dtime::{Config, DateTimeInfo};
use predicates::prelude::*;
use std::process::Command;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("dtime"));
}

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.arg("--version");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn test_cli_default_output() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Local Time"));
}

#[test]
fn test_cli_json_output() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.arg("--format").arg("json");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"local_time\""));
}

#[test]
fn test_cli_plain_output() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.arg("--format").arg("plain");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("System Time Information"));
}

#[test]
fn test_cli_no_color() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.arg("--no-color");
    cmd.assert().success();
}

#[test]
fn test_cli_iso_format() {
    let mut cmd = Command::cargo_bin("dtime").unwrap();
    cmd.arg("--iso");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("ISO 8601"));
}
