# CuNi uses (not arms)

CuNi stays **one product with seven arms**. The thirty items below are
**use cases** wired to those arms - sales and build targets, not new
arms. Adding a use does not create a second compiler.

Registry: [`arms.json`](../arms.json) `uses` array. Human map of arms:
[`ARMS.md`](../ARMS.md).

Rank = near-term revenue / lab-stack fit first (ArN, Rider, Studio,
meter), then brand demos, then long-shot verticals.

## Tier A - ship / sell next

Packs live under [`examples/uses/`](../examples/uses/). CI: [`.github/workflows/uses.yml`](../.github/workflows/uses.yml). Money-seat gate action: [`.github/actions/cuni-money-seat-gate`](../.github/actions/cuni-money-seat-gate).

| Rank | Use | Primary arms | Pack |
|------|-----|----------------|------|
| 1 | ArN grant budget gates | Exactness, Audit, Studio | [`01-arn-grant-budget-gates.cuni`](../examples/uses/01-arn-grant-budget-gates.cuni) |
| 2 | Tollkeeper / meter pack pricing | Audit, Bank, Studio | [`02-tollkeeper-meter-pack-pricing.cuni`](../examples/uses/02-tollkeeper-meter-pack-pricing.cuni) |
| 3 | CI money-seat gate | Exactness, Tap | [`03-ci-money-seat-gate.cuni`](../examples/uses/03-ci-money-seat-gate.cuni) + action |
| 4 | MCP tool allowlist evaluator | Exactness, Studio | [`04-mcp-tool-allowlist-evaluator.cuni`](../examples/uses/04-mcp-tool-allowlist-evaluator.cuni) |
| 5 | Warrant attenuation predicates | Exactness, Audit | [`05-warrant-attenuation-predicates.cuni`](../examples/uses/05-warrant-attenuation-predicates.cuni) |
| 6 | Prove my ChatGPT rewrite desk | Bank, Studio | [`06-prove-chatgpt-rewrite-desk/`](../examples/uses/06-prove-chatgpt-rewrite-desk/) |
| 7 | AwLPay quote fee split | Onchain, Audit | [`07-awlpay-quote-fee-split.cuni`](../examples/uses/07-awlpay-quote-fee-split.cuni) |
| 8 | Multi-agent settlement split | Onchain, Exactness, Studio | [`08-multi-agent-settlement-split.cuni`](../examples/uses/08-multi-agent-settlement-split.cuni) |
| 9 | Outcome Bond USDC leg math | Onchain, Audit | [`09-outcome-bond-usdc-leg-math.cuni`](../examples/uses/09-outcome-bond-usdc-leg-math.cuni) |
| 10 | Fee schedule twin | Bank, Audit, Onchain | [`10-fee-schedule-twin.cuni`](../examples/uses/10-fee-schedule-twin.cuni) |

## Tier B - strong demos / mid sales

| Rank | Use | Primary arms |
|------|-----|----------------|
| 11 | Refund / chargeback rules | Bank, Audit |
| 12 | Interest accrual law | Bank, Audit |
| 13 | FX round-half-even desk | Audit, Exactness |
| 14 | Loyalty points math | Bank, Exactness |
| 15 | Cap table dilution scenarios | Studio, Audit |
| 16 | Vendor SLA penalty calculator | Audit, Transparency |
| 17 | Royalty / streaming splits | Onchain, Audit |
| 18 | Cross-chain same-law passport | Onchain, Transparency |
| 19 | Regulator replay kit | Transparency, Audit |
| 20 | Disaster recovery parity drill | Exactness, Tap |

## Tier C - brand / long-shot

| Rank | Use | Primary arms |
|------|-----|----------------|
| 21 | Tax bracket oracle | Audit, Exactness |
| 22 | Payroll overtime rules | Bank, Audit |
| 23 | Shipping dimensional weight | Bank, Exactness |
| 24 | Insurance deductible / coinsurance | Audit, Transparency |
| 25 | DNS / billing quota math | Exactness, Audit |
| 26 | Carbon / ESG factor tables | Audit, Transparency |
| 27 | Game economy pack | Studio, Bank |
| 28 | Education grading curves | Bank, Studio |
| 29 | Customs / tariff line calc | Audit, Exactness |
| 30 | Medical dosing calculator | Audit, Transparency, Exactness |

## Rule

Every use still runs the same gate: **identical stdout on the seats
that matter, or refuse.** Approximate mode is never an arm and never a
use.
