# Kingdom demos

Run from a built `cuni` (tree SoT **0.10.0**):

```bash
cargo build --release
# or: cargo install cuni --version 0.10.0
```

## Demo 1 — Happy path (Python → .cuni)

```bash
cuni in examples/kingdom/add.py -o /tmp/add.cuni
cuni check /tmp/add.cuni --only py,js
cuni in examples/kingdom/add.py --to py
```

## Demo 2 — Honest refuse

```bash
cuni in examples/kingdom/refuse_import.py
# expect: ingest: refuse OUTSIDE_SUBSET — …
```

## Demo 3 — Ingest + check + receipt

```bash
cuni in examples/kingdom/add.py --check --receipt /tmp/add.in.receipt.json
cat /tmp/add.in.receipt.json
```

## Demo 4 — Widen fixtures (after widen forge)

```bash
cuni in examples/kingdom/widen/py_if.py -o /tmp/py_if.cuni
cuni in examples/kingdom/widen/go_if.go --from go -o /tmp/go_if.cuni
cuni in examples/kingdom/widen/js_if.js --from js -o /tmp/js_if.cuni
```

## Demo 5 — Bank paste (aligned --from)

```bash
cuni bank paste examples/kingdom/add.py --from py --to js
```

## Demo 6 — Studio

Open https://spl-cuni-studio.fly.dev/ → **Kingdom / In** (after deploy)  
or locally: `python playground/server.py` then use Ingest / Ingest+Check.

## Script

`examples/kingdom/run_demos.sh` (Unix) and `run_demos.ps1` (Windows) automate demos 1–3.
