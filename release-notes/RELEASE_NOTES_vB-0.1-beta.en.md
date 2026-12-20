# Sable Lab vB-0.1 Beta (Mordecai) — beta release notes

> [Türkçe](RELEASE_NOTES_vB-0.1-beta.md) | **English**

**Date:** 20 December 2026
**Tag:** `vB-0.1-beta`
**Status:** **BETA — experimental research, not production; no security claim.**

This is the first beta release of Sable Lab as an independent research repository
separated from the Sable main project. This repository is not production Sable code;
the Sable library and CLI do not use any code or result from it.

## 1. Independent repository

- Repository: <https://github.com/Edipcm-hash/sable-lab>
- The `lab/` subtree was moved to this repository's root with history preserved.
- New layout: `sl128/`, `docs/`, `analysis/`, `reference/`, `vectors/`.
- `lab/`-prefixed paths in documents now follow this repository's root layout;
  links to the Sable main repository are explicit GitHub URLs.
- `lab/` is no longer present in the Sable main repository; the main CI does not run
  this crate.

## 2. Independent CI and this release

- `.github/workflows/ci.yml`: Rust format, clippy (`-D warnings`), `sl128` tests
  (`cargo test --locked --offline`), Python reference validation and link checking.
- `scripts/check_links.py`: checks relative links across all Markdown files.
- The `sl128` Rust crate version **0.2.0** and the SL-128 **v0.2** design are
  unchanged; this repository release tag `vB-0.1-beta` is a packaging/CI/release
  identifier.
- KAT files and the reference implementations are preserved unchanged.

## 3. Limits

- **SL-128 is an experimental research cipher; it makes no security claim.**
- This repository has not undergone independent audit; cryptanalysis is at an early
  stage.
- Research results do not graduate into production Sable and must not be used to
  protect real secrets.
- The release label is synchronized with the Sable beta train (`vB-0.1-beta`), but the
  repository code and CI are independent of Sable.

## 4. References

- [README.en.md](../README.en.md) / [README.md](../README.md)
- [sl128/](../sl128/) — SL-128 v0.2 Rust reference
- [docs/ANALYSIS_v0.2.en.md](../docs/ANALYSIS_v0.2.en.md) / [docs/ANALYSIS_v0.2.md](../docs/ANALYSIS_v0.2.md)
- [Sable main project](https://github.com/Edipcm-hash/sable)
