# CuNi Studio PASS gate — citizen receipt for Agent-Rider

**Date stamp:** 2026-09-24 (America/New_York)  
**Status:** **Live on the hosted Studio** — Studio→Rider citizen-receipt push + Studio `POST /api/pass` (landed [#23](https://github.com/ceedot-rock/cuni/pull/23)).  
**Not live:** Rider's check with Studio before Execute is built but switched off by default (`CUNI_STUDIO_PASS_REQUIRED`). It stays off until it is approved and deployed. Host attestation (returns "not implemented") and sealed-enclave attestation are not live.  
**Locks:** Exactness or refuse (no approximate mode) · Fund = Rider settle / XPay (never PCC) · PCC = compressor-only · Never print `ar_` / JWT keys · Do not soften refuse.

Related: [`E2E_STUDIO_RIDER.md`](./E2E_STUDIO_RIDER.md) · [`RIDER_CUTOVER.md`](./RIDER_CUTOVER.md) · [`STATUS.md`](./STATUS.md)

---

## What this is

CuNi **Translate** (Studio exactness) mints a **citizen receipt**. Rider **Fund** (hop settle via XPay) and **Execute** (contract register / job accept) are designed to be able to refuse when that receipt does not PASS. Honesty: Rider's CuNi contract-register endpoint (`POST /api/v0/contracts`) does refuse a CuNi publish whose `exactness.passed` is not `true`, but riding itself does not need CuNi PASS, and Rider's require-PASS flag (`CUNI_STUDIO_PASS_REQUIRED`) is off today.

PASS fields:

| Field | Rule |
| --- | --- |
| `source_hash` | Non-empty SHA-256 hex of `.cuni` source bytes (`sourceHash` alias OK) |
| `exactness.passed` | Must be `true` |

Studio hosted gate = **py / go / js** (`CUNI_PLAYGROUND_CHECK_ONLY`). Full 53-entry catalog remains CLI/CI.

---

## Surfaces

### 1. Studio → Rider push (cutover — primary)

On **`POST /api/publish`** after exactness PASS:

1. Studio builds publish `meta` + `citizen_receipt`.
2. When `CUNI_RIDER_URL` is set, `playground/rider_client.py` POSTs to Rider:

```http
POST {CUNI_RIDER_URL}/api/v0/contracts
Content-Type: application/json
X-Cuni-Studio: called
```

```json
{
  "meta": { "source": "...", "sourceHash": "<sha256>", "exactness": { "passed": true, "...": "..." }, "...": "..." },
  "citizen_receipt": {
    "source_hash": "<sha256>",
    "exactness": { "passed": true }
  },
  "studio": "called"
}
```

3. Exactness FAIL → **HTTP 400 REFUSE** — **no** remote push.
4. Local stub (`POST /api/rider/register`) still runs as fallback.

Live Studio: https://spl-cuni-studio.fly.dev/ · Rider: https://agentrider.fly.dev/

### 2. Rider-callable verify — `POST /api/pass` (second door)

Machine-facing verify-by-source. Rider Execute may call this **before** a sealed ride.

| | |
| --- | --- |
| Paths | `POST /api/pass` · alias `POST /api/citizen/pass` |
| Body | `{ "source": "<cuni source>" }` required |
| Gate | Same as `/api/check` — `cuni check --only py,go,js` |
| Fund | **None** — verify only |

**PASS (HTTP 200):**

```json
{
  "ok": true,
  "verdict": "PASS",
  "citizen_receipt": {
    "source_hash": "<sha256 hex>",
    "exactness": { "passed": true }
  },
  "gate": ["py", "go", "js"],
  "studio": "called"
}
```

**REFUSE (HTTP 400):**

```json
{
  "ok": false,
  "verdict": "REFUSE",
  "citizen_receipt": null,
  "exactness": { "passed": false },
  "error": "...",
  "diagnostics": "... check_log / refuse reason ...",
  "studio": "called"
}
```

`studio: "called"` means this response came from Studio HTTP. Rider’s **local** shape gate still labels its own refuses `studio: "not_called"` (it did not round-trip Studio).

Optional later: `sourceHash` lookup against registered contracts — **not** in this PR (would be local stub vs remote; document honesty if added).

---

## Honesty (live vs not — 2026-09-24 ET)

| Claim | Truth now |
| --- | --- |
| Studio publish pushes `citizen_receipt` to Rider `/api/v0/contracts` | **LIVE** when `CUNI_RIDER_URL` set and exactness PASS |
| Studio `POST /api/pass` (REFUSE missing/broken; PASS spend-control) | **Live** on the hosted Studio |
| Rider→Studio Execute calls `/api/pass` before sealed ride | **Not switched on for the hosted Rider** — built, off by default, until it is approved and deployed |
| Host attestation (returns "not implemented") and sealed-enclave attestation | **On hold** — not live |
| Studio funds hops / PCC pays | **No** — Fund = Rider settle / XPay; PCC = lossless compressor only |
| Soften refuse / approximate mode | **Forbidden** |
| IR M2 | Stub unfinished; emit does **not** consume IR |
| TNSSRC board | **43.72M** — do not invent other metrics |

---

## Smoke

Shape unit test (no `cuni` binary required):

```bash
python3 -m unittest playground.test_citizen_pass -v
```

Live curl (after deploy), known-good spend-control:

```bash
curl -sS -X POST https://spl-cuni-studio.fly.dev/api/pass \
  -H 'Content-Type: application/json' \
  -d "{\"source\": $(python3 -c 'import json;print(json.dumps(open("examples/laws/spend-control.cuni").read()))')}" \
  | jq '{ok, verdict, citizen_receipt, studio}'
```

Broken snippet must REFUSE:

```bash
curl -sS -X POST https://spl-cuni-studio.fly.dev/api/pass \
  -H 'Content-Type: application/json' \
  -d '{"source":"say(1+"}' | jq '{ok, verdict, studio}'
```

---

## agent^rider wire-up follow-up

- Rider Execute can call Studio `POST /api/pass`, but that check is switched off by default. Do not turn on `CUNI_STUDIO_PASS_REQUIRED` on the hosted Rider until it is approved.
- Until that check is deployed, Rider may still trust pushed publish receipts / local shape gate; do not claim soft “Execute always verifies with Studio.”
- Local Rider gate (`src/lib/cuni-citizen-gate.ts`) remains validate-when-present / optional strict.
- Never print `ar_` / JWT keys into chat or docs.
