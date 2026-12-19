# BETTERMENT-BINARY-33 — CuNi binary contract

One pass on the compiler binary. Not 33 empty commits.

The CLI treated `--help` on `check`, `emit`, `run`, `ingest`, `prove`, `audit`, and `version` as an unknown flag (exit 2), and `cuni help` fell through to the compiler. Missing flag values called `process::exit` or swallowed the next token. `--only` with an empty or unknown seat, `--timeout 0`, and `--all` together with `--only` were accepted.

`tests/cli_x33.rs` locks 44 cases. `cargo test --test cli_x33`: **44 passed**.

No push. No Fly. Tree version stays **0.10.0**. Live hosts that report a version are still **0.10.0**.
