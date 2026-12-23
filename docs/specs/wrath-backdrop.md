# Wrath frame backdrops

## What it must do

- [ ] An XML `<Backdrop>` element (instance, else nearest template) sets the frame backdrop: `bgFile`, `edgeFile`, `tile`, `TileSize`, `EdgeSize`, `BackgroundInsets`, `Color`, `BorderColor`. VERIFIED: 47 Wrath XML files use it; the Mists, Era, Anniversary and Retail caches have none.
- [ ] `SetBackdrop`, `GetBackdrop`, `Set/GetBackdropColor` and `Set/GetBackdropBorderColor` read and write the same state.
- [ ] A color that was not set reads as white and draws no fill. INFERRED.
- [ ] A frame without a backdrop ignores color setters and returns no color. INFERRED.

## Gaps

- The renderer draws the set colors only. It does not draw `bgFile` or `edgeFile`.

## Implementation inventory

- `src/wrath/backdrop.rs`, `crates/sim-xml/src/types_support.rs`, `crates/sim-widget/src/widget/frame_types.rs`

## Tests asserting this spec

- `tests/classic_wrath_backdrop.rs`
