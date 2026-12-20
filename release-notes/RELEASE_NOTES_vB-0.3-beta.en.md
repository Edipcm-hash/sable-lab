# Sable Lab vB-0.3 Beta (Darwin Watterson) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.3-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.3-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The third independent beta release of Sable Lab, published in sync with Sable vB-0.3
Beta. The SL-128 v0.2 design and KAT vectors are unchanged; the `sl128` crate version
becomes **0.2.1** (a compatible API addition).

## 1. New API: decryption with a precomputed key schedule

- Added `decrypt_block_with_schedule(cipher, &schedule)`.
- `decrypt_block` now calls this function; one-shot API behavior is unchanged.
- Reusing the `expand_key` result across blocks avoids redoing key-schedule expansion
  for every block.
- The existing 9 KAT vectors are verified through both one-shot and scheduled
  decryption; the test count remains 14.

## 2. Throughput example updated

- `sl128/examples/throughput.rs` now reports two measurements together:
  - one-shot (`encrypt_block`/`decrypt_block`, expands the key schedule on every call),
  - precomputed key schedule (`*_with_schedule`).
- Run: from `sl128/`, `cargo run --release --offline --example throughput -- 1000000`.
- It is a relative research smoke probe; not a security or production performance claim.

## 3. Version and independence

- Visible name: `Sable Lab vB-0.3 Beta (Darwin Watterson)`; git tag: `vB-0.3-beta`.
- The nickname is a real/popular Cartoon Network character: **Darwin Watterson**
  (The Amazing World of Gumball); fan-chosen, with no affiliation or endorsement by
  Cartoon Network or Warner Bros. Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  `vB-0.1-beta` (Mordecai) and `vB-0.2-beta` (Rigby) are historical.

## 4. Verification status

- `sl128`: 14 tests (7 library + 7 integration); Cargo version 0.2.1.
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 5. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [sl128/examples/throughput.rs](../sl128/examples/throughput.rs)
- [docs/ANALYSIS_v0.2.en.md](../docs/ANALYSIS_v0.2.en.md) / [docs/ANALYSIS_v0.2.md](../docs/ANALYSIS_v0.2.md)
- [Sable main project vB-0.3 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.3-beta)
