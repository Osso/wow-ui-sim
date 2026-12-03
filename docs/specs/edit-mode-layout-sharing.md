# Edit Mode layout sharing

Retail `EditModeManagerDocumentation.lua:11–39,163–208` declares the two layout conversion functions and table shapes. The original `Shared/EditModeManager.lua:1374–1378,1524–1527` copies the exported string, and `Shared/EditModeDialogs.lua:337–359` imports it.

## What it must do

- [x] INFERRED: Copy To Clipboard exports the current complete layout, including its name, systems, anchors, and settings; distinct layouts export distinct strings.
- [x] INFERRED: Pasting an exported string in the original Import dialog restores the layout data. Invalid text returns no layout.

## How it works

- [Edit Mode layout model](edit-mode-layout-selection.md)

## Implementation inventory

- `src/c_api/c_edit_mode_cache/share_codec.rs`: local printable compressed layout representation and inverse.

## Tests asserting this spec

- `tests/retail_visible_ui_13.rs`: original Share and Import menu controls.

## Known gaps (current cycle)

- VERIFIED (R88h160): export takes a non-nil table and returns a string; import takes a non-nil string and may return no values. INFERRED native fragment: the importer reads a space-delimited version. Complete native grammar remains UNKNOWN; the versioned simulator-local codec is not advertised as Blizzard-compatible.

## Out of scope

- Interchange with native client share strings until the wire format is established.
