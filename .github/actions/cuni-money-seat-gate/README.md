# cuni-money-seat-gate

Tier A use **#3 — CI money-seat gate**. Composite action that builds this
repo's `cuni` binary and runs `cuni check --only py,go,js` on every listed
`.cuni` file (directories expand recursively).

```yaml
- uses: actions/checkout@v4
- uses: dtolnay/rust-toolchain@stable
- uses: ./.github/actions/cuni-money-seat-gate
  with:
    paths: examples/uses
```

Exit 0 only when every program prints identical stdout on the money seats.
