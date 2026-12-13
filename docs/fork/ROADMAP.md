# Modern Classic fork roadmap

Upstream baseline: 0.22.0, commit 8273ef22d6170d81c2aeec8bcf5d53d9f8c02ff0.
Keep main stable, integrate accepted work on dev, develop on feature/cc-*.
Preserve upstream licensing, attribution, engine and command registry. Use original icons and branding; the operator's AutoCAD 2016 Classic screenshot is a behavioral/layout reference, not a source of assets.

## Approved workspace
Traditional menus; no ribbon. Compact charcoal toolbars, blue-gray canvas (#1E272F proposed), drawing tabs above horizontal toolbars, drawing tools left, modify tools right, floating/dockable toolbars, separate resizable classic layer manager, dockable properties, docked resizable command line, model/layout tabs and compact status bar. Customizable colors, icon sizes, layout persistence, light/dark themes, optional scrollbars, high-DPI and ultrawide support.

## Passes
- CC-000 Foundation: baseline build, tests, UI audit and coordination docs.
- CC-001 Visual foundation: theme tokens, typography, spacing and controls.
- CC-002 Workspace layout: menus, toolbars and drawing tabs.
- CC-003 Toolbar system: docking, floating, customization and original icons.
- CC-004 Layer and property management.
- CC-005 Drafting workspace: command line, status, layouts, navigation.
- CC-006 Customization and scaling.
- CC-007 QA, performance and packaging.

## CC-000 status and handoff
Initial repository inspection complete. Rust 1.95+, egui/eframe 0.37 with pinned upstream forks. UI is separate from engine. Audit crates/ui-egui/src/{chrome,theme.rs,docking.rs,layers.rs,managers,menus.rs,icons.rs,cmdline.rs,title_bar.rs,palettes,control.rs} and apps/cadcraft. Determine existing capabilities before implementing replacements. Preserve headless command access, accessibility, translations and web compatibility.
Windows baseline is NOT built or tested yet. Run rustc --version, cargo build --locked --release -p cadcraft, cargo test --locked --workspace, cargo xtask ci; record actual outcomes and blockers. Launch sample with isolated CADCRAFT_CONFIG_DIR and inspect at 150% scaling and ultrawide. Verify drawing, selection, snapping, undo, layers, tabs, save/open on disposable fixtures. Unsupported entities may be lost on save; never test on original production drawings. Keep existing upstream roadmap and agent instructions intact; add fork status/testing/decisions/handoff docs under docs/fork. Do not begin visual implementation until baseline results and audit are reviewed. No application code changed in this pass so far.
