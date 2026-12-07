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
- Arms registry **7** honest in-tree; PRODUCT-PLAN "four arms / 144" drift.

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
| 12 | binary | Unify `Formula/cuni.rb` = `homebrew/Formula/cuni.rb` = `packaging/homebrew/cuni.rb` (SoT = homebrew/) |
| 13 | binary | `homebrew/README.md` prebuilt tarball honesty (not source/`cargo` build) |
| 14 | binary | README brew/binstall/clone prefer **Slid-Phi-Labs/CuNIverse**; Windows workflow-vs-shipped asset honesty |
| 15 | binary | CHANGELOG Unreleased: Windows release matrix honesty (workflow five targets vs v0.10.0 shipped four) |
| 16 | binary | `docs/PACKAGING.md`: dedupe aarch64-apple-darwin; Windows row; Homebrew SoT path |
| 17 | binary | `packaging/scripts/build-release-assets.sh`: host-only helper; GHA release.yml is matrix SoT |
| 18 | binary | `.github/workflows/publish-crates.yml`: gate on Slid-Phi-Labs/CuNIverse **or** ceedot-rock/cuni |
| 19 | binary | `src/main.rs`: emit write I/O failures → exit **1** (not usage 2) |
| 20 | binary | Route `cuni bank --help` (and sibling subcommands) after dispatch; bank help exit **2** |
| 21 | whole | FINANCIAL + README hosted check **$0.05** (Studio/site SoT; Lab dual-door note) |
| 22 | whole | `playground/Dockerfile` `ARG CUNI_PUBLIC_TAG=0.10.0` injected into env |
| 23 | whole | Root `llms.txt`: Transparency → in-tree arm; ARMS/docs → CuNIverse |
| 24 | whole | `HANDOFF.md`: bank wired; 0.10.0 / CuNIverse pins |
| 25 | whole | `CONTRIBUTING.md`: clone CuNIverse + v0.10.0 pin |
| 26 | whole | `skills/cuni/SKILL.md`: install **0.10.0** + money-seat note |
| 27 | code | `src/check.rs`: lowering vs onchain honesty comment |
| 28 | code | `playground/agent_lib.py`: python3→python→sys.executable fallback |
| 29 | whole | `COMMERCIAL.md` SKU **$490** sync with LICENSE-FAQ |
| 30 | whole | `docs/BANK.md` + `docs/FINANCIAL.md` install tag pins **v0.10.0** |
| 31 | whole | `docs/ONCHAIN.md` install tag pin **v0.10.0** |
| 32 | whole | `AGENTS.md` UTF-8 repair + CuNIverse product facts |
| 33 | whole | M1 milestone archive note (live **53**, not 144) |
| 34 | whole | M2 milestone archive note (live **53**, not 144) |
| 35 | whole | `REMOVED_FAT.md` archive banner (live catalog 53) |
| 36 | whole | `playground/llms.txt` CuNIverse + install tag |
| 37 | whole | `playground/agents.txt` PassDocs CuNIverse + tag/catalog |
| 38 | whole | `package.json` repository CuNIverse (version/license already 0.10.0 AGPL) |
| 39 | whole | `examples/agent/README.md` 0.10.0 + Windows python note |
| 40 | whole | `PERF.md` App Control **4551** notice |
| 41 | whole | `Cargo.toml` repository/documentation CuNIverse |
| 42 | whole | `CITATION.cff` repository CuNIverse (version stays 0.10.0) |
| 43 | whole | `examples/onchain/README.md` pin **0.10.0** (was 0.8.0) |
| 44 | code | `exactness/.../skill.py` money-seat vs `DEFAULT_SEATS` note |
| 45 | whole | `playground/robots.txt` CuNIverse + v0.10.0/catalog |
| 46 | whole | `playground/agents.json` github CuNIverse |
| 47 | whole | `ARMS.md` Tap prebuilt + CuNIverse pin |
| 48 | whole | `PROTOCOL.md` source/GitHub CuNIverse |
| 49 | whole | `protocol.json` GitHub links CuNIverse |
| 50 | whole | playground `PROTOCOL.md` + remaining `llms.txt` CuNIverse links |
| 51 | whole | `homebrew/CONTRIBUTING.md` tag example **v0.10.0** |
| 52 | whole | `homebrew/SECURITY.md` upstream CuNIverse |
| 53 | whole | `transparency/README.md` in-tree arm + CuNIverse |
| 54 | whole | `anchoring/README.md` v0.10.0 / transparency companion |
| 55 | binary | CHANGELOG **0.10.0** release matrix five-target honesty |
| 56 | whole | `docs/GETTING_STARTED.md` clone CuNIverse |
| 57 | whole | `UNIVERSE.md` Tap prebuilt honesty |

**Host notes (this worktree):** `cargo` build-scripts blocked (App Control 4551) — Rust proof edits review-only here. `pytest exactness/test_exactness.py`: **5 passed, 5 skipped** (no `cuni` binary in target/; e2e skipped by design).

## Seal
- **Pass count:** 57 numbered fixes after Pass 0 audit (table rows 1–57).  
- **Ahead of `origin/master`:** **56** commits (`git log --oneline origin/master..HEAD`).  
- **No push / no Fly / no npm** on this betterment run.  
- **`cargo` unproven on this host** (App Control 4551 under Temp).  
- **Exactness pytest (re-run):** **5 passed, 5 skipped** in 2.19s.
