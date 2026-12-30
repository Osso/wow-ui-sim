# Radial progress of textures

A texture with a radial progress bar draws only a sector around its center (Retail, PTR and Forever, 12.1). Stock use: `Blizzard_Gamepad/UI/Reticle/GamepadReticle.xml` on PTR and Forever.

VERIFIED means the generated API documentation of the client, or the clean-room answer that the line names. Clean-room answer 499 leaves the pixel rules open; those lines stay INFERRED.

## What it must do

- [ ] The methods, the XML element and the animation work on Retail, PTR and Forever; the client tables of the three have the same methods (VERIFIED). The other clients have none of them.
- [ ] The setters keep the percent, the offsets, the feather and the direction for their getters. The defaults are percent 1, start 0, end 0, feather 0, not reversed (VERIFIED, answer 499).
- [ ] Each setter turns the radial drawing on. Each attribute of the XML element `<RadialProgressBar>` applies alone, and the element without one changes nothing. There is no method `SetVisualRadialProgressBarMode` (VERIFIED, answer 499). `ClearRadialProgressBar` turns it off, draws the whole texture and restores the defaults.
- [ ] Offset 0 is at the bottom. The bar fills clockwise, and counterclockwise with `reverse` (VERIFIED). The start offset counts clockwise for both directions (INFERRED).
- [ ] The end offset is the part that is cut away. The drawn length is percent times (1 - end offset) of a turn (VERIFIED, answer 499). The stock reticle has a whole circle with start 0.5, and two half circles with end 0.5.
- [ ] The angle is measured in the unit square of the region (INFERRED). The picture does not move or scale; the sector is cut out of it.
- [ ] The sector turns with the rotation of the texture (INFERRED). The ring of the stock key icon (`InputIconTexture.xml`, `rotation="180"`) starts at the top, where its tip is.
- [ ] A `RadialProgress` animation writes the percent from `fromPercent` to `toPercent` with its smooth progress. It writes nothing during the start delay in forward play (VERIFIED, answer 258). The last percent stays after the end.
- [ ] A StatusBar with `Enum.StatusBarRenderMode.Radial` shows its whole fill texture and gives its value as the percent (VERIFIED, answer 448). Fill style, orientation and `SetReverseFill` do not change the picture; `StandardNoRangeFill` still gives 1 for an empty range. The bar leaves the offsets, the direction and the feather of the texture alone. The linear mode clears the radial state (VERIFIED, answer 499).
- [ ] `GetRenderMode` gives the number of the mode, 0 by default. `SetRenderMode` reads a string as its number, or as 0. Only the low byte counts: 256 is 0, 257 is 1, and 2 and -1 are errors (VERIFIED, answer 499).
- [ ] A screen without a radial bar pays one lookup in an empty table for each region.

## Known gap

- The feather is kept but not drawn: its width and its form are UNKNOWN (answer 499). No stock file of the three clients sets it.

## Tests

- `crates/sim-gui/src/iced_app/quad_builders_radial_tests.rs`: angles, clear, animation, status bar.
- `src/loader/tests/wow_api_globals/frames_and_attributes.rs`: defaults, round trip and XML.
