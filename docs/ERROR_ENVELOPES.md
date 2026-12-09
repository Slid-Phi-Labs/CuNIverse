# CuNi error envelopes - fail-closed examples

**SOLIDIFY S025.** Errors are explicit channels, not silent defaults. Fallible work either succeeds with a value or fails loudly on every seat - never "best effort."

Related: SPEC.md §12 (`?` / `??` / `fail`), `docs/EXACTNESS_REFUSAL_EXAMPLES.md`, `docs/DECIMAL.md` (overflow envelope).

## Law

| Rule | Behavior |
|------|----------|
| Fallible return | Mark `-> T ?`. Body ends with `ret v` or `fail e`. |
| Caller | Must unwrap with `??`. Calling without `??` is a type error (refuse). |
| No exceptions keyword | Go has none; CuNi maps `fail` per seat. |
| No approximate catch | Missing handler / wrong seat mapping -> refuse at compile or loud runtime error. |

Per-seat failure channel (the **error envelope**):

| Seat | Envelope on `fail` |
|------|--------------------|
| Python | raises `CuNiError` (or seat exception) |
| Go | returns `(T, error)` |
| JS / TS | throws `CuNiError` |
| SQL | loud refusal / abort path |

## Example 1 - fallible parse (happy + fail)

```cuni
def parse(s: str) -> int ? do
    if s == "" do
        fail "empty input"
    end
    ret 42
end

let n = parse("") ?? do
    say("parse failed as expected")
    ret 0
end
say(n)
```

- Empty input -> `fail` -> handler runs -> prints `parse failed as expected` then `0`.
- Without the `??` block, `cuni` refuses at typeck: fallible call not unwrapped.

Live fixture: `examples/enums.cuni` (also covers enum).

## Example 2 - spend cap (agent mind)

```cuni
def can_spend(amount: int, cap: int) -> bool ? do
    if amount < 0 do
        fail "negative amount"
    end
    if amount > cap do
        fail "over budget"
    end
    ret true
end

let ok = can_spend(9, 5) ?? do
    say("REFUSED")
    ret false
end
say(ok)
```

Fail-closed: over-budget does not return a soft `false` from the success path - it takes the failure channel. Callers that ignore `??` never compile.

## Example 3 - `fail` inside `??` handler (propagate)

When the enclosing function is itself fallible, `fail` inside a handler re-enters that function's failure channel (SPEC §12). Regression: `tests/fail_in_unwrap_handler.rs`.

```cuni
def outer(s: str) -> int ? do
    let n = parse(s) ?? do
        fail "upstream empty"
    end
    ret n
end
```

Top-level or non-fallible `fail` -> type error (refuse).

## Example 4 - link / wire error envelope

`link` handlers encode failure as JSON `{"error": ...}` on every seat. Network stubs are always effectively fallible (even if the local law is not): Python raises, Go `(T, error)`, JS throws - same envelope family as `fail`.

## Example 5 - numeric overflow envelope (dec / time)

Narrow seats (`go`, `lua`, `sql`) share one int64 envelope. Overflow and div-by-zero **refuse loudly** - they do not wrap. See `docs/DECIMAL.md` and `docs/TIME.md`.

```text
cuni: dec division by zero
cuni: dec ... overflowed the ... int64 envelope; refusing
```

## Example 6 - Studio / exactness fail-closed

Exactness divergence is not soft-fail:

```text
exactness: FAIL - stdout diverged vs py for: go, js
fix-it: remove `ext` host differences, avoid non-portable float printing...
exit 1
```

Missing toolchain -> exit **2** (usage), never conflated with divergence exit **1**.

## Checklist for authors

1. Mark fallible returns with `?`.
2. Signal with `fail`, never a magic sentinel on the success path.
3. Every call site uses `??` (or the program refuses).
4. Prefer integer/`dec`/`time` portable paths; floats and host `ext` divergence fail exactness.
5. Treat wire/`link` errors as the same fail-closed family - no silent empty success.
