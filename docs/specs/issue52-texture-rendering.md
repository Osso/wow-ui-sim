# Issue #52 texture rendering compatibility

This change fixes texture colours, gradients and slice rendering in the renderer, and accepts evidenced gamepad button scripts. See the [rendering pipeline](../rendering-pipeline.md) for the broader renderer contract.

## What it must do

- [x] Follow the exact RGB and image-tint contract in [shader colour output](shader-colour-roundtrip.md).
- [x] `SetGradient` multiplies the image RGB and replaces the vertex tint. Vertical min is bottom/max is top; horizontal min is left/max is right. [Texture gradient alpha](texture-scalar-alpha.md) has a separate contract.
- [x] `SetTextureSliceMargins(left, top, right, bottom)` uses fixed pixel-size corners. Slice mode 0 stretches sides and centre; mode 1 tiles them. `ClearTextureSlice` restores single-quad rendering.
- [x] VERIFIED (Retail 70688, Forever 70707): `SetTexCoord` with four or eight arguments changes UVs only. Slice margins and mode stay, in either call order.
- [x] INFERRED: the slice grid covers the whole texture or atlas entry and maps through the UV quad, so margins keep their screen size and a mirrored or partial range mirrors or crops the source.
- [x] VERIFIED: a coordinate outside -10000..10000 raises `TexCoord out of range`. The simulator leaves the UVs unchanged.
- [ ] VERIFIED (clean-room item 74): NaN and both infinities raise the same error. An argument that is not a number reads as 0. UNKNOWN: the result for zero to three arguments; the model ignores the call.
- [ ] VERIFIED: a successful `SetAtlas` replaces slice state with the atlas metadata, which the renderer uses. The slice getters return only values that the caller set or cleared after it; UNKNOWN: whether they return the atlas metadata natively. VERIFIED on Forever only: `SetAtlas(nil)` keeps slice state; Retail follows it (INFERRED).
- [x] VERIFIED: `SetRotation(radians[, point])` turns the drawn vertices counter-clockwise about the normalized `point` (default 0.5, 0.5; y up). UVs, `GetRect` and `GetSize` stay. The shape is not cut at the original rect.
- [x] INFERRED: masks and clipping parents cut the rotated shape.
- [x] INFERRED: `SetRotation` turns the image and the cut area of a MaskTexture as it turns a texture. Stock `EncounterTimelineTrackView.lua` turns its line break masks this way.
- [x] The XML attribute `rotation` of a texture, a mask or a button state texture is in degrees and sets the same rotation; a template passes it on. INFERRED from the stock values 45, 90 and 180, also the direction.
- [ ] INFERRED: `RotateTextures(radians, x, y)` uses x and y as the pivot of each texture. No test covers this rule.
- [ ] Profiles: the slicing, rotation and wrap rules in this list are VERIFIED on Retail 70688 and Forever 70707 and INFERRED elsewhere, with one exception. `SetTexture(path, true, true)` selects REPEAT and leaves the tile flags alone: also VERIFIED on PTR 12.1.7 and Mists 5.5.4 (clean-room item 66d); INFERRED on Era, Anniversary and Wrath.
- [x] VERIFIED: `SetTexture(asset, wrapH, wrapV)` accepts CLAMP, REPEAT, CLAMPTOBLACK, CLAMPTOBLACKADDITIVE, CLAMPTOWHITE and MIRROR. Nil and `false` select CLAMP, `true` selects REPEAT. The arguments do not change `GetHorizTile` or `GetVertTile`. `SetTexture(nil)` keeps the modes.
- [x] VERIFIED: `SetAtlas` keeps the current wrap modes, except for given modes and axes that the atlas tiles.
- [ ] `SetAtlas(nil)` removes the file, its file ID and the solid colour (VERIFIED Retail, answer 456; INFERRED the other clients).
- [x] INFERRED: outside 0..1, REPEAT tiles, MIRROR tiles with every second repeat reversed, and the other modes hold the edge pixel. A texture never shows pixels of another image.
- [x] `SetTextureSliceMode` values follow `UITextureSliceMode`: Stretched is 0, Tiled is 1. The default is Stretched.
- [x] `OnGamePadButtonDown` and `OnGamePadButtonUp` register on Frame and Button for profiles whose pinned UI.xsd declares them. Registration does not create a gamepad input source.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)
- [Shader colour output](shader-colour-roundtrip.md)

## Implementation inventory

- `crates/sim-gui/src/render/shader/quad.wgsl` — applies UI display RGB and image tint in the sRGB-target path, including unorm glyph samples.
- `crates/sim-gui/src/render/shader/pipeline.rs` — selects color transfer from the output texture format.
- `crates/sim-gui/src/render/headless_colour_tests.rs` — checks production GPU byte readback.
- `src/iced_app/quad_builders_textures.rs` — applies image gradients and emits manual nine-slice quads.
- `crates/sim-base/src/widget/frame.rs`, `crates/sim-base/src/widget/frame_defaults.rs` — store image dimensions for enabled file-texture slicing.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/texture/atlas.rs`, `coords.rs`, `color.rs` — source-dimension cache and slice state.
- `src/lua_api/frame/methods/text_attribute_event/events.rs`, `src/lua_api/script_helpers.rs` — supported gamepad handler registration and name lookup.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/issue89_render_tests.rs` — slicing with full, mirrored and partial texture coordinates.
- `tests/texture_rotation_state.rs` — rect, size and coordinates after `SetRotation`.
- `tests/texture_wrap_modes.rs` — wrap modes after `SetTexture` and `SetAtlas`.
- `tests/texture_slice_state.rs` — slice getters after `SetTexCoord` and `SetAtlas`, and the coordinate range error.
- `src/iced_app/issue52_render_tests.rs` — colour, image-gradient, slice-corner, tiled-edge/centre, changed-source-dimension and clear-slice headless PNG cases.
- `crates/sim-gui/src/render/headless_colour_tests.rs` — solid, image, half-alpha and additive GPU readback.
- `tests/gamepad_buttons.rs` — `SetScript`, `GetScript` and `HasScript` for Frame and Button, plus unsupported object types.
- `tests/texture_methods_port.rs`, `tests/methods_texture/nine_slice.rs` — slice margin order, defaults, modes and clear behavior.

## Known gaps (current cycle)

- [x] Run the new and updated tests on Retail and Forever, including the extra slice cases and glyph RGB/alpha readback.
- [x] Complete the requested profile, integration-baseline and manifest checks; the failure-name deltas match master.

## Out of scope

- No invented gamepad input dispatch. No simulator button-event source is established.
- INFERRED: pinned docs do not define behavior for invalid/negative margins or a source/destination with no positive center. The simulator leaves these cases on the normal texture-rendering path; native behavior remains a decomp question.
- VERIFIED (clean-room answer 450): with an atlas, `SetTexCoord` and `GetTexCoord` use coordinates relative to the atlas entry. The client stores file coordinates as 32-bit floats, so for some entry sizes a 1 returns as 0.99999994. The simulator stores the relative values and returns them exactly.
- VERIFIED (answer 450): `SetAtlas` keeps the relative coordinates, also for the same atlas; any `resetTexCoords` but nil and false resets them. `SetTexture` and `SetAtlas(nil)` keep them too. The own mask of a texture comes from `SetMask(file)` or the XML attribute `mask`; masks of `AddMaskTexture` and `<MaskedTextures>` are not own masks. With an own mask `SetTexCoord` raises `<object>:SetTextCoord(): Cannot set tex coords when texture has mask.` before it reads its arguments (VERIFIED, answer 453; an unnamed object shows `Texture`: INFERRED). No other setter and no XML `<TexCoords>` raises it. `SetMask` with a file that does not resolve removes the own mask; nil and no argument raise `Usage: self:SetMask(file)`. Era, Anniversary and Wrath: ASSUMPTION as Mists. The attribute `mask` on button, slider and status bar slot elements is not read; no vendor XML has it. The own mask is no object: `GetNumMaskTextures`, `GetMaskTexture`, `GetRegions` and `GetNumRegions` do not show it (`SetMask`: VERIFIED on Retail, Forever and Mists, answer 456). In the simulator a hidden `MaskTexture` of the same parent draws it. An atlas, `SetAtlas(nil)` or a file replaces the solid colour of `SetColorTexture`, and the vertex colour stays (VERIFIED on Retail, INFERRED on Forever and Mists, answer 456). `SetColorTexture` keeps the relative coordinates and the wrap modes. The filter argument, the CLAMPTO border colours and XML wrap modes are in [texture filter and wrap modes](texture-filter-wrap-modes.md).
- `SetRotation` on a FontString does not change pixels. The animation `Rotation` draws ([animation transforms](animation-transforms.md)).
- UNKNOWN: native edge sampling of sliced textures. Invalid slice modes and status-bar fills combined with manual slicing remain unmodeled. Atlas metadata uses its logical entry dimensions; native parity for uncommon atlas/margin combinations and UI-scale behavior is unverified.
- No vendor changes or performance-driven changes to Blizzard Lua.

## Pinned evidence

VERIFIED: pinned Retail and Forever `Blizzard_APIDocumentationGenerated/SimpleTextureBaseAPIDocumentation.lua:622-644` describes margin order as left, top, right, bottom in pixels, and describes stretched/tiled sides and centre. `UITextureConstantsDocumentation.lua:13-14` gives values 0 and 1. `Blizzard_SharedXML/UI.xsd:677-688` declares the XML fields. Exact RGB and image sampling behavior is specified in [shader colour output](shader-colour-roundtrip.md).

VERIFIED: pinned Retail/Forever `Blizzard_SharedXML/UI.xsd:444-446` declares both gamepad handlers; PTR, Mists, Era and Anniversary pins also declare them, while the cached Wrath pin does not. Retail `Blizzard_FrameXML/Shared/CinematicFrame.xml:88` binds the down handler on a Frame; Retail `Blizzard_SharedXML/CustomBindingButtonTemplate.xml:20-21` binds both on a Button; Forever `Blizzard_Kiosk/BlizzCon2026/ColdSwap.lua:66,69-70` sets both on a `CreateFrame("Frame")`, and `Blizzard_Gamepad/UI/CinematicMovie.lua:32-42` sets both on a button. These consumer types ground registration. `FrameScriptDocumentation.lua` has no gamepad-handler entry in the pinned Forever file. VERIFIED: no simulator event producer for gamepad buttons exists in `src/`; `crates/sim-frames/src/lua_api/frame/methods/misc/gamepad.rs` only stores per-frame enable flags, so registration only is implemented.
