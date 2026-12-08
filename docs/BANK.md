# CuNi Bank

Arm of CuNi. Paste N, get X. Exactness or refuse.

**Install pin:** tag **v0.10.0** — `cargo install cuni` or `cargo install --git https://github.com/Slid-Phi-Labs/CuNIverse --tag v0.10.0`.

**53 catalog entries is `cuni check` / `--emit-all` on the ingested `.cuni`. It is not 53 ingest parsers.** Bank `--from` accepts any ingest seat (same catalog as `cuni in` / `cuni ingest`) plus `cuni`.

Bank is not a second compiler. It is ingest → emit → prove.

## Law

- N is declared (`--from`). Detect-and-guess is not v1.
- X is a catalog id (`--to`).
- Ingest must produce `.cuni` in the Bank subset, or refuse with the line.
- Emit X from that `.cuni` only.
- Prove: X’s stdout must match CuNi gold. Else refuse.
- Receipt names the deposit by `source_hash` of N, not by path.

## `--from` seats

Any ingest seat id, matching `cuni in --from` / universal ingest:

- Native subset parsers: `py`, `go`, `js`, `ts`, `c`, `cpp`, `rs`, `rb`, `lua`, `sol`, `java`, `awk`, `pl`, `sh`, `sql` (plus `mjs`/`cjs` → js)
- Other catalog seats: CuNi-lowering header path only
- `cuni`: passthrough (already `.cuni`)

Refuse codes align with `docs/UNIVERSAL_INGEST.md` (`UNKNOWN_SEAT`, `OUTSIDE_SUBSET`, …).

## Subset for N (Python example)

Same as `cuni ingest` / `cuni in`:

- `def name(args):` with a `return` expr
- top-level `print(...)` / `say(...)`
- ints, strings, `+ - *`, simple calls
- CuNi prelude imports only; stranger imports (e.g. `import os`) refuse `OUTSIDE_SUBSET`

Anything else: refuse.

## CLI

```
cuni bank paste IN --from py --to c [-o OUT]
cuni bank paste IN --from go --to js [-o OUT]
cuni bank paste law.cuni --from cuni --to py [-o OUT]
```

Stranger front gate (ingest only / check / emit): `cuni in` — see `docs/KINGDOM.md`.

## Fixtures

`examples/bank/` · Kingdom gate fixtures: `examples/kingdom/`
