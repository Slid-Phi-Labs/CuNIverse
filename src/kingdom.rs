//! Kingdom stranger gate: `cuni in` — ingest → optional check / emit, or refuse.

use crate::check;
use crate::emit;
use crate::ingest;
use crate::langs;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

/// Default money seats — same set as top-level `cuni check`.
const DEFAULT_CHECK_SEATS: &[&str] = &["py", "rs", "go", "java", "sql", "js"];

fn usage() {
    eprintln!(
        "\
cuni in <file> [-o out.cuni] [--from seat] [--check] [--all] [--to seat]
cuni in --help

Kingdom front gate: foreign code → .cuni (or refuse). See docs/KINGDOM.md,
docs/UNIVERSAL_INGEST.md.

  -o PATH       write ingested .cuni to PATH
  --from seat   declare ingest seat (py, go, js, ts, c, cpp, rs, …, cuni);
                otherwise seat is taken from the file extension
  --check       after ingest, run the money-seat exactness gate (exit 0/1)
  --all         with --check, run the full catalog instead of money seats
  --to seat     emit one catalog seat to stdout (after ingest)

Without -o / --check / --to, prints .cuni on stdout.
Refuse taxonomy codes: UNKNOWN_SEAT, OUTSIDE_SUBSET, UNINFERABLE, SELF_CHECK, IO, EMPTY.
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

    if let Some(ref seat) = from {
        if !ingest::is_ingest_seat(seat) {
            eprintln!("cuni in: ingest: refuse UNKNOWN_SEAT — `{seat}` is not a catalog language");
            return ExitCode::FAILURE;
        }
    }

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
        if !report.toolchain_missing.is_empty() {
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
