//! Black-box tests for `cuni in` — Kingdom stranger gate.

use std::path::PathBuf;
use std::process::Command;

fn cuni_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_cuni"))
}

fn run_in(args: &[&str]) -> (u32, String, String) {
    let output = Command::new(cuni_bin())
        .arg("in")
        .args(args)
        .output()
        .expect("spawn cuni in");
    let code = output.status.code().unwrap_or(1) as u32;
    (
        code,
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn in_help_exit_0() {
    let (code, _out, err) = run_in(&["--help"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(
        err.contains("cuni in") || err.contains("Kingdom"),
        "help should mention the gate:\n{err}"
    );
}

#[test]
fn in_help_short_exit_0() {
    let (code, _, _) = run_in(&["-h"]);
    assert_eq!(code, 0);
}

#[test]
fn in_missing_file_exit_2() {
    let (code, _out, err) = run_in(&[]);
    assert_eq!(code, 2, "stderr:\n{err}");
}

#[test]
fn in_unknown_flag_exit_2() {
    let (code, _out, err) = run_in(&["--nope", "examples/kingdom/add.py"]);
    assert_eq!(code, 2, "stderr:\n{err}");
}

#[test]
fn in_missing_path_exit_2() {
    let (code, _out, err) = run_in(&["examples/kingdom/does-not-exist.py"]);
    // I/O refuse → exit 1 (not usage 2)
    assert_eq!(code, 1, "stderr:\n{err}");
    assert!(
        err.contains("IO") || err.contains("couldn't read") || err.contains("refuse"),
        "stderr:\n{err}"
    );
}

#[test]
fn in_add_py_stdout_cuni() {
    let (code, out, err) = run_in(&["examples/kingdom/add.py"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(
        out.contains("def add") && out.contains("say("),
        "expected ingested .cuni on stdout:\n{out}"
    );
}

#[test]
fn in_refuse_import_outside_subset() {
    let (code, _out, err) = run_in(&["examples/kingdom/refuse_import.py"]);
    assert_eq!(code, 1, "stderr:\n{err}");
    assert!(
        err.contains("OUTSIDE_SUBSET") || err.contains("import"),
        "expected OUTSIDE_SUBSET refuse:\n{err}"
    );
}

#[test]
fn in_from_unknown_seat() {
    let (code, _out, err) = run_in(&["examples/kingdom/add.py", "--from", "not-a-seat"]);
    assert_eq!(code, 1, "stderr:\n{err}");
    assert!(
        err.contains("UNKNOWN_SEAT"),
        "expected UNKNOWN_SEAT:\n{err}"
    );
}
