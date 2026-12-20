# Sable Lab vB-0.2 Beta (Rigby) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.2-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.2-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The second beta release of Sable Lab as an independent repository, published in sync
with Sable vB-0.2 Beta (Rigby). The SL-128 v0.2 design, KAT vectors and `sl128` crate
version (0.2.0) are unchanged.

## 1. New: SL-128 block throughput example

- `sl128/examples/throughput.rs`: measures 128-bit block encrypt/decrypt speed.
- Run: from `sl128/`, `cargo run --release --offline --example throughput -- 1000000`.
- The measurement includes key-schedule expansion on every call; it is a relative
  research smoke probe, not a cryptographic security or production performance claim.
- README files were updated with the run command and file list.

## 2. Version and independence

- Visible name: `Sable Lab vB-0.2 Beta (Rigby)`; git tag: `vB-0.2-beta`.
- The nickname is a real/popular Cartoon Network character: **Rigby** (Regular Show);
  fan-chosen, with no affiliation or endorsement by Cartoon Network or Warner Bros.
  Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. The previous `vB-0.1-beta`
  (Mordecai) release is historical.

## 3. Verification status

- `sl128`: 14 tests (7 library + 7 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [sl128/examples/throughput.rs](../sl128/examples/throughput.rs)
- [docs/ANALYSIS_v0.2.en.md](../docs/ANALYSIS_v0.2.en.md) / [docs/ANALYSIS_v0.2.md](../docs/ANALYSIS_v0.2.md)
- [Sable main project vB-0.2 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.2-beta)
