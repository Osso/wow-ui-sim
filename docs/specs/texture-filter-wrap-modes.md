# Texture filter and wrap modes

`SetTexture`, `SetAtlas`, `SetMask` regions and XML textures choose how a file is sampled. The rules below are VERIFIED for Mists and Retail and INFERRED for the other client profiles, unless a line says otherwise.

## What it must do

The tests of this spec were written without a build and have not run, so no item is checked.

### Arguments

- [ ] Filter names are `NEAREST`, `LINEAR` and `TRILINEAR` in any case. Another value selects `LINEAR` without an error.
- [ ] Wrap names are `CLAMP`, `REPEAT`, `CLAMPTOBLACK`, `CLAMPTOBLACKADDITIVE`, `CLAMPTOWHITE` and `MIRROR`. `true` selects `REPEAT`, `false` and unknown names select `CLAMP`.
- [ ] `SetTexture` requests `CLAMP`, `CLAMP`, `LINEAR` for absent arguments.
- [ ] For the same file and wrap modes, `SetTexture` keeps the stored filter. A region that shows an atlas member or a colour takes the new filter (INFERRED).
- [ ] `SetTexture(nil)` keeps the wrap modes and the filter.
- [ ] `SetAtlas` keeps the stored wrap mode of an absent argument and requests `LINEAR`. An atlas that tiles selects `REPEAT` on that axis, and that mode stays. For the same atlas and wrap modes it keeps the filter (INFERRED).
- [ ] `SetAtlas` with an unresolved name changes nothing.

### XML

- [ ] Precedence on one axis: `TexCoords` outside 0..1 (`REPEAT`), then `hWrapMode`/`vWrapMode`, then `horizTile`/`vertTile`, then `CLAMP`.
- [ ] `horizTile`/`vertTile` tile only an axis whose wrap mode is `REPEAT`. With another stated mode, `GetHorizTile`/`GetVertTile` return `false` (INFERRED).
- [ ] XML has no `filterMode`.

### Rendering

- [ ] A `CLAMP` + `LINEAR` quad has no sampling flag, and its vertices do not change.
- [ ] `NEAREST` draws the colour of the texel that holds the sample point.
- [ ] A smaller picture draws one mip level, the nearest, with `LINEAR`, and a mix of two levels with `TRILINEAR` (request VERIFIED, meaning in Direct3D INFERRED).
- [ ] `CLAMPTOBLACK` draws (0,0,0,1), `CLAMPTOBLACKADDITIVE` (0,0,0,0) and `CLAMPTOWHITE` white outside the file.

## Implementation inventory

- `src/widget/texture_filter.rs`: filter names.
- `src/lua_api/frame/methods/widgets/texture/atlas.rs`: arguments and stored state.
- `crates/sim-xml/src/types_elements.rs`, `src/loader/xml_texture.rs`: XML wrap modes.
- `crates/sim-gui/src/iced_app/quad_builders_clipping.rs`: split at wrapped UVs.
- `crates/sim-gui/src/iced_app/quad_builders_sampling.rs`: sampling flags and distance to the file edge.
- `src/render/shader/primitive.rs`, `src/render/shader/quad.wgsl`: atlas inset and sampling.

## Tests asserting this spec

- `tests/texture_filter_modes.rs`
- `tests/texture_wrap_modes.rs`
- `tests/texture_xml_wrap_modes.rs`
- `tests/methods_texture.rs` (`test_set_atlas_unknown`)
- `crates/sim-gui/src/iced_app/quad_builders_sampling.rs`
- `src/render/headless_sampler_tests.rs`
- `src/render/headless_bc_mip_tests.rs`
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs` (`reversed_tex_coords_with_a_border_mirror_the_file`)

## Known gaps

- [ ] Mists extends the edge texels of a `CLAMP` mask outside the mask rect; the simulator cuts the masked region at the rect. `CLAMPTOBLACK` and `CLAMPTOWHITE` masks are cut too. See [Mists candidates](#mists-mask-candidates).
- [ ] Masks do not apply their filter: they draw `LINEAR`. Retail mask shader constants and the Retail mask channel are UNKNOWN.
- [ ] Nine-slice kit textures do not apply the sampling state.
- [ ] A crop or atlas member does not sample its neighbour texels outside 0..1.
- [ ] One quad takes one border colour: `hWrapMode` first (INFERRED).
- [ ] Filtering is in linear light: a 50% blend of black and white shows byte 188.
- [ ] A file with one level gets levels made by the simulator, where the client draws level 0 with `LINEAR` and `TRILINEAR`. Glyph textures have one level. See [mip levels](bc-mip-levels.md).
- [ ] `NEAREST` draws level 0 of a smaller picture, the client the nearest level.
- [ ] Button state slots draw from the parent's `normal_texture`/`pushed_texture`, without wrap modes or filter.
- [ ] Lua `CreateTexture(..., template)` applies no template wrap modes.
- [ ] No getter reports the wrap modes or the filter.

### Mists mask candidates

Masks of Mists vendor XML without `CLAMPTOBLACKADDITIVE` that are smaller than a texture they mask. The alpha of their edge texels is UNKNOWN: no extracted mask file was available. The sizes are VERIFIED from XML and atlas data; the effect of anchors and scale is INFERRED.

| Mask | Size | Masked texture |
|---|---|---|
| `UI-HUD-Nameplates-Aggro-Mask` (`Blizzard_NamePlates.xml`) | height 32 | `UI-HUD-Nameplates-Aggro-Flare`, height 60 |
| `shop-loading-sign-mask` (`Blizzard_CatalogShop_Elements.xml`) | 512x512 | `shop-loading-sign-glow`, 649x744 |
