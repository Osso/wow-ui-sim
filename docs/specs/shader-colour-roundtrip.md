# Shader colour output

WoW UI RGB values are display bytes from the texture to the screen, and blending works on these values. See the [rendering pipeline](../rendering-pipeline.md).

## What it must do

- [x] Map opaque UI RGB input `0.5` to byte 128.
- [x] Map `(0.235, 0.14, 0.08)` to `(60, 36, 20)` for solid colours and vertex tints.
- [x] Preserve opaque image bytes through white modulation and apply image tint once, without double-encoding.
- [ ] Treat colored glyph RGB bytes as display values while preserving sampled glyph alpha coverage.
- [ ] Blend alpha and additive quads on display values: white with alpha 0.15 over black shows byte 38, not 108.
- [ ] Filter textures on display values: a 50% mix of black and white shows byte 128.
- [ ] Use the same formats in the window and in the headless renderer: atlas textures and targets are unorm without an sRGB transfer.

Evidence (VERIFIED by pixel measurement): the client picture "Edit Mode 11000.png" of warcraft.wiki.gg (patch 11.0, 2024-07-28) has an empty selection box with the texture `editmode-highlight-backgroundtile`, one colour (150, 224, 255) with alpha 128. Below the lower edge the world shows (61.5, 64.9, 109.0), and above it the box shows (105.9, 144.8, 182.6). Blending on display values gives (105.9, 144.8, 182.3); blending in linear light gives (116.6, 169.7, 200.1).

## How it works

- [Issue #52 rendering contract](issue52-texture-rendering.md)
- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-gui/src/render/shader/quad.wgsl` — modulates display RGB and rounds it to bytes; no transfer conversion.
- `crates/sim-gui/src/render/shader/atlas.rs`, `atlas_bc.rs` — unorm atlas formats.
- `crates/sim-gui/Cargo.toml` — the iced feature `web-colors` selects a surface without sRGB transfer.
- `crates/sim-gui/src/render/headless_colour_tests.rs` — production shader pixel readback.
- `src/iced_app/issue52_render_tests.rs` — Lua texture state through headless PNG rendering.

## Tests asserting this spec

- `src/iced_app/issue52_render_tests.rs::issue52_headless_colour_bytes_match_lua_inputs_and_image_tints`
- `crates/sim-gui/src/render/headless_colour_tests.rs::colour_readback_uses_display_byte_rgb_values` (opt-in GPU readback for solid, image, glyph, alpha and additive output)

## Known gaps (current cycle)

- [ ] The colour tests did not run after the change to display-value blending.

UNVERIFIED: native rounding for a white image texel multiplied by a `0.5` vertex tint is not measured. The test allows `(127, 128)` for that case; issue #52's exact `128` observation applies to `SetColorTexture`.

## Out of scope

- No claim that every WoW blend mode, or HDR target matches the game client.
- No vendor changes or performance-driven changes to Blizzard Lua.
