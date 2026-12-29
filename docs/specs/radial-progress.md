# Radial progress of textures

A texture with a radial progress bar draws only a sector around its center (Retail, PTR and Forever, 12.1). Stock use: `Blizzard_Gamepad/UI/Reticle/GamepadReticle.xml` on PTR and Forever.

VERIFIED means the generated API documentation of the client, or the clean-room answer that the line names. INFERRED lines wait for clean-room request 499.

## What it must do

- [ ] The setters keep the percent, the offsets, the feather and the direction for their getters. The defaults are percent 0, start 0, end 1, feather 0, not reversed.
- [ ] Each setter, `SetVisualRadialProgressBarMode` and the XML element `<RadialProgressBar>` turn the radial drawing on (INFERRED). `ClearRadialProgressBar` turns it off, draws the whole texture and restores the defaults.
- [ ] Offset 0 is at the bottom. The bar fills clockwise, and counterclockwise with `reverse` (VERIFIED). The start offset counts clockwise for both directions (INFERRED).
- [ ] The end offset is the length of the full bar as a part of a turn (INFERRED: the whole circle of the stock reticle has start 0.5 and end 1, its half circles have end 0.5). The drawn part is percent times end offset.
- [ ] The angle is measured in the unit square of the region (INFERRED). The picture does not move or scale; the sector is cut out of it.
- [ ] A `RadialProgress` animation writes the percent from `fromPercent` to `toPercent` with its smooth progress. It writes nothing during the start delay in forward play (VERIFIED, answer 258). The last percent stays after the end.
- [ ] A StatusBar with `Enum.StatusBarRenderMode.Radial` shows its whole fill texture and gives its value as the percent (VERIFIED, answer 448). `GetRenderMode` gives the number of the mode, 0 by default. The linear mode draws the whole texture again (INFERRED).
- [ ] A screen without a radial bar pays one lookup in an empty table for each region.

## Known gap

- The feather is kept but not drawn. No stock file of the three clients sets it.

## Tests

- `crates/sim-gui/src/iced_app/quad_builders_radial_tests.rs`: angles, clear, animation, status bar.
- `src/loader/tests/wow_api_globals/frames_and_attributes.rs`: defaults, round trip and XML.
