# Sable Lab v1.0 Stable Untested — release notes

> [Türkçe](RELEASE_NOTES_v1.0.md) | **English**

**Date:** 21 December 2026
**Tag:** `v1.0.0`
**Status:** **Stable Untested — experimental research, not production; no security claim.**

The v1.0 release of Sable Lab. It ships on the same day and with the same `v1.0.0` tag
as Sable v1.0 Stable Untested. This release has no new feature, API or test change;
only the release name, documentation and release notes were updated. The SL-128 v0.2
design, KAT vectors and `sl128` crate version (0.2.2) are unchanged.

## 1. Scope

- No new feature, API or test change.
- Lab test count **19** (7 library + 12 integration); Python reference 9/9.
- The previous vB-0.8 regression (`key_schedule_is_deterministic_and_has_round_keys`) remains.
- "Stable" is not a maturity/continuity claim for this research crate; there is **no
  independent external security audit** and it cannot be used in production.

## 2. Version and independence

- Visible name: `Sable Lab v1.0 Stable Untested`; git tag: `v1.0.0`.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo, Ed, Edd, Johnny Bravo)
  are historical.

## 3. Verification status

- `sl128`: **19 tests** (7 library + 12 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; no security claim and not for production.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable main project v1.0 Stable Untested](https://github.com/Edipcm-hash/sable/releases/tag/v1.0.0)
