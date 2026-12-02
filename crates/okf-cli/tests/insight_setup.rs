use serde_json::Value;
use std::process::Command;

#[test]
fn insight_cli_exposes_setup_status_and_remove() {
    let output = Command::new(env!("CARGO_BIN_EXE_okf-agent"))
        .args(["insight", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("setup"));
    assert!(help.contains("status"));
    assert!(help.contains("remove"));
    let setup = Command::new(env!("CARGO_BIN_EXE_okf-agent"))
        .args(["insight", "setup", "--help"])
        .output()
        .unwrap();
    assert!(setup.status.success());
    assert!(String::from_utf8_lossy(&setup.stdout).contains("--source"));
}

#[test]
fn insight_cli_rejects_unsupported_client_before_side_effects() {
    let output = Command::new(env!("CARGO_BIN_EXE_okf-agent"))
        .args(["insight", "setup", "--client", "cursor"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cursor"));
}

#[test]
fn insight_capabilities_lists_management_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_okf-agent"))
        .arg("capabilities")
        .output()
        .unwrap();
    assert!(output.status.success());
    let capabilities: Value = serde_json::from_slice(&output.stdout).unwrap();
    let commands = capabilities["implemented"].as_array().unwrap();
    for command in ["insight setup", "insight status", "insight remove"] {
        assert!(commands.contains(&Value::from(command)));
    }
}
