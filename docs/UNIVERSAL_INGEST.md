# Universal Ingest — Kingdom forge

## Goal

Widen **code in** until strangers can drop real files and get either:

- proven `.cuni` (+ emit/check), or  
- a **precise refuse** (never silent mistranslation).

## Pipeline

```
foreign file
    → detect seat (extension / --from)
    → subset parse (language-specific)
    → CuNi IR text (.cuni surface today)
    → self_check (front-end)
    → optional emit + check (identical stdout)
```

Today the IR **is** the `.cuni` concrete syntax. Future: explicit `cuni_ir` crate if parsers need a shared AST; until then `.cuni` remains the interchange.

## Refuse taxonomy (stable codes)

Print as `ingest: refuse <CODE> — <detail>` (human line may add context).

| Code | Meaning |
|------|---------|
| `UNKNOWN_SEAT` | Extension / `--from` not in catalog |
| `OUTSIDE_SUBSET` | Construct exists in language but not in CuNi subset |
| `UNINFERABLE` | Types/shapes cannot be inferred safely |
| `SELF_CHECK` | Lowered `.cuni` fails CuNi front-end |
| `IO` | Read/write failure |
| `EMPTY` | No ingestible unit found |

Bank and `cuni in` must surface the same codes.

## Supported ingest seats (tree)

py, go, js/ts, c/cpp, rs, rb, lua, sol, java, awk, pl, sh, sql, plus CuNi-lowering header path for other emit seats.

## Stranger CLI

```
cuni in path/to/file.py                 # stdout .cuni or refuse
cuni in file.go -o out.cuni             # write .cuni
cuni in file.py --check                 # ingest + money-seat check
cuni in file.py --check --receipt       # same + write <stem>.in.receipt.json
cuni in file.py --check --receipt r.json
cuni in file.py --to js -o out.js       # ingest + emit one seat
cuni in file.py --from py --check       # declare seat (no guess theater)
```

### `--receipt` (with `--check`)

Writes a Kingdom ingest receipt on exactness **pass or fail**:

| Field | Meaning |
|-------|---------|
| `ok` | true only when the money-seat (or `--all`) gate passed |
| `cuni_version` | compiler version pinned in the receipt |
| `source_path` | foreign input path |
| `source_hash` | SHA-256 of the **foreign** file bytes |
| `seats` | per-seat `{id, seat, emit, run}` (same shape as `cuni check` receipts) |
| `stdout_hash` | SHA-256 of gold stdout when available, else `""` |
| `summary` | exactness summary line |
| `refuse` | null on pass; otherwise the refusal / fail reason |
| `command` | always `"in"` |

Default path: `<stem>.in.receipt.json` next to `-o` when given, otherwise under the system temp directory. An explicit path after `--receipt` overrides.

## Non-goals (this forge)

- Full language semantics for Python/Java/etc.
- Guessing language from ambiguous content without `--from`/extension
- Approximating floats / undefined behavior as “close enough”

## Milestone proof

- `examples/kingdom/add.py` ingests → checks money seats  
- Outside-subset fixture refuses with `OUTSIDE_SUBSET`  
- `cuni in --help` documents the gate  

Updated: 2026-12-07
