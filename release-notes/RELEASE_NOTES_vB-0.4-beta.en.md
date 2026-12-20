# Sable Lab vB-0.4 Beta (Benson) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.4-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.4-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The fourth independent beta release of Sable Lab, published in sync with Sable vB-0.4
Beta (Benson). The SL-128 v0.2 design, KAT vectors and `sl128` crate version (0.2.1)
are unchanged.

## 1. Release notes in one folder

- All Lab release notes now live in [`release-notes/`](README.md).
- The repository root is cleaner; README and release-note links were updated to the new
  layout.

## 2. Scheduled-decrypt regression test

- `sl128/tests/sl128.rs`: added `scheduled_api_matches_one_shot_across_random_blocks`.
- With a deterministic SplitMix64 stream, across 256 random blocks it checks that:

  - `encrypt_block_with_schedule` produces the same ciphertext as `encrypt_block`,
  - `decrypt_block_with_schedule` returns the same plaintext and original block as
    `decrypt_block`.

- Test count is **15** (7 library + 8 integration); 9/9 KAT vectors and 9/9 Python
  reference remain unchanged.
- The new API `decrypt_block_with_schedule` was added in vB-0.3; this release locks its
  behavior under regression tests with random blocks.

## 3. Version and independence

- Visible name: `Sable Lab vB-0.4 Beta (Benson)`; git tag: `vB-0.4-beta`.
- **Benson** (Regular Show) is a real/popular Cartoon Network character; the nickname is
  fan-chosen, with no affiliation or endorsement by Cartoon Network or Warner Bros.
  Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Earlier releases
  `vB-0.1-beta` (Mordecai), `vB-0.2-beta` (Rigby) and `vB-0.3-beta` (Darwin Watterson)
  are historical.

## 4. Verification status

- `sl128`: 15 tests (7 library + 8 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 5. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [sl128/examples/throughput.rs](../sl128/examples/throughput.rs)
- [Sable main project vB-0.4 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.4-beta)
