#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Output, Stdio};

fn run_with_stdout_already_closed(command: &mut Command) -> Output {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    command
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(Stdio::piped())
        .output()
        .unwrap()
}

fn assert_died_quietly_of_sigpipe(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("panicked"),
        "stderr carried a panic: {stderr}"
    );
    assert_eq!(
        output.status.signal(),
        Some(libc::SIGPIPE),
        "status {:?}, stderr: {stderr}",
        output.status
    );
}

#[test]
fn help_into_a_closed_pipe_ends_quietly_by_sigpipe() {
    let output =
        run_with_stdout_already_closed(Command::new(env!("CARGO_BIN_EXE_mfp")).arg("--help"));
    assert_died_quietly_of_sigpipe(&output);
}

#[test]
fn a_subcommand_writing_into_a_closed_pipe_ends_quietly_by_sigpipe() {
    let scratch = tempfile::tempdir().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_mfp"));
    command
        .args(["status", "--json"])
        .env("MFP_SOCKET", scratch.path().join("absent.sock"))
        .env("MFP_CONFIG_DIR", scratch.path().join("config"))
        .env("MFP_CACHE_DIR", scratch.path().join("cache"))
        .env("MFP_STATE_DIR", scratch.path().join("state"))
        .env("MFP_DAEMON", scratch.path().join("no-such-daemon"))
        .env("MFP_NO_UPDATE_CHECK", "1");
    let output = run_with_stdout_already_closed(&mut command);
    assert_died_quietly_of_sigpipe(&output);
}
