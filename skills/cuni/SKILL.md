---
name: cuni
description: Write a contract once; it compiles to identical behavior on every runtime or refuses to run. Use when exact, reproducible computation matters across languages or chains.
version: 1.0.0
metadata:
  author: Slid Phi Labs
  repo: https://github.com/ceedot-rock/cuni
---

# CuNi

A contract language with one rule: the code must behave exactly the same on
every machine it runs on, or it does not run at all. No silent differences
between runtimes, no surprises.

53 catalog seats: 45 native plus 8 lowerings (5 Python: swift, m, vb, st, hack;
3 onchain: vy, move, cairo). Agent Rider uses CuNi `link` contracts as its
standard interop mechanism. You do not need CuNi to ride: CuNi exactness is optional
protection, and Rider's require-PASS flag (`CUNI_STUDIO_PASS_REQUIRED`) is off today.

## Install

```bash
cargo install cuni    # 0.10.0 on crates.io
# or: cargo install --git https://github.com/Slid-Phi-Labs/CuNIverse --tag v0.10.0
```

## Check exactness

```bash
cuni check path/to/contract.cuni
```

Default `cuni check` runs the **money seats** (py, rs, go, java, sql, js) —
seats a normal install can actually run. Use `--all` for the full 53-entry
catalog, or `--only id,id` to override. PASS means identical stdout on every
**native** seat that ran; lowering seats are informational and never flip the
verdict. Any divergence is a refusal, not a warning.

Optional: the exactness Python skill (`exactness/cuni_exactness`) defaults to
toolchain-filtered seats (`DEFAULT_SEATS`); money-seat CI uses the CLI gate
above, not that skill list.

## Minimal example

```cuni
// dice.cuni — deterministic roll, same result on all 53 seats
fn roll(seed: u64) -> u64 {
    let state = (seed * 1103515245 + 12345) % 2147483648;
    (state % 6) + 1
}
```

```bash
cuni check dice.cuni
# PASS on all runnable seats — or it refuses
```

## Links

- Repo: https://github.com/ceedot-rock/cuni
- Crate: https://crates.io/crates/cuni
