# Fork changelog

## CC-002 Classic Workspace Recreation

- Reordered the desktop workspace to follow the supplied Classic reference, including top drawing tabs, stacked toolbars, narrow Draw and Modify strips, a docked command line, and the bottom Model/Layout and status strip.
- Added command-backed Layers, Properties, and Styles toolbars with direct layer state changes and editable drawing or selection properties.
- Adopted the reference's dark surface colors for the Classic workspace. Large palettes, the ViewCube and its WCS badge start hidden. New blank startups open with the grid off.
- Added regression coverage for workspace geometry, command-line input, top toolbar actions, and the hidden ViewCube default.

## CC-001 Visual Foundation · 2026-12-12

- Applied the Modern Classic dark palette through semantic theme tokens with separate light and system-theme behavior.
- Added a denser square toolbar, consistent typography, and shared hover, pressed, selected, disabled and focus visuals using original CADCraft glyphs.
- Preserved the workspace order, drawing color preferences, command behavior and file compatibility.
- Recorded the Windows and WASM verification and paired desktop captures in the handoff.

## CC-000 Foundation · 2026-12-12

- Established the fork status, review handoff, architecture decisions, changelog, and testing record.
- Identified reusable workspace components and documented the changes needed to deliver the approved Modern Classic layout.
- Recorded the 0.22.0 Windows environment, baseline verification outcomes, and remaining verification limits.
