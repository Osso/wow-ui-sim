# Minimap icon scale

`Minimap:SetIconScale(scale)` on Retail, PTR and Forever. **VERIFIED:** only these three clients document it (`MinimapFrameAPIDocumentation.lua`).

## What it must do

- [ ] One number is required. A missing or non-numeric argument raises the usage error. The error text is **INFERRED**.
- [ ] A numeric string is accepted. **VERIFIED** on Forever, **INFERRED** on Retail and PTR.
- [ ] NaN, infinity and a magnitude above `FLT_MAX` raise the usage error and keep the stored value.
- [ ] No clamp. The default is 1.
- [ ] There is no `Minimap:GetIconScale`. The vendor `GetIconScale` methods are Lua mixin methods.
- [ ] `SetToDefaults` restores 1 (**INFERRED**).

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/map_frames.rs`: setter.
- `crates/sim-base/src/widget/frame.rs`: `minimap_icon_scale`.

## Tests asserting this spec

- `tests/minimap_icon_scale.rs`

## Out of scope

- Drawing: the simulator draws the minimap placeholder and mask, and no minimap icons. The value changes nothing on screen.
- Secret-value arguments.
