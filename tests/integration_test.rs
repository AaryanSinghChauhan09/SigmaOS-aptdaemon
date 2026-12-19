// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use aptdaemon::parse_policy;
use std::process::Command;

#[test]
fn parse_policy_detects_upgradable_package() {
    // Arrange
    let text = "curl:\n  Installed: 8.5.0-1\n  Candidate: 8.10.1-1\n  Version table:\n     8.10.1-1 500\n *** 8.5.0-1 100\n";

    // Act
    let policy = parse_policy(text, "curl").expect("parse policy");

    // Assert
    assert!(policy.upgradable);
    assert_eq!(policy.installed, "8.5.0-1");
    assert_eq!(policy.candidate, "8.10.1-1");
}

#[test]
fn cli_help_and_no_args_exit_codes() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_SigmaOS-aptdaemon");

    // Act
    let help = Command::new(bin).arg("--help").output().expect("help");
    let no_args = Command::new(bin).output().expect("no args");

    // Assert
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("sigmaos-aptdaemon"));
    assert_eq!(no_args.status.code(), Some(2));
}
