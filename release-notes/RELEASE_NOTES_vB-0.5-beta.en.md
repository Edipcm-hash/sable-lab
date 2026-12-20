# Sable Lab vB-0.5 Beta (Courage) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.5-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.5-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The fifth independent beta release of Sable Lab, published in sync with Sable vB-0.5
Beta (Courage). The SL-128 v0.2 design and KAT vectors are unchanged; the `sl128`
crate version becomes **0.2.2** (a compatible API addition).

## 1. New analysis API: scheduled decryption for reduced rounds

- Added `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)`.
- `decrypt_block_reduced` now calls this function; one-shot behavior and the
  `rounds <= ROUNDS` check are preserved.
- Decrypting multiple reduced-round blocks under one key can reuse the `expand_key`
  result and avoid repeating key-schedule expansion; useful for integral/differential
  analysis tooling.
- `sl128/tests/sl128.rs`: added `reduced_decrypt_with_schedule_matches_one_shot`.
  Across 64 random blocks and rounds 0,1,2,3,4,7,8,16,31,32 it compares scheduled and
  one-shot reduced decryption with the original plaintext.

## 2. Verification status

- `sl128`: **16 tests** (7 library + 9 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 3. Version and independence

- Visible name: `Sable Lab vB-0.5 Beta (Courage)`; git tag: `vB-0.5-beta`.
- **Courage** (Courage the Cowardly Dog) is a real/popular Cartoon Network character;
  the nickname is fan-chosen, with no affiliation or endorsement by Cartoon Network or
  Warner Bros. Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  (Mordecai, Rigby, Darwin Watterson, Benson) are historical.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable main project vB-0.5 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.5-beta)
