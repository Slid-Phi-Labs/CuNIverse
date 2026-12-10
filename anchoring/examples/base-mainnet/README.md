# Base mainnet anchor: status

Same batch as the Sepolia PoC (`../sepolia-poc/`): the 19 ExactOdds
rule-pack exactness receipts.

- **Batch id:** `2026-10-22-exactodds-receipts-poc`
- **Leaves:** 19 · **Merkle root:** `30cd774cb620fbbebfe2f55f22971e7b4a03dfe39997d839b8e6840f49452a70`
  (identical to the Sepolia PoC root).
- **Anchor transaction: ANCHORED 2026-12-10 on Base mainnet (chain 8453).** Tx
  [`0xe62798594ac5a276451cf8bc1163e4f4d488e74e1856dae871342996691b14cd`](https://basescan.org/tx/0xe62798594ac5a276451cf8bc1163e4f4d488e74e1856dae871342996691b14cd),
  block **68757691**, block timestamp **1796941913**
  (2026-12-10 17:31:53 ET). `batch.json` carries the full anchor record.
- **Signer:** `0x1f59fcE8DB2Cb0686691757cb1482053eEad65f7` (dedicated
  mainnet anchoring wallet).
- **Fee (from the transaction receipt):**
  - L2 execution: gas used 23,720 × effective gas price 6,012,222 wei = 142,609,905,840 wei
  - L1 data fee (`l1Fee`): 645,720,153 wei
  - **Total: 143,255,625,993 wei = 0.000000143256 ETH ≈ $0.00021**
    (ETH/USD 1,462.43, Coinbase spot, 2026-12-10 17:32 ET)
- **Verification: 19/19 PASS.** Every receipt was run through
  `cuni-anchor verify` with its proof file in `proofs/` against the live
  Base mainnet anchor transaction (`https://mainnet.base.org`).

The Sepolia anchor of the same root (2026-10-22) remains recorded in
`../sepolia-poc/`.
