# Lab laws (CuNi)

These programs are the meaning of prices and gates users hit. Exactness must PASS on native seats (`py,go,js,c,cpp,rs`).

| File | Protects | Gold stdout |
|------|----------|-------------|
| `suite-meter.cuni` | Suite meter: 1 GiB free lifetime, then 25¢/GiB, min 25¢ (matches pricing.json / pps) | `0 0 25 475 475 475` |
| `catalog-plans.cuni` | SKU list prices in cents (suite/pcc/chamber/rider/cuni) | `0 2500 25000 2000 20000 1200 12000 4900 49000 19900 199000 0 49000` |
| `rider-fee.cuni` | Agent-Rider 5% task fee | `0 4 5 50` |
| `spend-control.cuni` | Agent spend cap (1 = allow) | `1 0 1` |

Prove a foreign implementation:

```bash
cuni prove examples/laws/suite-meter.cuni --against path/to/printer.py
```
