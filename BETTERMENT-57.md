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
| 1 | whole/binary | `033af76` — `/health`+`/api/health`; health `cuni_version`; index/protocol install **v0.10.0**; bank usage exit **2**; `print_usage` newline before emit; SECURITY **0.10.x**; **PERF.md**; GETTING_STARTED money seats + `--all`; doc pins AGENTS/CI/OUTREACH/PORTFOLIO/PRESS/quota; LICENSE-FAQ **$490**; TOP50 header catalog **53**; binstall `{ binary-ext }` |
| 2 | whole | `b7aa283` — repair mojibake/BOM (ABOUT/PERF/SECURITY/TOP50/LICENSE-FAQ/.gitattributes); ABOUT crates **0.10.0** + hosted check **$0.05**; SECURITY `< 0.10.0`; TOP50 archive note (53 not 144) |
| 3 | whole | `2ec3e02` — protocol.json native seats sync (rb/lua/sol) + PROTOCOL.md/html install honesty **v0.10.0**; playground `llms.txt`/`agents.json` **0.10.x**, seven arms, Studio free, meter tokens |
| 4 | whole | `f397450` — STUDIO_COST.md matches fly.toml always-on `min_machines=1`; README money-seat default (not 53 PASS) + Windows install honesty; CHANGELOG compare links for **0.10.0**; Formula/homebrew canonical `brew install ceedot-rock/cuni/cuni` |

## Seal
Pending after 57 concrete fixes. WHOLE/docs/Studio checklist items 1–18 addressed in commits above (no push).
