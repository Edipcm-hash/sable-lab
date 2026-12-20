# Sable Lab vB-0.6 Beta (Bloo) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.6-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.6-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The sixth independent beta release of Sable Lab, published in sync with Sable vB-0.6
Beta (Bloo). The SL-128 v0.2 design, KAT vectors and `sl128` crate version (0.2.2) are
unchanged.

## 1. Analysis API limit regression

- `sl128/tests/sl128.rs`: added the `reduced_decrypt_rejects_more_than_rounds` test.
- A `decrypt_block_reduced_with_schedule` call with `rounds = ROUNDS + 1` is rejected;
  the `assert!(rounds <= ROUNDS)` precondition is documented and locked in by a
  `#[should_panic]` regression test.
- Test count **17** (7 library + 10 integration); the 9/9 Python reference and KAT
  vectors remain unchanged.

## 2. Version and independence

- Visible name: `Sable Lab vB-0.6 Beta (Bloo)`; git tag: `vB-0.6-beta`.
- **Bloo** (Foster's Home for Imaginary Friends) is a real/popular Cartoon Network
  character; the nickname is fan-chosen, with no affiliation or endorsement by Cartoon
  Network or Warner Bros. Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage) are historical.

## 3. Verification status

- `sl128`: **17 tests** (7 library + 10 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable main project vB-0.6 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.6-beta)
