# BETTERMENT-57 — CuNi binary · code · whole

**Branch:** `betterment/x57-cuni-whole`  
**Base:** `origin/master` @ `c9ce14c`  
**Worktree:** `%TEMP%\cuni-x57-wt`  
**Date:** 2026-12-07  
**Ship:** code + journal only (no push / Fly / npm unless operator go)

## Surfaces
1. **Binary** — CLI help/exits, release/binstall/Homebrew, version SoT  
2. **Code** — exactness runners, Windows proof hygiene, catalog honesty, lab-board cuni/cuni-parse, unity-pqc-cuni  
3. **Whole** — Studio/playground discovery, arms, SKUs, site product docs, SECURITY/PERF

## Pass 0 summary
- Tree SoT **0.10.0**; crates.io/site often cite **0.10.2**; Studio UI still **0.1.10** / protocol install **v0.2.0**.  
- Live Studio `/health` + `/api/health` **200**; worktree lacked `/health` alias.  
- Exactness tests **6 fail / 4 pass** — hardcoded missing `CUNI_BIN`.  
- `cargo` build-scripts blocked on this Windows host under Temp (App Control 4551) — Rust edits verified by review; CI must prove.  
- Arms registry **7** honest in-tree; PRODUCT-PLAN “four arms / 144” drift.

## Pass log
(Passes 1–57 filled as commits land.)

| Pass | Surface | Fix |
|------|---------|-----|
| 0 | all | Audit sealed in this file + subagent backlogs |
| 1 | whole/binary | `033af76` — `/health`+`/api/health`; health `cuni_version`; index/protocol install **v0.10.0**; bank usage exit **2**; `print_usage` newline before emit; SECURITY **0.10.x**; **PERF.md**; GETTING_STARTED money seats + `--all`; doc pins; LICENSE-FAQ **$490**; TOP50 catalog **53**; binstall `{ binary-ext }`; `.gitattributes` LF |
| 2 | whole | `b7aa283` — repair mojibake/BOM; ABOUT crates **0.10.0** + hosted check **$0.05**; SECURITY `< 0.10.0`; TOP50 archive note (53 not 144) |
| 3 | whole | `2ec3e02` — protocol.json native seats sync (rb/lua/sol) + PROTOCOL install honesty **v0.10.0**; playground discovery **0.10.x** |
| 4 | whole | `f397450` — STUDIO_COST always-on honesty; README money seats + Windows install; CHANGELOG **0.10.0** compare links |
| 5 | code | exactness `CUNI_BIN`: env → target/{release,debug}/cuni(.exe) → PATH; py runner python3→python→sys.executable |
| 6 | code | `test_exactness.py`: skip e2e when binary missing; synthetic tests still run; TEMP not /tmp |
| 7 | code | `tests/common/mod.rs` `home_dir` (HOME\|USERPROFILE) + `join_path_env`; all HOME-reading `proof_*.rs` switched |
| 8 | code | `proof_mlparity`: runtime home + Windows-safe PATH; `proof_firmware`: `#![cfg(unix)]` for PermissionsExt/chmod/bash |
| 9 | code | Delete dead `check::check_file` wrapper (callers use `check_file_only`) |
| 10 | whole | exactness README honest default seats + discovery/install; ARMS Tap = `brew tap … && brew install cuni` / `cargo install cuni` |
| 11 | code | `c-driver/tests/run_tests.sh` workdir via TMPDIR/TEMP (fallback /tmp) |

**Host notes (this worktree):** `cargo` build-scripts blocked (App Control 4551) — Rust proof edits review-only here. `pytest exactness/test_exactness.py`: **5 passed, 5 skipped** (no `cuni` binary in target/; e2e skipped by design).

## Seal
Pending after 57 concrete fixes. WHOLE/docs/Studio checklist items addressed in commits above (no push).
