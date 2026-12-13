# CC-000 review handoff

Review [STATUS.md](STATUS.md) for the branch and completion state, [TESTING.md](TESTING.md) for verification, and [DECISIONS.md](DECISIONS.md) for the architecture and reuse plan. The approved workspace and pass boundaries are in the [fork roadmap](ROADMAP.md).

The existing application provides a command-backed menu and tool inventory, drawing and layout tabs, original icon glyphs, a resizable Layer Properties Manager, dockable Properties, a command prompt and history, drafting toggles, configurable canvas colors, and a versioned native workspace. The largest workspace changes are the chrome order, customizable toolbar docking, a docked command line, and optional canvas scrollbars.

## Reviewer walkthrough

1. Check the tested source commit and compare the feature branch to it. The expected delta is the existing fork roadmap and the CC-000 documents.
2. Review the verification table and repeat any pending desktop or platform checks in [TESTING.md](TESTING.md) before accepting the baseline.
3. Confirm CC-001 can work within the existing theme and font APIs. Approve palette values and density targets against representative drawings in both themes before any default changes.
4. Review the dock and persistence constraints before approving CC-002 and CC-003. Separate horizontal and vertical toolbar planning from the existing sidebar panel topology, and retain a usable path when native floating windows are unavailable.
5. Bring forward the verification matrix for CC-004 through CC-007. Give particular attention to command focus across floating panels, file-loss warnings, narrow-window overflow, 150% DPI, and preference migration.

CC-001 and later passes require review of this handoff. See [DECISIONS.md](DECISIONS.md#recommended-implementation-order) for the proposed implementation sequence.
