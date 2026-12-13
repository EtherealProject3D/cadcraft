# CC-002 layout specification

The operator supplied a 1366 × 768 reference of the classic workspace. The application fills the frame through about y=728. The desktop taskbar below that boundary and the red annotations are outside the application. The reference establishes placement and workflow. CADCraft retains its own identity and original glyphs.

| Region in the reference | CC-002 functional requirement |
| --- | --- |
| Top title and quick access, about 25 px | Present the document title and existing quick-access file commands in CADCraft chrome. |
| Menu, about 20 px | Traditional File, Edit, View, Insert, Format, Tools, Draw, Dimension, Modify, Parametric, Window, and Help ordering, with existing command routes and localized names. |
| Drawing tabs, about 28 px | Put Start, open drawings, and New Drawing below the menu and above both toolbar rows. Reuse tab switching, context menus, and dirty-document close. |
| First horizontal toolbar row, about 26 px | Navigation and editing groups followed by the Styles selectors. Keep each visible style selector backed by the current drawing and its registered style commands. |
| Second horizontal toolbar row, about 25 px | Layers followed by Properties. Layers needs a current-layer selector and routine visibility, freeze/thaw and lock/unlock actions in the toolbar. Properties needs color, linetype and lineweight selectors that report current values or mixed selection and apply through the existing commands. |
| Canvas and side tools, about 515 px high | Give the model space the center of the window, using icon-width vertical Draw and Modify toolbars at the left and right. Provide overflow or existing menus for the remaining tools. Large palettes stay available by command or menu and start closed. Use the normal 2D top view and keep the lower-left drawing axes. Omit the upper-right ViewCube and WCS badge from the default workspace and omit the reference's floating 3D controls. |
| Bottom command region, about 56 px | Provide a dedicated docked area with an editable prompt and resizable history. Preserve existing command input, completion, history and keyboard focus behavior. |
| Bottom strip, about 30 px | Model and paper layout tabs anchor the left. Drafting toggles and layout/navigation status controls anchor the right with usable overflow at narrower widths. |

These are reference proportions measured in screenshot pixels. Implementation should translate them into logical points and compare at a matching client size. Validate the menu and overflow routes, layer and property writes, style changes, command prompt and history behavior, drawing and layout tabs, and the default 2D viewport. Publish the matched desktop capture for owner review before integration.

## Differences for review

- Desktop dark capture samples show `#4A4A4A` along the menu, `#383838` in the drawing tabs and status strip, `#5C5C5C` in both tool rows and the edge strips, and `#212830` in model space. The command history and prompt use `#C8C8C8` and `#FFFFFF`. The reference has a gradient across the title and menu chrome.
- Title bar controls use native Windows chrome and CADCraft branding. Toolbar glyphs, status controls, menu text, and style defaults come from CADCraft and the active drawing. The drawing in the review capture uses English and the stock `Standard` dimension style. The reference is localized in French and displays `ISO-25`.
- The ViewCube, its WCS badge, and floating 3D toolbar are intentionally absent. The lower-left UCS drawing indicator follows drawing settings. CADCraft's 2D viewport retains normal pan and zoom and omits the reference's horizontal and vertical scrollbar tracks.
- The command line presents CADCraft's actual command history and prompt. The reference shows prior input for an AutoCAD workspace command.
- At narrower widths the Styles or Properties selectors can move into toolbar menus. The edge toolbars scroll vertically where necessary. Available panel and toolbar commands remain reachable through the standard menus or command line.
