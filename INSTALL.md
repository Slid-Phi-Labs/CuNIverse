# Install CuNi

Tree SoT: **0.10.0**. crates.io may publish ahead (e.g. **0.10.2**) â€” pin
explicitly. Full host table: [`BINARY_SOT.md`](BINARY_SOT.md).

## crates.io (recommended with Rust)

```bash
cargo install cuni --version 0.10.0
```

To follow the newest crates release deliberately:

```bash
cargo install cuni --version 0.10.2
```

## From git (source tag)

```bash
cargo install --git https://github.com/Slid-Phi-Labs/CuNIverse --tag v0.10.0
```

## cargo-binstall (prebuilt; no rustc needed)

`[package.metadata.binstall]` points at the **asset** host
(`Slid-Phi-Labs/cuni`), not CuNIverse:

```bash
cargo binstall cuni --version 0.10.0
```

Linux/macOS Ã— x86_64/aarch64 tarballs ship for v0.10.0. Windows MSVC asset:
see below.

## Homebrew

```bash
brew install ceedot-rock/cuni/cuni
```

Tap: [`ceedot-rock/homebrew-cuni`](https://github.com/ceedot-rock/homebrew-cuni).
In-tree formula SoT: [`homebrew/Formula/cuni.rb`](homebrew/Formula/cuni.rb).

## Windows

Through **v0.10.2** inclusive there is **no** official
`x86_64-pc-windows-msvc` GitHub Release asset (workflow builds it; attach is
TODO until a tag ships it).

Until then:

```bash
# MSVC or GNU Rust toolchain
cargo install cuni --version 0.10.0
# or
cargo install --git https://github.com/Slid-Phi-Labs/CuNIverse --tag v0.10.0
```

Or use **WSL** with the Linux tarball / Homebrew-on-Linux path.

## Scoop / winget

**Not offered.** No Scoop bucket (`scoop install cuni`) and no winget
manifest (`winget install â€¦cuni`) ship with this tree or as an official
package. Do not expect community manifests to match tree SoT. Use cargo,
binstall (Linux/macOS), Homebrew, or WSL as above.

## Verify

```bash
cuni version    # â†’ cuni 0.10.0 (when pinned to tree)
cuni --help
```

## Kingdom gate

Stranger path after install:

```r
cuni in path/to/file.py -o out.cuni
cuni in path/to/file.py --check
cuni in path/to/file.py --to js
```r

See docs/KINGDOM.md. Exact or refuse.
