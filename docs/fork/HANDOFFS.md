# Modern Classic review handoffs

## CC-002 Classic Workspace Recreation

Open the Windows release with an empty drawing. Compare the relative heights and alignment of the tab strip, toolbar rows, side toolbars, command line, and bottom tabs and status controls against the supplied reference. The review capture is of the running Windows release at equivalent client dimensions.

In the second toolbar row, create a layer directly from the Layers dropdown, make it current, and turn another layer off, freeze it, and lock it. Save and restore a named layer state. Test the color, linetype, and lineweight dropdowns first with an empty selection and then with a selected entity. The first toolbar row offers text, dimension, table, and multileader styles from the drawing. Press F2 or use the command-history chevron, enter a command, and switch between Model and a paper layout. Larger palettes remain accessible through their existing commands and menus.

The remaining differences are in [the layout comparison](CC-002-LAYOUT.md#differences-for-review). Visual acceptance belongs to the project owner. Keep the feature branch apart from `dev` and `main` until the owner accepts the result.

## CC-001 Visual Foundation

CC-000 was accepted and integrated into `dev` at `2b8fd92`. The CC-001 branch starts from that commit. Review the Windows executable and the paired Bracket sample captures at standard, narrow, and ultrawide sizes. The captures use identical client dimensions within each pair. Check the seven approved dark colors, label readability, the original icon shapes, toolbar grouping, and the shape of the selected and focused indicators. The native accessibility captures record names and focus alongside the screenshots.

The compact toolbar retains its existing command groups and overflow. Existing menus, drawing and layout tabs, docking, and command-line structure are part of the comparison. Check the measured results and DPI distinction alongside the palette and derived colors. [Verification](TESTING.md#cc-001-visual-foundation) · [Visual decisions](DECISIONS.md#cc-001-visual-foundation)

The CC-001 branch is the review boundary. Integration into `dev` and CC-002 begin after planning review.

## CC-000 Foundation

Review [STATUS.md](STATUS.md) for the branch and completion state, [TESTING.md](TESTING.md) for verification, and [DECISIONS.md](DECISIONS.md) for the architecture and reuse plan. The approved workspace and pass boundaries are in the [fork roadmap](ROADMAP.md).

The existing application provides a command-backed menu and tool inventory, drawing and layout tabs, original icon glyphs, a resizable Layer Properties Manager, dockable Properties, a command prompt and history, drafting toggles, configurable canvas colors, and a versioned native workspace. The largest workspace changes are the chrome order, customizable toolbar docking, a docked command line, and optional canvas scrollbars.

## Reviewer walkthrough

1. Check the tested source commit and compare the feature branch to it. The expected delta is the existing fork roadmap and the CC-000 documents.
2. Review the verification table and repeat any pending desktop or platform checks in [TESTING.md](TESTING.md) before accepting the baseline.
3. Confirm CC-001 can work within the existing theme and font APIs. Approve palette values and density targets against representative drawings in both themes before any default changes.
4. Review the dock and persistence constraints before approving CC-002 and CC-003. Separate horizontal and vertical toolbar planning from the existing sidebar panel topology, and retain a usable path when native floating windows are unavailable.
5. Bring forward the verification matrix for CC-004 through CC-007. Give particular attention to command focus across floating panels, file-loss warnings, narrow-window overflow, 150% DPI, and preference migration.

CC-001 and later passes require review of this handoff. See [DECISIONS.md](DECISIONS.md#recommended-implementation-order) for the proposed implementation sequence.
