# homebrew-cuni

[![audited checks](https://github.com/ceedot-rock/homebrew-cuni/actions/workflows/audited-checks.yml/badge.svg)](https://github.com/ceedot-rock/homebrew-cuni/actions/workflows/audited-checks.yml)

A Homebrew tap for **CuNi** — write once, print many languages.

```sh
brew install ceedot-rock/cuni/cuni
```

The tap currently carries one formula, `Formula/cuni.rb`, which installs the
**prebuilt release tarball** for the host (macOS/Linux × arm/x86_64). It is
**not** a source/`cargo` build — no Rust toolchain is required. Per the
formula's license field, the packaged software is released under
**AGPL-3.0-or-later**. Upstream: <https://github.com/ceedot-rock/cuni>
(canonical product tree also at <https://github.com/Slid-Phi-Labs/CuNIverse>).

Maintainer checklist lives in the formula header: bump `version`, paste
sha256 lines from the release `CHECKSUMS.txt`, then `brew audit` / `brew test`.
