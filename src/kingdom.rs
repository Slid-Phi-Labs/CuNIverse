//! Kingdom stranger gate: `cuni in` — ingest → optional check / emit, or refuse.

use crate::check;
use crate::emit;
use crate::ingest;
use crate::langs;
use crate::said;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

/// Default money seats — same set as top-level `cuni check`.
const DEFAULT_CHECK_SEATS: &[&str] = &["py", "rs", "go", "java", "sql", "js"];

fn usage() {
    eprintln!(
        "\
cuni in <file> [-o out.cuni] [--from seat] [--check] [--all] [--to seat] [--receipt [path]]
cuni in --help

Kingdom front gate: foreign code → .cuni (or refuse). See docs/KINGDOM.md,
docs/UNIVERSAL_INGEST.md.

  -o PATH       write ingested .cuni to PATH
  --from seat   declare ingest seat (py, go, js, ts, c, cpp, rs, …, cuni);
                otherwise seat is taken from the file extension
  --check       after ingest, run the money-seat exactness gate (exit 0/1)
  --all         with --check, run the full catalog instead of money seats
  --to seat     emit one catalog seat to stdout (after ingest)
  --receipt [path]
                with --check, write Kingdom ingest receipt JSON (pass or fail).
                Default path: <stem>.in.receipt.json next to -o, else under the
                system temp dir. Explicit path overrides.

Without -o / --check / --to, prints .cuni on stdout.
Refuse taxonomy codes: UNKNOWN_SEAT, OUTSIDE_SUBSET, UNINFERABLE, SELF_CHECK, IO, EMPTY.

Receipt fields: ok, cuni_version, source_path, source_hash (sha256 of foreign
bytes), seats, stdout_hash, summary, refuse (null on pass), command \"in\".
"
    );
}

fn work_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), nanos))
}

/// Default receipt path: `<stem>.in.receipt.json` beside `-o`, else system temp.
fn default_receipt_path(input: &str, output: Option<&str>) -> PathBuf {
    let stem = Path::new(input)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("in");
    let name = format!("{stem}.in.receipt.json");
    if let Some(out) = output {
        let parent = Path::new(out).parent().unwrap_or_else(|| Path::new("."));
        parent.join(name)
    } else {
        std::env::temp_dir().join(name)
    }
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

/// Kingdom `cuni in --check` receipt. Seats / stdout_hash / summary come from
/// the check report (same contract shape as `cuni check --receipt` seats).
fn kingdom_receipt_json(
    ok: bool,
    source_path: &str,
    foreign_hash: &str,
    report: &check::CheckReport,
    refuse: Option<&str>,
) -> String {
    let mut seats = Vec::new();
    for t in &report.targets {
        let kind = langs::LANGS
            .iter()
            .find(|l| l.id == t.target)
            .map(emit::seat_kind)
            .unwrap_or(emit::SeatKind::Lowering);
        let kind = match kind {
            emit::SeatKind::Native => "native",
            emit::SeatKind::Lowering => "lowering",
        };
        seats.push(serde_json::json!({
            "id": t.target,
            "seat": kind,
            "emit": t.emit_ok,
            "run": t.run_ok,
        }));
    }
    let stdout_hash = check::gold_stdout(report)
        .map(|g| hex_sha256(g.as_bytes()))
        .or_else(|| {
            report
                .targets
                .iter()
                .find(|t| t.compares_stdout)
                .and_then(|t| t.stdout.as_deref())
                .map(|g| hex_sha256(g.as_bytes()))
        })
        .unwrap_or_default();
    let refuse_val = match refuse {
        Some(s) => serde_json::Value::String(s.to_string()),
        None => serde_json::Value::Null,
    };
    let body = serde_json::json!({
        "ok": ok,
        "cuni_version": env!("CARGO_PKG_VERSION"),
        "source_path": source_path,
        "source_hash": foreign_hash,
        "seats": seats,
        "stdout_hash": stdout_hash,
        "summary": report.summary,
        "refuse": refuse_val,
        "command": "in",
    });
    format!(
        "{}\n",
        serde_json::to_string_pretty(&body).unwrap_or_else(|_| "{}".into())
    )
}

fn write_receipt(path: &Path, body: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("receipt {}: {e}", path.display()))?;
        }
    }
    fs::write(path, body).map_err(|e| format!("receipt {}: {e}", path.display()))
}

pub fn cmd_in(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        usage();
        return ExitCode::SUCCESS;
    }
    if args.is_empty() {
        eprintln!("cuni in: missing file");
        usage();
        return ExitCode::from(2);
    }

    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut from: Option<String> = None;
    let mut to: Option<String> = None;
    let mut do_check = false;
    let mut all = false;
    let mut want_receipt = false;
    let mut receipt_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("cuni in: -o requires a path");
                    return ExitCode::from(2);
                };
                output = Some(v.clone());
                i += 2;
            }
            "--from" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("cuni in: --from requires a seat id");
                    return ExitCode::from(2);
                };
                from = Some(v.clone());
                i += 2;
            }
            "--to" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("cuni in: --to requires a seat id");
                    return ExitCode::from(2);
                };
                to = Some(v.clone());
                i += 2;
            }
            "--check" => {
                do_check = true;
                i += 1;
            }
            "--all" => {
                all = true;
                i += 1;
            }
            "--receipt" => {
                want_receipt = true;
                if let Some(v) = args.get(i + 1) {
                    if !v.starts_with('-') {
                        receipt_path = Some(v.clone());
                        i += 2;
                        continue;
                    }
                }
                i += 1;
            }
            s if s.starts_with('-') => {
                eprintln!("cuni in: unknown flag `{s}` (try --help)");
                return ExitCode::from(2);
            }
            _ => {
                if input.is_some() {
                    eprintln!("cuni in: unexpected argument `{}`", args[i]);
                    return ExitCode::from(2);
                }
                input = Some(args[i].clone());
                i += 1;
            }
        }
    }

    let Some(input) = input else {
        eprintln!("cuni in: missing file");
        usage();
        return ExitCode::from(2);
    };

    if all && !do_check {
        eprintln!("cuni in: --all requires --check");
        return ExitCode::from(2);
    }
    if want_receipt && !do_check {
        eprintln!("cuni in: --receipt requires --check");
        return ExitCode::from(2);
    }

    if let Some(ref seat) = from {
        if !ingest::is_ingest_seat(seat) {
            eprintln!("cuni in: ingest: refuse UNKNOWN_SEAT — `{seat}` is not a catalog language");
            return ExitCode::FAILURE;
        }
    }

    let foreign_bytes = match fs::read(&input) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cuni in: ingest: refuse IO — couldn't read {input}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let foreign_hash = said::sha256_hex(&foreign_bytes);

    let cuni = match &from {
        Some(seat) => ingest::ingest_from(Path::new(&input), seat),
        None => ingest::ingest_file(Path::new(&input)),
    };
    let cuni = match cuni {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cuni in: {e}");
            return ExitCode::FAILURE;
        }
    };

    let work = work_dir("cuni_in");
    if let Err(e) = fs::create_dir_all(&work) {
        eprintln!("cuni in: {e}");
        return ExitCode::FAILURE;
    }
    let cuni_path = work.join("in.cuni");
    if let Err(e) = fs::write(&cuni_path, &cuni) {
        eprintln!("cuni in: {e}");
        return ExitCode::FAILURE;
    }

    if let Some(ref out) = output {
        if let Err(e) = fs::write(out, &cuni) {
            eprintln!("cuni in: {e}");
            return ExitCode::FAILURE;
        }
        eprintln!("cuni in: wrote {out}");
    }

    let print_cuni = output.is_none() && to.is_none() && !do_check;
    if print_cuni {
        print!("{cuni}");
    }

    if let Some(ref seat) = to {
        let Some(lang) = langs::find(seat) else {
            eprintln!("cuni in: unknown --to `{seat}` (try --list-langs)");
            return ExitCode::from(2);
        };
        let program = match check::load_program(&cuni_path) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("cuni in: {e}");
                return ExitCode::FAILURE;
            }
        };
        match emit::generate_exact(&program, lang) {
            Ok(artifact) => print!("{artifact}"),
            Err(e) => {
                eprintln!("cuni in: emit refused for {seat}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    if do_check {
        let only: Option<Vec<String>> = if all {
            None
        } else {
            Some(
                DEFAULT_CHECK_SEATS
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            )
        };
        let report = check::check_file_only(
            &cuni_path,
            &work,
            Duration::from_secs(60),
            only.as_deref(),
        );
        check::print_report(&report, false);

        let toolchain_miss = !report.toolchain_missing.is_empty();
        let ok = report.passed() && !toolchain_miss;
        let refuse = if ok {
            None
        } else if toolchain_miss {
            Some(format!(
                "toolchain missing: {}",
                report.toolchain_missing.join(", ")
            ))
        } else {
            Some(report.summary.clone())
        };

        if want_receipt {
            let path = match &receipt_path {
                Some(p) => PathBuf::from(p),
                None => default_receipt_path(&input, output.as_deref()),
            };
            let body =
                kingdom_receipt_json(ok, &input, &foreign_hash, &report, refuse.as_deref());
            match write_receipt(&path, &body) {
                Ok(()) => eprintln!("cuni in: wrote receipt {}", path.display()),
                Err(e) => {
                    eprintln!("cuni in: {e}");
                    let _ = fs::remove_dir_all(&work);
                    return ExitCode::FAILURE;
                }
            }
        }

        if toolchain_miss {
            eprintln!(
                "cuni in: toolchain missing: {} — install the seat toolchain or narrow seats",
                report.toolchain_missing.join(", ")
            );
            let _ = fs::remove_dir_all(&work);
            return ExitCode::from(2);
        }
        let code = if report.passed() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
        let _ = fs::remove_dir_all(&work);
        return code;
    }

    let _ = fs::remove_dir_all(&work);
    ExitCode::SUCCESS
}
