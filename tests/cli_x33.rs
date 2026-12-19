//! Binary contract for betterment x33. Each case is one CLI promise.

use std::process::Command;

fn cuni(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cuni"))
        .args(args)
        .output()
        .expect("spawn cuni");
    let code = out.status.code().unwrap_or(1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (code, stdout, stderr)
}

fn help_ok(args: &[&str]) {
    let (code, _out, err) = cuni(args);
    assert_eq!(code, 0, "{args:?} stderr={err}");
    assert!(err.contains("Exactness or refuse"), "{args:?} stderr={err}");
}

fn usage(args: &[&str]) {
    let (code, out, err) = cuni(args);
    assert_eq!(code, 2, "{args:?} stdout={out} stderr={err}");
}

#[test]
fn help_command() {
    help_ok(&["help"]);
}
#[test]
fn check_help() {
    help_ok(&["check", "--help"]);
}
#[test]
fn check_help_short() {
    help_ok(&["check", "-h"]);
}
#[test]
fn emit_help() {
    help_ok(&["emit", "--help"]);
}
#[test]
fn run_help() {
    help_ok(&["run", "--help"]);
}
#[test]
fn ingest_help() {
    help_ok(&["ingest", "--help"]);
}
#[test]
fn prove_help() {
    help_ok(&["prove", "--help"]);
}
#[test]
fn audit_help() {
    help_ok(&["audit", "--help"]);
}
#[test]
fn version_help() {
    help_ok(&["version", "--help"]);
}
#[test]
fn bare_help() {
    help_ok(&["--help"]);
}
#[test]
fn version_string() {
    let (code, out, err) = cuni(&["version"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("cuni 0.10.0"), "{out}");
}
#[test]
fn dash_version() {
    let (code, out, _) = cuni(&["--version"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("cuni 0.10.0"), "{out}");
}
#[test]
fn no_args() {
    usage(&[]);
}
#[test]
fn check_missing_path() {
    let (code, out, _) = cuni(&["check"]);
    assert_eq!(code, 2);
    assert!(out.is_empty(), "{out}");
}
#[test]
fn check_json_missing_path_is_silent() {
    let (code, out, _) = cuni(&["check", "--json"]);
    assert_eq!(code, 2);
    assert!(out.is_empty(), "{out}");
}
#[test]
fn check_only_missing() {
    usage(&["check", "--only"]);
}
#[test]
fn check_only_empty() {
    usage(&["check", "--only", ","]);
}
#[test]
fn check_only_unknown_seat() {
    usage(&["check", "--only", "not-a-seat"]);
}
#[test]
fn check_timeout_missing() {
    usage(&["check", "--timeout"]);
}
#[test]
fn check_timeout_zero() {
    usage(&["check", "--timeout", "0"]);
}
#[test]
fn check_timeout_flag() {
    usage(&["check", "--timeout", "--json"]);
}
#[test]
fn check_sign_missing() {
    usage(&["check", "--sign"]);
}
#[test]
fn check_sign_flag() {
    usage(&["check", "--sign", "--json"]);
}
#[test]
fn check_all_and_only() {
    usage(&["check", "--all", "--only", "py", "law.cuni"]);
}
#[test]
fn run_missing() {
    usage(&["run"]);
}
#[test]
fn run_two_files() {
    usage(&["run", "a.cuni", "b.cuni"]);
}
#[test]
fn run_lang_missing() {
    usage(&["run", "--lang"]);
}
#[test]
fn run_lang_flag() {
    usage(&["run", "--lang", "--timeout"]);
}
#[test]
fn run_lang_unknown() {
    usage(&["run", "--lang", "not-a-seat"]);
}
#[test]
fn run_timeout_zero() {
    usage(&["run", "--timeout", "0"]);
}
#[test]
fn ingest_missing() {
    usage(&["ingest"]);
}
#[test]
fn ingest_output_missing() {
    usage(&["ingest", "-o"]);
}
#[test]
fn ingest_two_files() {
    usage(&["ingest", "a.py", "b.py"]);
}
#[test]
fn prove_missing() {
    usage(&["prove"]);
}
#[test]
fn prove_against_missing() {
    usage(&["prove", "--against"]);
}
#[test]
fn prove_two_files() {
    usage(&["prove", "a.cuni", "b.cuni"]);
}
#[test]
fn audit_missing() {
    usage(&["audit"]);
}
#[test]
fn audit_against_missing() {
    usage(&["audit", "--against"]);
}
#[test]
fn audit_signer_missing() {
    usage(&["audit", "--signer"]);
}
#[test]
fn audit_out_missing() {
    usage(&["audit", "--out"]);
}
#[test]
fn emit_py_missing() {
    usage(&["emit", "--emit-py"]);
}
#[test]
fn emit_unknown_seat() {
    usage(&["emit", "--emit", "not-a-seat", "out.txt"]);
}
#[test]
fn version_extra_arg() {
    usage(&["version", "nope"]);
}
#[test]
fn list_langs() {
    let (code, out, err) = cuni(&["emit", "--list-langs"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.lines().any(|l| l.starts_with("py\t")), "{out}");
}
