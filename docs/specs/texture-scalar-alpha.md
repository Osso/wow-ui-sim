# Texture scalar alpha

`Texture:GetAlpha` reports scalar alpha, not effective opacity or the alpha at either gradient endpoint.

## What it must do

**Native evidence: VERIFIED (clean-room 2026-12-20 item 23, Retail 70688 and Wowforever 70707).**
Applicability to PTR, Mists, Wrath, Era, and Anniversary is **INFERRED**.

- [x] `SetAlpha` and explicit vertex alpha narrow to float32, clamp to `[0,1]`, multiply by `255.0f`, add `0.5f`, then truncate to a byte. NaN and negative overflow yield 0; positive overflow yields 255. `GetAlpha` multiplies the byte by the float32 with bits `0x3b808081` before widening to a Lua number.
- [x] `SetGradient` rejects endpoint channels outside the finite float32 range, including NaN and infinity. Gradient mode stores endpoint alpha separately and reports scalar alpha 1. `SetAlpha` changes no texture color state in gradient mode. When `SetVertexColor` leaves gradient mode, it uses byte 255 if alpha is omitted.
- [x] The alpha at each gradient render vertex endpoint is `floor(endpointByte * parentEffectiveByte / 255)`. Use parent byte 255 if the texture ignores parent alpha.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `src/lua_api/frame/methods/core_state/alpha.rs`: ordinary scalar write and readback.
- `src/lua_api/frame/methods/widgets/texture/{color,rotation_mask}.rs`: vertex color and gradient modes.
- `crates/sim-widget/src/widget/frame_types.rs`: float32/byte conversion.
- `crates/sim-gui/src/iced_app/quad_builders_textures.rs`: parent alpha and gradient vertices.

## Tests asserting this spec

- `tests/texture_alpha.rs`: numeric conversion, mode transitions, endpoint validation and rejection atomicity.
- `crates/sim-gui/src/iced_app/quad_builders_textures.rs`: endpoint vertex alpha for solid and image textures, with and without inherited opacity.

## Known gaps (current cycle)

- **UNKNOWN** natively: `SetVertexColor(r, g, b)` with omitted alpha outside gradient mode. The simulator preserves the prior scalar alpha in this case.
- **UNKNOWN** natively: whether `SetGradient` writes the underlying uniform alpha. The simulator preserves it, and gradient rendering does not use it.

## Out of scope

- Shader alpha, RGB conversion, and color writes through unverified APIs.
