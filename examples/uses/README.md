# CuNi uses — Tier A packs

These programs are **jobs for CuNi**, not new arms. Each Tier A use is a
portable law (integer cents or `dec`) plus driver `say` lines. Exactness
must PASS on money seats (`py` at minimum; CI gate runs py/go/js).

Registry: [`arms.json`](../../arms.json) `uses` array · map: [`docs/USES.md`](../../docs/USES.md).

| Rank | Id | File |
|------|----|------|
| 1 | arn-grant-budget-gates | `01-arn-grant-budget-gates.cuni` |
| 2 | tollkeeper-meter-pack-pricing | `02-tollkeeper-meter-pack-pricing.cuni` |
| 3 | ci-money-seat-gate | `03-ci-money-seat-gate.cuni` + [`.github/actions/cuni-money-seat-gate`](../../.github/actions/cuni-money-seat-gate) |
| 4 | mcp-tool-allowlist-evaluator | `04-mcp-tool-allowlist-evaluator.cuni` |
| 5 | warrant-attenuation-predicates | `05-warrant-attenuation-predicates.cuni` |
| 6 | prove-chatgpt-rewrite-desk | `06-prove-chatgpt-rewrite-desk/` |
| 7 | awlpay-quote-fee-split | `07-awlpay-quote-fee-split.cuni` |
| 8 | multi-agent-settlement-split | `08-multi-agent-settlement-split.cuni` |
| 9 | outcome-bond-usdc-leg-math | `09-outcome-bond-usdc-leg-math.cuni` |
| 10 | fee-schedule-twin | `10-fee-schedule-twin.cuni` |

## Prove locally

```bash
cargo build --release
for f in examples/uses/*.cuni; do
  ./target/release/cuni check "$f" --only py,go,js
done
./target/release/cuni check examples/uses/06-prove-chatgpt-rewrite-desk/law.cuni --only py,go,js
```

Gold stdout (where present) is checked in `.github/workflows/uses.yml`.

## Rule

Identical stdout on the seats that matter, or refuse. No approximate mode.
