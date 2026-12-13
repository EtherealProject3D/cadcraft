# Modern Classic status

## CC-002 Classic Workspace Recreation

- **Review branch** · `feature/cc-002-classic-workspace`, based on CC-001 at `a915b5ca3fcae12aff364b2fbdff94e85f6e4a83`.
- **Review state** · The project owner accepted CC-001's technical results and rejected its visual direction. The supplied AutoCAD 2016 Classic reference now governs desktop layout. CC-002 is for visual review before integration.
- **Scope** · Traditional menus, drawing tabs, two top toolbar rows, Draw and Modify edge bars, a 2D default canvas, docked command line, and Model/Layout and drafting status controls. Routine layer and object property changes are available directly from the top bar.
- **Verification** · Windows release and reference-size desktop captures, 6,490 passing regressions, formatting, Clippy, architecture, assets, parity, and the WASM target check.
- **Review material** · [Layout specification](CC-002-LAYOUT.md), [handoff](HANDOFFS.md#cc-002-classic-workspace-recreation), [decisions](DECISIONS.md#cc-002-classic-workspace-recreation), and [verification](TESTING.md#cc-002-classic-workspace-recreation).

## CC-001 Visual Foundation

- **Review branch** · `feature/cc-001-visual-foundation`
- **Base** · Accepted CC-000 at `2b8fd92b289b959b1b05ce99fc455e4b7c0ba114`
- **Integration** · `dev` contains accepted CC-000. `main` points to the original 0.22.0 baseline.
- **Scope** · Semantic colors, shared typography and density, compact original-icon controls, and desktop verification. The workspace layout, command routes and drawing preference schema retain their existing behavior.
- **Verification** · Windows release, desktop smoke, 6,486 workspace tests, focused UI tests, formatting, Clippy, architecture, assets, parity, and WASM verified. Native 150% DPI and browser runtime coverage remain open.
- **Review** · See the [handoff](HANDOFFS.md#cc-001-visual-foundation), [decisions](DECISIONS.md#cc-001-visual-foundation), and [tests](TESTING.md#cc-001-visual-foundation). CC-001 stays on its feature branch through planning review.

## CC-000 Foundation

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

Planning accepted CC-000 and authorized CC-001. The [fork roadmap](ROADMAP.md) records the approved workspace and pass boundaries.
