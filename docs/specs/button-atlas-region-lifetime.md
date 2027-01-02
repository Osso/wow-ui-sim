# Button atlas region lifetime

Button atlas setters create their texture region independently of atlas-pixel availability. VERIFIED for Retail, INFERRED for PTR, Forever and Mists (clean-room answer 453, part C3). The active implementation is `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/textures.rs`.

## What it must do

- [ ] A string passed to a button atlas setter creates and publishes that slot's Texture before atlas lookup. Missing atlas data must not leave the slot nil.
- [x] Original PTR 70493 LegacyMicroButton `SetNormal` can set its highlight region's alpha even when its atlas pixels are unavailable.
- [ ] `Set{Normal,Pushed,Highlight,Disabled}Atlas` keep the size, the points and the relative coordinates of the slot texture and set its layer again: ARTWORK 0, or HIGHLIGHT 0. On Normal, Pushed and Disabled the same atlas again changes nothing. A new texture has identity coordinates and all points of the button. VERIFIED for Retail, PTR, Forever and Mists (answer 453, part C). An unknown name keeps the image: VERIFIED for Retail, INFERRED for the other three.
- [ ] A button state setter with a file name, a file ID or an atlas name keeps the texture object and its relative coordinates. `nil` keeps the object and clears the image, or makes an empty texture (answer 449, 7B.5 and 7B.7; the slots other than NormalTexture: INFERRED). After a file name `GetTexture` reads the same value as after `Texture:SetTexture` (INFERRED).
- [ ] The `parentKey` of a state texture or a layer texture is a plain Lua field. A key with the name of another slot never moves a texture into that slot, in any order of the elements, and an assignment, `SetParentKey` or `ClearParentKey` leaves the slots (answer 449, 6.6 VERIFIED for a status bar on Retail; 7C.2 INFERRED for a button). The same when the slot is empty: the getters give `nil`, a setter makes a new texture, and the layer texture keeps its own image, shown state and drawing.
- [ ] `desaturated` on a state texture or a layer texture sets the desaturation, also through `inherits`; `false` overrides an inherited `true` (answer 470, 1.1 and 1.2 VERIFIED for Retail; the button does not reset it: 1.3).
- [ ] `alpha` on a state texture sets the alpha of the texture object, which `GetVertexColor` also returns ([shared alpha](texture-scalar-alpha.md)). A new file or atlas on the same object keeps it (answer 470, 1.2 and 1.3 VERIFIED for Retail, INFERRED for PTR, Forever and Mists).
- [ ] A change of the button state (`SetButtonState`, `Enable`, `Disable`, `SetEnabled`) calls Hide on the texture of the old state only if the new state has a texture or is normal, and Show on the texture of the new state. The same state changes nothing (answer 470, 3.1 to 3.4 VERIFIED). A mouse press and its release follow the same rule (INFERRED). The second argument of `SetButtonState` keeps the state during a press (INFERRED from the stock micro buttons) until the enabled value changes (INFERRED).
- [ ] The renderer draws a state texture from its shown flag. Only the highlight texture has a rule of its own: mouse-over or `LockHighlight` on an enabled button.
- [ ] A new texture in the slot Normal, Pushed or Disabled is shown if the replaced one was shown or if the button is in the state of the slot. The setter never changes another slot: a first DisabledTexture on a disabled button is shown beside the NormalTexture until the state changes (answer 479, parts 0 to 2 VERIFIED for Retail, Forever and Mists). A file or an atlas on the present texture keeps its shown state (INFERRED).
- [ ] `nil` in the slot of the present state: an empty slot gets an empty, shown texture, and the next change into that state hides the NormalTexture; a filled slot keeps its shown object without an image, and the NormalTexture does not come back before the state changes (answer 479, parts 4 and 5: VERIFIED for Retail; that `nil` reaches the routine is INFERRED for Forever and Mists).
- [ ] `SetCheckedTexture` and `SetDisabledCheckedTexture` end with the update of both checked textures of the next point; only the present texture object as the argument changes nothing (answer 479, part 3 VERIFIED for Retail, Forever and Mists).
- [ ] A new checked value hides both checked textures and shows one if the button is checked: DisabledCheckedTexture if the button is disabled and has one, else CheckedTexture. The present value changes nothing, so a Hide of Lua stays; `SetEnabled` applies the rule again (answer 470, 3.5 to 3.7 VERIFIED). A click in the window uses the same function.
- [ ] A file or an atlas in `SetHighlightTexture` or `SetHighlightAtlas` sets the texture shown in the HIGHLIGHT layer, removes a gradient and sets the blend mode to the third argument, or to ADD without one (INFERRED for an omitted argument). Alpha, desaturation and vertex color stay. `nil` clears the image and keeps the object, its shown flag and its blend mode (INFERRED). The present texture object as the argument changes only the blend mode (answer 470, part 4: VERIFIED for Retail, INFERRED for PTR, Forever and Mists).
- [ ] A texture that enters a slot gets the layer of the slot, sublevel 0: ARTWORK for Normal, Pushed and Disabled, HIGHLIGHT for Highlight, OVERLAY for Checked and DisabledChecked (answer 470, 1.3 VERIFIED).
- [ ] `hidden="true"` on a state texture has no effect: the button sets the shown state when it takes the texture. A layer texture keeps it (answer 470, 1.3 and 2.2 VERIFIED).
- Era, Anniversary and Wrath: ASSUMPTION as Mists.
- [x] Resolved atlas application, parent-slot fields and visibility behavior remain unchanged (10 atlas regressions and 19 texture tests).

## How it works

- [PTR original-consumer investigation](../wiki/systems/housing-spatial-presence.md#ptr-microbutton-region-lifetime).
- [Atlas architecture](../texture-atlas-system.md).

## Implementation inventory

- `crates/sim-base/src/lua_api/state/button_state.rs` — the state change and the shown flags.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/textures.rs` — create/synchronize region before optional atlas lookup.

## Tests asserting this spec

- `tests/cf2_housing_plot.rs::ptr_original_microbutton_keeps_texture_for_unresolved_atlas` — original PTR template and original Lua method.
- `tests/methods_button_textures.rs` — normal button texture behavior.
- `tests/texture_atlas_regressions.rs` — atlas mutation and button-slot preservation.

## Known gaps (current cycle)

- [x] Execute original-template GREEN on c029ad36c after original SetNormal:504 RED.
- [ ] Complete housing/talent acceptance after the separately owned IsWoWHack dependency.

## Out of scope

Missing atlas catalog acquisition, fabricated atlas names or pixels, and vendor patches are excluded. The behavior is not gated by profile because the regression is in the shared simulator setter.
