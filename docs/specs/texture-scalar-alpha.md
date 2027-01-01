# Texture scalar alpha

`Texture:GetAlpha` reports scalar alpha, not effective opacity or the alpha at either gradient endpoint.

## What it must do

**Native evidence: VERIFIED (clean-room 2026-12-20 item 23 and item 23 follow-up 2, Retail 70688 and Wowforever 70707).**
Applicability to PTR, Mists, Wrath, Era, and Anniversary is **INFERRED**.

- [x] `SetAlpha` and explicit vertex alpha narrow to float32, clamp to `[0,1]`, multiply by `255.0f`, add `0.5f`, then truncate to a byte. NaN and negative overflow yield 0; positive overflow yields 255. `GetAlpha` multiplies the byte by the float32 with bits `0x3b808081` before widening to a Lua number.
- [x] **VERIFIED (item 49(e)):** The fourth return of `GetVertexColor` decodes the shared scalar byte at `Texture+0x174`, even after a plain `SetAlpha` with no vertex-color call. The getter replaces the staged high byte of `Texture+0x148` at Retail `0x1407bce5c/65/6c` and Forever `0x140882fbc/c5/cc`. See [profile decoders](vertex-color-animation.md#native-addresses-item-48).
- [x] `SetGradient` rejects endpoint channels outside the finite float32 range, including NaN and infinity. Enabling gradient mode keeps the stored uniform alpha. In gradient mode the endpoint alpha is separate, `GetAlpha` returns 1, and `SetAlpha` changes no texture color state.
- [ ] `SetGradient` replaces the vertex color: `GetVertexColor` returns 1, 1, 1, 1. INFERRED from the client run of wowless `uiobjects.lua`.
- [x] `SetVertexColor` with omitted alpha keeps the existing uniform alpha outside gradient mode. If it leaves gradient mode with omitted alpha, it writes byte 255. Explicit vertex alpha writes the supplied uniform alpha in both modes.
- [x] The alpha at each gradient render vertex endpoint is `floor(endpointByte * parentEffectiveByte / 255)`. Use parent byte 255 if the texture ignores parent alpha.
- [x] A visible gradient can enter an existing GUI strata batch even when its stored uniform alpha is zero.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `src/lua_api/frame/methods/core_state/alpha.rs`: ordinary scalar write and readback.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/texture/{color,rotation_mask}.rs`: vertex color and gradient modes.
- `crates/sim-widget/src/widget/frame_types.rs`: float32/byte conversion.
- `crates/sim-gui/src/iced_app/quad_builders_textures.rs`: parent alpha and gradient vertices.
- `crates/sim-gui/src/iced_app/{strata_emit.rs,render/rebuild.rs}`: shared alpha rule for render-list culling and GUI strata invalidation.

## Tests asserting this spec

- `tests/texture_alpha.rs`: numeric conversion, mode transitions, endpoint validation and rejection atomicity.
- `crates/sim-gui/src/iced_app/quad_builders_textures.rs`: endpoint vertex alpha for solid and image textures, with and without inherited opacity.
- `crates/sim-gui/src/iced_app/render_tests.rs`: live GUI rebuild after applying a gradient to a texture with zero uniform alpha.

## Known gaps (current cycle)

- [ ] **VERIFIED** natively: the `SetGradient` disable path writes byte 255. The simulator has no separate `SetGradient` disable path.

## Out of scope

- Shader alpha, RGB conversion, and color writes through unverified APIs.
