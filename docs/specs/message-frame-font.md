# MessageFrame font object

A native `MessageFrame` has a Font object of its own. See the [widget system](../widget-system.md) and the [EditBox font](editbox-text-font.md).

- [x] `GetFontObject()` always returns that Font; `SetFontObject(source)` links `source` as its source and does not replace it. VERIFIED for Retail and Forever (clean-room answer 36), INFERRED for PTR. Other clients keep the assigned object: UNKNOWN.
- [x] `SetFontObject(nil)` raises `Usage: self:SetFontObject(font)`, with the same evidence.
- [ ] A later change of `source` does not reach the frame in the simulator.
- `ScrollingMessageFrame` is not a native MessageFrame on these clients and is excluded.

Source: `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/text/formatting.rs`. Test: `tests/font_api.rs`.
