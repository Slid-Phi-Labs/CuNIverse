# Lab laws (CuNi)

These programs are the meaning of prices and gates users hit. Exactness must PASS on native seats (`py,go,js,c,cpp,rs`).

| File | Protects | Gold stdout |
|------|----------|-------------|
| `suite-meter.cuni` | PCC/suite hosted meter: 1 GiB free once per address (lifetime), then 5¢/GiB (bulk 4¢/GiB after 100 paid GiB), $0.05 min | `0 0 5 95 95 95` |
| `catalog-plans.cuni` | Current live-catalog plan prices in cents (suite/PCC Pro, Chamber, Rider tiers, CuNi) | `0 2500 25000 2000 20000 1200 12000 4900 49000 19900 199000 0 49000` |
| `rider-fee.cuni` | Agent-Rider 5% task fee | `0 4 5 50` |
| `spend-control.cuni` | Agent spend cap (1 = allow) | `1 0 1` |

Prove a foreign implementation:

```bash
cuni prove examples/laws/suite-meter.cuni --against path/to/printer.py
```
