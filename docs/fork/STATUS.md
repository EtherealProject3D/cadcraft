# CC-000 Foundation status

- **Review branch** · `feature/cc-000-foundation`
- **Baseline** · CADCraft 0.22.0 at `8273ef22d6170d81c2aeec8bcf5d53d9f8c02ff0`
- **Feature branch at entry** · `91fb6188664e4edf996a180d1956486a3abec856`
- **Date** · 2026-12-12

| Scope | Outcome |
| --- | --- |
| Windows/Rust environment | Rust compiler, MSVC linker, Windows SDK and native compile/link/run probe verified. |
| Release build and regressions | Windows release build passed. Workspace suite passed with 6,485 tests, zero failures and 24 existing ignored cases. |
| Desktop smoke | Sample, effective 150% scaling at a wide aspect ratio, drafting, layers, tabs, DXF/DWG round trips and workspace restore passed. See [TESTING.md](TESTING.md). |
| Upstream CI | Format, Clippy, tests, i18n, assets and layers passed on the final retry. WASM was blocked by the missing Rust target. |
| UI architecture and approved workspace reuse | Source audit recorded in [DECISIONS.md](DECISIONS.md). |
| Fork coordination | [HANDOFFS.md](HANDOFFS.md) gives the review sequence and [CHANGELOG.md](CHANGELOG.md) records the pass. |

The feature branch started one commit ahead of the baseline and contained the initial [ROADMAP.md](ROADMAP.md). This status and [TESTING.md](TESTING.md) record the subsequent verification. The CC-000 patch adds five documents under `docs/fork/`. The CAD engine, file formats, lockfile, UI, license files and attribution have no changes in this patch.

CC-001 is pending review of CC-000 and the verification outcomes. The [fork roadmap](ROADMAP.md) remains the record of the approved workspace and pass boundaries.
