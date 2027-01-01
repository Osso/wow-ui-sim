# Names of slot textures

A button or slider slot makes its texture before the XML name is known. `GetName` must still give that name.

## What it must do

- [ ] `GetName()` of a Normal, Pushed, Disabled, Highlight, Checked or DisabledChecked texture with a name in XML gives the expanded name (clean room answer 57-64 c).
- [ ] The same holds for the ThumbTexture of a Slider and the textures of a ColorSelect.
- [ ] A slot texture that Lua makes, or that has no name in XML, has no name.
- [ ] When two templates of a chain name one slot, the most derived name counts. INFERRED from the order in which the names are published.
- [ ] An existing global and an existing entry of the names index keep the name. The texture has its own name also then (INFERRED in answer 57-64 c).

BarTexture and ButtonText regions are created with their name. The model has no region object for the textures of a Cooldown.

## Implementation inventory

- `src/lua_api/frame/methods/button_anchor_hierarchy/shared.rs` — `name_slot_region`, used by both creation paths.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs` — slots of a template chain.
- `src/loader/button.rs`, `src/loader/xml_frame_extras.rs` — slots of a frame in an XML file.
- `crates/sim-base/src/widget/registry/mod.rs` — `set_name` keeps an existing entry.

## Tests asserting this spec

- `tests/slot_texture_names.rs`
