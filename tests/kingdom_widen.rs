//! Kingdom forge — widened py/go/js ingest subset.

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
fn widen_py_if_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/py_if.py"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def abs_diff"), "stdout:\n{out}");
    assert!(out.contains("if ") && out.contains("els"), "stdout:\n{out}");
    assert!(out.contains("say("), "stdout:\n{out}");
}

#[test]
fn widen_py_while_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/py_while.py"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("whl "), "expected whl:\n{out}");
    assert!(out.contains("mut "), "expected mut for counter:\n{out}");
    assert!(out.contains("say("), "stdout:\n{out}");
}

#[test]
fn widen_py_elif_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/py_elif.py"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def grade"), "stdout:\n{out}");
    assert!(out.contains("els"), "stdout:\n{out}");
}

#[test]
fn widen_py_import_still_refused() {
    let (code, _out, err) = run_in(&["examples/kingdom/refuse_import.py"]);
    assert_eq!(code, 1, "stderr:\n{err}");
    assert!(
        err.contains("OUTSIDE_SUBSET") || err.contains("import"),
        "expected OUTSIDE_SUBSET refuse:\n{err}"
    );
}

#[test]
fn widen_go_multi_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/go_multi.go"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def add"), "stdout:\n{out}");
    assert!(out.contains("say(add("), "stdout:\n{out}");
}

#[test]
fn widen_go_elseif_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/go_elseif.go"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def grade"), "stdout:\n{out}");
    assert!(out.contains("els"), "stdout:\n{out}");
}

#[test]
fn widen_js_multi_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/js_multi.js"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def add"), "stdout:\n{out}");
    assert!(out.contains("let x"), "stdout:\n{out}");
}

#[test]
fn widen_js_elseif_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/js_elseif.js"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def grade"), "stdout:\n{out}");
    assert!(out.contains("els"), "stdout:\n{out}");
}

#[test]
fn widen_js_ifelse_ingests() {
    let (code, out, err) = run_in(&["examples/kingdom/widen/js_ifelse.js"]);
    assert_eq!(code, 0, "stderr:\n{err}");
    assert!(out.contains("def abs_diff"), "stdout:\n{out}");
    assert!(out.contains("if ") && out.contains("els"), "stdout:\n{out}");
}
