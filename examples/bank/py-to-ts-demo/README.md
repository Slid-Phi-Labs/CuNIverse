# Cross-lang exactness demo: Python -> TypeScript

**SOLIDIFY S022.** Paste Python N, get TypeScript X, prove identical stdout - or refuse.

## Fixture

`add.py` (Bank v1 Python subset):

```python
def add(a, b):
    return a + b

print(add(2, 3))
```

## Commands

```console
# Paste N -> emit TS + prove against CuNi gold
cuni bank paste add.py --from py --to ts -o add.ts

# Or: ingest -> check py+ts seats
cuni ingest add.py -o add.cuni
cuni check add.cuni --only py,ts --json
```

## Result (this tree, cuni 0.10.0)

```text
bank: PASS - from=py to=ts out=add.ts source_hash=5c56fb7f27053ff6
```

`cuni check --only py,ts --json` -> `result.json`:

| Field | Value |
|-------|-------|
| exact | `true` |
| summary | `exactness: PASS (2 native seats)` |
| seats_ran | `py`, `ts` |
| stdout (both) | `5` |
| stdout_hash | `f0b5c2c2211c8d67ed15e75e656c7862d086e9245420892a7de62cd9ec582a06` |

Ingested `.cuni` (portable core):

```cuni
def add(a: int, b: int) -> int do
    ret (a + b)
end
say(add(2, 3))
```

Emitted TS payload (runtime helpers omitted; see `add.ts`):

```ts
function add(a, b) {
    return (a + b);
}

function main() {
    say(add(2, 3));
}

main();
```

## Teaching point

Bank is ingest -> emit -> prove. TypeScript is a first-class catalog seat (`ts`, JS family). Python deposit and TS withdraw print the same bytes, or the paste refuses.
