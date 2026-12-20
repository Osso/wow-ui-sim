# Texture scalar alpha

`Texture:GetAlpha` reports scalar alpha, not effective opacity or the alpha at either gradient endpoint.

## What it must do

- [x] **VERIFIED (clean-room 2026-12-20 item 23, Retail 70688 and Wowforever 70707):** An explicit uniform vertex alpha and `SetAlpha` write the same native scalar. In uniform mode, `GetAlpha` reports the most recent write from either setter. A gradient stores the two endpoint alpha values separately and `GetAlpha` reports full alpha in gradient mode.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `src/lua_api/frame/methods/core_state/alpha.rs`: ordinary scalar write and readback.
- `src/lua_api/frame/methods/widgets/texture/color.rs`: explicit uniform vertex alpha write.

## Tests asserting this spec

- `tests/texture_alpha.rs`: alternating scalar writes, and gradient endpoints with a full scalar result.

## Known gaps (current cycle)

- [ ] Exact native byte conversion for arbitrary alpha values is not established here.

## Out of scope

- Changes to render blending or to transitions out of gradient mode.
