# CuNi packaging (v0.10.0)

**Goal**: installable `cuni` binary without cloning the full repo.  
**Status**: **v0.10.0**. Preferred path: `cargo install cuni`. Git tag and GitHub Release assets match for all four target triples.

## One-command install

```bash
cargo install cuni
# or from git:
cargo install --git https://github.com/ceedot-rock/cuni --tag v0.10.0
```

Requires a Rust toolchain. After install, `cuni --help` and `cuni check examples/full.cuni` work if the examples are present (or clone just for the suite).

## Prebuilt binaries (v0.10.0)

GitHub Release [v0.10.0](https://github.com/ceedot-rock/cuni/releases/tag/v0.10.0) **ships** four tarballs (Linux/macOS). The release *workflow* also builds `x86_64-pc-windows-msvc`; that artifact is expected on the next tagged release.

| Asset | Notes |
|-------|-------|
| `cuni-0.10.0-x86_64-unknown-linux-gnu.tar.gz` | single `cuni` binary at tarball root |
| `cuni-0.10.0-aarch64-unknown-linux-gnu.tar.gz` | single `cuni` binary at tarball root |
| `cuni-0.10.0-x86_64-apple-darwin.tar.gz` | single `cuni` binary at tarball root |
| `cuni-0.10.0-aarch64-apple-darwin.tar.gz` | single `cuni` binary at tarball root |
| `cuni-*-x86_64-pc-windows-msvc.tar.gz` | workflow matrix row; not attached to v0.10.0 |
| `CHECKSUMS.txt` | SHA-256 checksums for the shipped tarballs |

```bash
curl -sL https://github.com/ceedot-rock/cuni/releases/download/v0.10.0/cuni-0.10.0-x86_64-unknown-linux-gnu.tar.gz \
  | tar -xz && ./cuni --help
```

## Local release binary

```bash
git clone https://github.com/ceedot-rock/cuni.git && cd cuni
cargo build --release
# → target/release/cuni
```

Helper: [`packaging/scripts/build-release-assets.sh`](../packaging/scripts/build-release-assets.sh) `0.10.0`

## cargo-binstall

`Cargo.toml` includes `[package.metadata.binstall]` aimed at:

```text
{repo}/releases/download/v{version}/cuni-{version}-{target}.tar.gz
```

```bash
cargo binstall cuni
```

All four target triples are uploaded for v0.10.0 (see the asset table above).

### Release asset naming

| Target triple | Asset name | v0.10.0 shipped? |
|---------------|------------|------------------|
| `x86_64-unknown-linux-gnu` | `cuni-0.10.0-x86_64-unknown-linux-gnu.tar.gz` | yes |
| `aarch64-unknown-linux-gnu` | `cuni-0.10.0-aarch64-unknown-linux-gnu.tar.gz` | yes |
| `x86_64-apple-darwin` | `cuni-0.10.0-x86_64-apple-darwin.tar.gz` | yes |
| `aarch64-apple-darwin` | `cuni-0.10.0-aarch64-apple-darwin.tar.gz` | yes |
| `x86_64-pc-windows-msvc` | `cuni-0.10.0-x86_64-pc-windows-msvc.tar.gz` | workflow only |

Each tarball contains a single `cuni` binary (`.exe` on Windows) at the root.

## Homebrew

SoT formula: [`homebrew/Formula/cuni.rb`](../homebrew/Formula/cuni.rb) (mirrored at [`Formula/cuni.rb`](../Formula/cuni.rb) and [`packaging/homebrew/cuni.rb`](../packaging/homebrew/cuni.rb)) — installs the **prebuilt** **v0.10.0** release tarball (not a source build), with SHA-256 values from the release `CHECKSUMS.txt`.

```bash
brew install --formula ./homebrew/Formula/cuni.rb
```
