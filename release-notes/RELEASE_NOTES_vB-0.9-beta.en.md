# Sable Lab vB-0.9 Beta (Johnny Bravo) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.9-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.9-beta`
**Status:** **BETA / release candidate — experimental research, not production; no security claim.**

The ninth and **final beta** release of Sable Lab, published in sync with Sable vB-0.9
Beta (Johnny Bravo). This release has no new feature or test change; only the release
name, documentation and release notes were updated. The SL-128 v0.2 design, KAT vectors
and `sl128` crate version (0.2.2) are unchanged.

## 1. Scope

- No new feature, API or test change: release-candidate freeze release.
- Lab test count **19** (7 library + 12 integration); Python reference 9/9.
- The previous vB-0.8 regression (`key_schedule_is_deterministic_and_has_round_keys`)
  remains.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 2. Version and independence

- Visible name: `Sable Lab vB-0.9 Beta (Johnny Bravo)`; git tag: `vB-0.9-beta`.
- **Johnny Bravo** is a real/popular Cartoon Network character; the nickname is
  fan-chosen, with no affiliation or endorsement by Cartoon Network or Warner Bros.
  Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo, Ed, Edd) are historical.

## 3. Verification status

- `sl128`: **19 tests** (7 library + 12 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- No new feature was added; CI and dependency configuration are unchanged.

## 4. v1.0 and beyond

- vB-0.9 is the final beta/release candidate; **v1.0 is not automatically published**.
- The v1.0 entry gate and open items are assessed in the Sable main project's
  `docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md`/`.md`.
- SL-128 has no independent review/audit; its research status is unchanged.

## 5. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable main project vB-0.9 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.9-beta)
