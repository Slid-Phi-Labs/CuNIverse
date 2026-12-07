# PERF — CuNi

Measured on this tree only when a local binary exists. Studio facts below are config SoT (fly.toml / playground), not a load test.

## Studio (spl-cuni-studio)
- Timeout: 45s (CUNI_PLAYGROUND_TIMEOUT)
- Max concurrent: 2
- Always-on: min_machines_running = 1, auto_stop_machines = off (iad)
- Catalog: 53 entries; default money-seat check is six seats (py, rs, go, java, sql, js)

## CLI
- Unmeasured on this Windows App Control host (cargo build-scripts blocked under Temp).
- **Notice — App Control 4551:** on this worktree host, Windows App Control can block
  `cargo` build-scripts under `%TEMP%`, so Rust edits here are review-only; CI must prove.
- Target: cuni check --only py on a small fixture should stay interactive (<2s wall) on a normal laptop when toolchains are warm.

Updated: 2026-12-07 (betterment ×57)
