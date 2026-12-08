# NEXT GROK START HERE

Bank is wired in `src/main.rs` (`mod bank` + `cuni bank` dispatch). SoT tree:
https://github.com/Slid-Phi-Labs/CuNIverse (historical: ceedot-rock/cuni).

## Current product pins
- Version: **0.10.0** (`Cargo.toml` / `package.json` / `CITATION.cff`)
- Install: `cargo install cuni` or `cargo install --git https://github.com/Slid-Phi-Labs/CuNIverse --tag v0.10.0`
- Arms: seven — see `ARMS.md` / `arms.json`
- Catalog: **53** entries (not historical 144)

## Still useful checks
```bash
./examples/bank/run10.sh
cuni bank --help   # exit 2; bank-owned usage
cuni check examples/full.cuni
```

Details: `docs/RELEASE_BANK.md` · betterment journal: `BETTERMENT-57.md`
