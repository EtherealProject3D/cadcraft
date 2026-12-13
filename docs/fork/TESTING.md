# Modern Classic verification

## CC-002 Classic Workspace Recreation

The comparison uses a fresh Windows profile and a blank 2D drawing to match the reference. The 1366 × 702 capture covers the CADCraft client area at 120 native DPI (125%) and 1.0× application zoom. The reference's Windows frame and desktop taskbar are outside that measurement. The second capture opens the same drawing's Layers dropdown after adding two test layers. The package includes both screenshots, 105 application controls, and 137 native UI Automation nodes.

The first desktop capture exposed a clipped Styles selector and the visible default grid. The second iteration compressed the Styles row and hid the grid for a new, untemplated startup drawing. The final comparison checks that the visible bounds of the last selector fit, the large side docks and ViewCube are hidden, and Layers, Properties, Styles, and the command line expose their labels. See [remaining visual differences](CC-002-LAYOUT.md#differences-for-review).

Focused egui tests exercise tab and toolbar placement, the Parametric menu, command entry and history, current layer changes, layer visibility/freeze/lock and layer state restoration, property defaults and a selected-entity color change, and all four Styles selectors. The ViewCube check covers its hidden default and the existing explicit toggle. Windows captures and automated tests supplement the owner's live inspection.

The initial full run exposed three ViewCube tests affected by a shared default change. The final implementation hides the widget when the native host selects Classic. Web and library callers keep their previous default. Existing tests were kept intact.

| Check | Result |
| --- | --- |
| Windows release | `cargo build --locked --release -p cadcraft` passed. The packaged executable matched the built binary by SHA-256 and opened a responding Windows review window. |
| Full workspace regressions | `cargo test --locked --workspace --no-fail-fast` passed. 6,490 tests passed, none failed, and 24 existing tests were ignored across 118 targets. |
| Focused Classic workspace tests | Four passed. |
| Formatting and Clippy | Passed, including `--workspace --all-targets -- -D warnings`. |
| Architecture and assets | Fourteen crates checked without layer violations. All 34 asset files have attribution. |
| Command parity | Passed. Registry coverage stayed at 306 of 491 reference menu items. |
| WASM | The target check passed. Native-only paths emit the existing target-specific dead-code warnings. Browser runtime is outside this verification. |

## CC-001 Visual Foundation

CC-001 uses the same Windows, Rust 1.99 and MSVC host as CC-000. The active Rust toolchain now includes `wasm32-unknown-unknown`. The local build and checks use the existing short-drive mapping for Cargo's Windows path limits.

### Desktop checks

The paired captures use the stock Bracket sample, an isolated profile, and Zoom Extents after each resize. The unchanged baseline is CC-000 at `2b8fd92`. The standard client capture is 1500 × 950 pixels, narrow is 850 × 700, and ultrawide is 2200 × 800. Both builds used 120 native DPI with 1.0× application zoom for those pairs. The Windows controls and native UI Automation tree were read alongside each capture.

| Check | Result |
| --- | --- |
| Palette and readability | Sampled the approved toolbar, menu, status, separator, and model background colors in the dark capture. Inspected the light and dark labels, original glyphs, squared controls, group separators and alignment. |
| Dark, light, system | Explicit dark and light each showed their intended chrome. System resolved to the host's dark appearance. |
| Existing preferences | CC-000 wrote the isolated profile with model `#162C40`, paper `#F1DFC5`, selection `#E8B832`, a 15-point snap marker, and light mode. CC-001 read those values before changing anything. Theme switching retained the custom colors. Model, paper, and selected-entity captures exercised the three color overrides. |
| Narrow and ultrawide | The narrow toolbar exposed its enabled More control and kept Model visible. The narrow canvas is constrained by the existing side dock widths. The ultrawide capture kept the established toolbar, palettes and status alignment. |
| DPI | The two attached monitors reported 125% and 100% native OS scaling. The effective 150% capture used 120 native DPI and 1.2× application zoom, producing an 1800 × 1140 client. Physical 150% monitor coverage remains open. |
| Focus and accessibility | Windows UI Automation focused the New Drawing toolbar button. The app reported real focus, the capture showed its outline, and Tab advanced to Open. The standard captures contained 252 UI Automation nodes before and 253 after. Full screen-reader operation remains outside these checks. |

### Automated checks

| Command | Result |
| --- | --- |
| `cargo build --locked --release -p cadcraft` | Passed on Windows. The final rebuild took 2m 20s. |
| `cargo fmt --all -- --check` | Passed. |
| `cargo test --locked --workspace --no-fail-fast` | Passed with 6,486 passed, 0 failed, 24 existing ignored, and 0 filtered out across 118 summaries. Includes the new light/dark contrast regression. |
| `cargo test --locked --workspace chrome_geometry` | Passed all five chrome checks. The separate focused run passed the original Escape test and both shared-control state tests. |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Passed. |
| `cargo xtask layers` and `cargo xtask assets` | Passed with 14 crates and no layering violations, and all 34 assets attributed. |
| `cargo xtask parity` | Passed at 306 of 491 covered menu items. The generated report differed only in its timestamp, which was omitted from the commit. |
| `cargo xtask wasm` | Passed for all nine WASM-safe crates after installing the target. It reported target-specific dead-code warnings in source outside the CC-001 patch. Browser runtime testing remains separate. |

The first regression run exposed an Escape interaction change from reducing general spacing. Restoring the existing general spacing preserved the click and Escape sequence while retaining compact button padding. The original Escape test then passed unchanged. The toolbar overflow fixture now uses a width that exercises overflow with the smaller toolbar. The shared-control tests assert the new selected fill, pressed fill, selection underline and focus ring while retaining the original glyph, accessibility, keyboard activation, disabled-state, and cancelled-click checks.

## CC-000 baseline verification

### Source and environment

| Item | Observed |
| --- | --- |
| Baseline | CADCraft 0.22.0, `8273ef22d6170d81c2aeec8bcf5d53d9f8c02ff0` |
| Windows | Windows 11 Pro 26H2, build 26300.10251 |
| Rust | Stable `rustc 1.99.0 (b940084d7)`, Cargo 1.99.0, host/target `x86_64-pc-windows-msvc`. The workspace declares Rust 1.95. |
| Native build tools | Visual Studio 2022 Community, MSVC 14.44.35207, `cl.exe` 19.44.35229, linker 14.44.35229, Windows SDK 10.0.26100.0 |
| Toolchain smoke | A standalone Rust hello-world compiled for `x86_64-pc-windows-msvc`, linked and ran with exit code 0. |
| Optional fonts | `CRAFT_FONTS_DIR` was unset. The optional embedded Craft font pack requires separate coverage, especially on the web where OS fonts are unavailable. |
| WASM target at entry | `wasm32-unknown-unknown` was absent from the active toolchain. |

### Baseline commands

Run from the unchanged source checkout and capture the exit status for each command. `cargo xtask ci` is fail-fast (formatting, Clippy, tests, i18n, assets, layers and WASM). A failure in its runner or an early stage gives no result for the later stages.

| Command | Outcome |
| --- | --- |
| `cargo build --locked --release -p cadcraft` | Passed on the detached baseline using the short drive path. Exit 0, release profile in 5m 22s. |
| `cargo test --locked --workspace` | Passed on the detached baseline. Exit 0. The 118 test summaries total 6,485 passed, 0 failed, 24 ignored, and 0 filtered out. The test profile compiled in 8m 45s. |
| `cargo xtask ci` | Initial short-path run exited 1 at the nested test build with Windows error 5 because Cargo tried to replace the running `xtask.exe`. The final retry with a copied runner passed format, workspace Clippy, tests, i18n, assets and layers. It exited 1 at WASM because the host lacks `wasm32-unknown-unknown` standard libraries (E0463). |
| `cargo fmt --all -- --check` | Passed in the initial feature checkout, whose only difference from the baseline was the fork roadmap. |

The initial release build, workspace test and CI commands each exited 101 before compilation. Cargo's Git checkout exceeded the Windows path limit inside a nested `craft-libs` test fixture. The retry mapped a temporary drive to the working directory and used it for the checkout, `CARGO_HOME`, and the target directory. The five Git dependencies were verified at their lockfile revisions, and downloaded registry archives were checked against their locked SHA-256 values.

For the Windows CI runner retry, the compiled `xtask.exe` was copied outside Cargo's target directory and that copy ran the same `ci` subcommand on the detached baseline. Cargo could then rebuild its original executable. The first copied-runner attempt hit a loopback timeout in `mcp_connect::connect_with_address_routes_to_that_endpoint`. The test passed in the independent locked workspace run and in the final CI retry with `RUST_TEST_THREADS=4`. The recovered CI run verified all 34 attributed asset files, 14 crates with zero layer violations, and the translation-gap report. That report is diagnostic and uses English fallback for missing translations. WASM compilation and browser runtime coverage remain pending on a host with the target installed.

### Desktop smoke matrix

Set `CADCRAFT_CONFIG_DIR` to a new disposable directory, then launch the built executable with `--sample`. For programmatic checks, configure the optional loopback control port and use the documented session-token flow. Keep screenshots and geometry evidence together with visible controls and focused elements. See the [control protocol](../control-protocol.md).

| Scenario | Check |
| --- | --- |
| Startup and baseline layout | Capture the sample in the default workspace. Record window and canvas dimensions, visible surfaces and the keyboard focus. Confirm the menu, toolbars, drawing tabs, Properties, Layers, command history, Model/layout tabs and status toggles are reachable. |
| 150% and ultrawide | Record actual Windows DPI and app interface scale separately. At 150% OS scaling and an actual ultrawide client area, check title controls, tab overflow, clickable hit targets, menu popups and canvas-coordinate alignment. An interface zoom setting of 1.5 exercises UI scaling only. |
| Draw, select, snap and undo | Draw a line with the command prompt and a shape with a tool button. Select an entity through the canvas, acquire an endpoint snap, then undo/redo an edit. Compare drawing entities, selection and snapped point against expected geometry. |
| Layers and Properties | Create and switch to a test layer. Change its visibility or color and inspect a selected entity's properties. Confirm undo and that UI edits use the same command path as automation. |
| Drawing and layout tabs | Open a second disposable drawing, switch drawing tabs, and switch Model/layout. Close a dirty document and verify the save prompt and Cancel route. |
| Save and reopen | Save to a new disposable DXF or DWG path. Reopen it and compare supported entities, layers and drawing layout. Check any loss warning or `notSaved` result before accepting the output. Use copies of fixtures because unsupported entity types can be dropped on save. |
| Restore a workspace | Resize history and dock/float Properties, restart with the same isolated config, and verify restored preferences, keyboard focus and reset behavior. |

The Windows release executable presented the stock Bracket sample on the GPU canvas. Captures measured 2000 × 1250 by default and 2250 × 813 at a wide aspect ratio. The second run used 120 native DPI (125%) with 1.2× application zoom for effective 150% UI scaling. Both captures had 163 observed controls. The wide capture showed the existing toolbar, menu, drawing tabs, Tool Sets, Layers, Properties, canvas, floating command bar, layout tabs and status controls. The control run confirmed command-line drawing, canvas selection, endpoint snap, undo and redo on a disposable drawing.

The same desktop smoke run verified the current test layer and changed its color to Blue. A paper layout tab changed the active space, and clicking the Bracket drawing tab switched back to the sample. The Layers menu action opened the separate manager, whose wide capture had 212 observed controls. Both the disposable DXF and DWG were saved, closed, and reopened from disk. Each reopened with one entity, the same drawing extents and layout names, and the same Blue QA layer as the current layer. The reopened drawing tab was present. These fixtures cover the supported line/layer/layout path. The existing I/O suite documents broader format limitations.

The native workspace restored five history rows and a floating Properties panel after exit and restart using the same isolated profile. Reset redocked the panel. These settings were changed through the Options and dock commands. Screen-reader operation, physical 150% OS scaling across monitors, and native drag/resize gestures remain outside the desktop smoke results.

Headless engine and UI harness tests complement the desktop matrix. Native secondary windows, per-monitor DPI, graphics drivers and file dialogs require runtime coverage. Browser persistence, formatting of non-Latin UI text, and platform-specific host paths require their respective environments.

### Existing regression coverage to carry forward

- The [UI integration harness](../../crates/ui-egui/tests/it/main.rs) groups chrome geometry, menu and toolbar visibility, drawing-tab keys, status toggles, docking workflows, floating-window focus, command input, snap cycling and property editing checks.
- The [I/O integration suite](../../crates/io/tests/it/main.rs) contains DXF/DWG round-trip checks and existing ignored cases documenting format limitations. The [save-loss regressions](../../crates/ui-egui/tests/save_loss.rs) exercise the user-facing warnings.
- [Native workspace tests](../../apps/cadcraft/src/workspace.rs) cover persistence and fallback. [Browser layout tests](../../apps/cadcraft-web/src/panel_layout.rs) cover its separate layout representation. Keep browser runtime checks distinct from host-side Rust tests.
