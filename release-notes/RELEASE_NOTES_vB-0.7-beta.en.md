# Sable Lab vB-0.7 Beta (Ed) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.7-beta.md) | **English**

**Date:** 21 December 2026
**Tag:** `vB-0.7-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

The seventh independent beta release of Sable Lab, published in sync with Sable vB-0.7
Beta (Ed). The SL-128 v0.2 design, KAT vectors and `sl128` crate version (0.2.2) are
unchanged.

## 1. Byte-codec regression

- `sl128/tests/sl128.rs`: added the `byte_codecs_roundtrip_and_use_little_endian_words`
  test.
- It verifies the little-endian word layout and round-trip of the 16-byte block and
  32-byte key codecs: `block_from_bytes`/`block_to_bytes` and
  `key_from_bytes`/`key_to_bytes`.
- Test count **18** (7 library + 11 integration); the 9/9 Python reference and KAT
  vectors remain unchanged.

## 2. Version and independence

- Visible name: `Sable Lab vB-0.7 Beta (Ed)`; git tag: `vB-0.7-beta`.
- **Ed** (Ed, Edd n Eddy) is a real/popular Cartoon Network character; the nickname is
  fan-chosen, with no affiliation or endorsement by Cartoon Network or Warner Bros.
  Discovery implied.
- The repository is independent of the Sable main project; Sable code/CLI does not
  depend on Lab.
- Repository: <https://github.com/Edipcm-hash/sable-lab>. Previous beta releases
  (Mordecai, Rigby, Darwin Watterson, Benson, Courage, Bloo) are historical.

## 3. Verification status

- `sl128`: **18 tests** (7 library + 11 integration).
- Python reference: 9 vectors verified.
- CI: fmt, clippy, `cargo test --locked --offline`, Python reference, link check.
- SL-128 remains an experimental research cipher; **no security claim** and not for
  production.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [release-notes/README.en.md](README.en.md) — release-note index
- [sl128/src/lib.rs](../sl128/src/lib.rs)
- [Sable main project vB-0.7 Beta](https://github.com/Edipcm-hash/sable/releases/tag/vB-0.7-beta)
