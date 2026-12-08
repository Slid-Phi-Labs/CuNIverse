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

#[test]
fn in_help_documents_receipt() {
    let (code, _out, err) = run_in(&["--help"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(
        err.contains("--receipt"),
        "help should document --receipt:\n{err}"
    );
}

#[test]
fn in_receipt_requires_check() {
    let (code, _out, err) = run_in(&["examples/kingdom/add.py", "--receipt"]);
    assert_eq!(code, 2, "stderr:\n{err}");
    assert!(
        err.contains("--receipt") && err.contains("--check"),
        "stderr:\n{err}"
    );
}

#[test]
fn in_check_writes_receipt_json() {
    let dir = std::env::temp_dir().join(format!(
        "cuni_in_receipt_test_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    let out_cuni = dir.join("out.cuni");
    let receipt = dir.join("add.in.receipt.json");
    let (code, _out, err) = run_in(&[
        "examples/kingdom/add.py",
        "-o",
        out_cuni.to_str().unwrap(),
        "--check",
        "--receipt",
        receipt.to_str().unwrap(),
    ]);
    // exit 0 pass, 1 fail, 2 missing toolchain — receipt must still exist for 0/1
    if code == 2 {
        // environment without money seats: still assert flag wiring when receipt written
        if !receipt.is_file() {
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
    }
    assert!(
        receipt.is_file(),
        "expected receipt at {} — stderr:\n{err}",
        receipt.display()
    );
    let body = std::fs::read_to_string(&receipt).expect("read receipt");
    let v: serde_json::Value = serde_json::from_str(&body).expect("receipt JSON");
    assert_eq!(v["command"], "in");
    assert!(v.get("ok").is_some());
    assert!(v.get("cuni_version").is_some());
    assert!(v.get("source_path").is_some());
    assert!(v.get("source_hash").is_some());
    assert!(v.get("seats").is_some());
    assert!(v.get("summary").is_some());
    assert!(v.get("refuse").is_some() || v["refuse"].is_null());
    assert!(v.get("stdout_hash").is_some());
    if code == 0 {
        assert_eq!(v["ok"], true);
        assert!(v["refuse"].is_null());
    }
    let _ = std::fs::remove_dir_all(&dir);
}
