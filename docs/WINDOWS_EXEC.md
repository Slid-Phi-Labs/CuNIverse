# CuNi Windows EXEC runbook (gcc / MinGW / link.exe)

How to run native compile seats (`c`, `cpp`, `asm`, `m-objc`, ...) on Windows.
CuNi's `exec_plan` in `src/emit.rs` **hardcodes `gcc` / `g++`**, not MSVC `cl.exe`.

## Prefer: MinGW or LLVM-MinGW on PATH

Put a Windows GNU toolchain first on `PATH` so `gcc` and `g++` resolve.

Verified on this lab host (2026-12-07):

| Tool | Example |
|------|---------|
| `gcc` / `g++` | LLVM-MinGW UCRT (`winget install MartinStorsjo.LLVM-MinGW.UCRT`) -> `...\llvm-mingw-*-ucrt-x86_64\bin\gcc.exe` |
| Target triple | `x86_64-w64-windows-gnu` (clang-driven gcc driver) |
| `rustc` | `~/.cargo/bin` (for `rs` seat) |

Smoke (matches `emit.rs` for the `c` seat):

```powershell
gcc -x c -O0 -std=gnu11 -o "$env:TEMP\cuni_hello.bin" path\to\hello.c
& "$env:TEMP\cuni_hello.bin"
```

`-o ....bin` produces a runnable PE without forcing `.exe`. Bare `-o name` often yields `name.exe`; Windows still finds it when CuNi runs `name`.

Asm seat smoke (`gcc -x assembler -o <out> <file.s>`):

```powershell
gcc -x assembler -o "$env:TEMP\cuni_tasm" path\to\t.s
```

## MSVC `link.exe` - present, not the CuNi driver

Visual Studio Build Tools may install:

`C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\<ver>\bin\Hostx64\x64\link.exe`

That linker is **not** what `cuni check` invokes for `c`/`cpp`/`asm`. Putting only `link.exe` on `PATH` does **not** satisfy those seats. Options:

1. **Recommended:** install MinGW / LLVM-MinGW and keep `gcc` ahead of any MSVC bins on `PATH`.
2. **Do not** replace `gcc` with a stub that calls `cl`/`link` unless you also change emit plans and re-prove exactness - ABI, CRT, and asm syntax differ (GAS Intel / System V helpers vs MSVC).

`where.exe gcc` should print the MinGW binary, not fail.

## Proof / test hygiene on Windows

- Prefer `HOME` **or** `USERPROFILE` for toolchain path helpers in `proof_*.rs` (do not bake `env!("HOME")` at compile time).
- `chmod` / `PermissionsExt` stays `cfg(unix)` only.
- Use the platform `PATH` separator when prepending rustup/cargo bins.

## Known exactness footgun: CRLF vs LF

On Windows, MinGW-built C binaries often emit **CRLF** (`\r\n`) on stdout; Python typically emits **LF**. `cuni check` compares raw stdout bytes - no CRLF normalize - so `py` vs `c` can **FAIL** with identical-looking text.

Repro shape (lab, 2026-12-07):

```text
cuni check examples/full.cuni --only py,c --verbose
# both print "12.56636" / "found at 3, n is 42" but exactness FAIL
# py stdout: ... 36 0A ...   c stdout: ... 36 0D 0A ...
```

Workarounds until a product fix:

- Gate money seats that stay LF-clean on this host (`--only py,go,js`, etc.).
- Run compile seats under WSL/Linux CI for byte-identical `c`/`cpp`/`asm` proofs.
- Do not "fix" by stripping `\r` in ad-hoc scripts and calling it PASS - that is approximate mode.

## Quick verify matrix

```powershell
cd C:\Users\ptasz\CuNIverse
# or: cargo run -- check ...
cuni check examples\full.cuni --only py --timeout 60
cuni check examples\full.cuni --only py,go,js --timeout 120
# c/cpp need gcc on PATH; expect possible CRLF FAIL on native Windows until normalized
gcc --version
g++ --version
```

## Studio vs local EXEC

Hosted Studio (`https://spl-cuni-studio.fly.dev/health`) runs Linux toolchains. Local Windows EXEC is for developers proving seats on this machine; Studio PASS does not imply Windows PE seats are byte-exact.
