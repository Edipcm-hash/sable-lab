# Sable Lab vB-0.8 Beta (Edd) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.8-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.8-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The eighth independent beta release of Sable Lab, published in sync with Sable vB-0.8
Beta (Edd). The SL-128 v0.2 design, KAT vectors and `sl128` crate version (0.2.2) are
unchanged.

## 1. Key-schedule determinism regression

- `sl128/tests/sl128.rs`: added the `key_schedule_is_deterministic_and_has_round_keys`
  test.
- For the same key, `expand_key` returns the same `KeySchedule` in two calls and
  `round_keys` length is `ROUNDS` (32).
- Test count **19** (7 library + 12 integration); the 9/9 Python reference and KAT
  vectors remain unchanged.

## 2. Version and independence

- Visible name: `Sable Lab vB-0.8 Beta (Edd)`; git tag: `vB-0.8-beta`.
- **Edd** ("Double D", Ed, Edd n Eddy) is a real/popular Cartoon Network character; the
  nickname is fan-chosen, with no affiliation or endorsement by Cartoon Network or
  Warner Bros. Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo, Ed) are historical.

## 3. Verification status

- `sl128`: **19 tests** (7 library + 12 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable main project vB-0.8 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.8-beta)
