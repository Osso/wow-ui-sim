# Wrath frame backdrops

## What it must do

- [ ] An XML `<Backdrop>` element (instance, else nearest template) sets the frame backdrop: `bgFile`, `edgeFile`, `tile`, `TileSize`, `EdgeSize`, `BackgroundInsets`, `Color`, `BorderColor`. VERIFIED: 47 Wrath XML files use it; the Mists, Era, Anniversary and Retail caches have none.
- [ ] `SetBackdrop`, `GetBackdrop`, `Set/GetBackdropColor` and `Set/GetBackdropBorderColor` read and write the same state.
- [ ] A color that was not set reads as white. INFERRED.
- [ ] A frame without a backdrop ignores color setters and returns no color. INFERRED.

## Implementation inventory

- `crates/sim-loading/src/wrath/backdrop.rs`, `crates/sim-xml/src/types_support.rs`, `crates/sim-widget/src/widget/frame_types.rs`

## Tests asserting this spec

- `tests/classic_wrath_backdrop.rs`

## Drawing

- [ ] `bgFile` fills the frame inside the insets, stretched, or repeated every `tileSize` (else `edgeSize`) when `tile` is set.
- [ ] `edgeFile` is a strip of eight parts (left, right, top, bottom, four corners). Corners are `edgeSize` square (39 when not set); sides repeat between them; top and bottom art is turned.
- [ ] `SetBackdropColor` tints the background, `SetBackdropBorderColor` the edge; without a color the art is untinted.
- [ ] The backdrop is below everything else the frame draws. A tooltip with a backdrop adds no default background.
- [ ] Geometry, texture coordinates and repeat counts follow `Blizzard_SharedXML/Backdrop.lua` (VERIFIED in that file; native drawing is INFERRED to match it).

Source: `crates/sim-gui/src/iced_app/quad_builders_backdrop.rs`. Test: `tests/classic_wrath_backdrop_quads.rs`.
