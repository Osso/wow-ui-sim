# Texture Atlas System

Texture handling spans three interconnected layers: file I/O and caching (TextureManager), atlas name resolution and nine-slice detection (Atlas system), and GPU quad batching (rendering). The system supports BLP, PNG, WebP, and TGA formats, with WebP as the preferred local cache format.

## TextureManager (`src/texture.rs`)

See [TextureManager storage](../../texture-atlas-system.md#structure) for decoded data and cache fields; the [source-cache system](texture-source-resolution-cache.md) owns shared resolution, directory indexing and CPU-negative freshness.

**Path resolution priority**: see the [CASC loading contract](../../specs/casc-loading.md#texture-resolution).

**Path normalization**: backslashes to forward slashes, extension stripped. `Interface\Buttons\UI-Panel-Button-Up.blp` → `Interface/Buttons/UI-Panel-Button-Up`. CASC lookup retries with several extensions (`blp`, `tga`, `ttf`, `otf`).

**Formats**: BLP via `image_blp` crate; the `casc` feature gates the CASC tier (default-on). Set `WOW_SIM_CASC=0` to disable.

## Atlas Lookup (`crates/sim-frames/src/atlas.rs`)

The atlas database is a compiled perfect hash map (`phf_map!`) with ~50K entries built from WoW CSV exports at compile time.

```rust
pub struct AtlasInfo {
    pub file: &'static str,     // backing texture path
    pub width: f32, pub height: f32,
    pub raw_size: (u32, u32),
    pub left_tex_coord: f32, pub right_tex_coord: f32,
    pub top_tex_coord: f32, pub bottom_tex_coord: f32,
    pub tiles_horizontally: bool, pub tiles_vertically: bool,
}
```

`get_atlas_info(name)` finds element names only; see [atlas lookup](../../texture-atlas-system.md#atlas-lookup-srcatlasrs).

## Nine-Slice Atlas Kits

Auto-detected by probing `{kit}-nineslice-cornertopleft`. If found, `get_nine_slice_atlas_info()` assembles 8 required pieces + optional center:

- Corners: `{kit}-nineslice-corner{topleft,topright,bottomleft,bottomright}`
- Edges: `_{kit}-nineslice-edge{top,bottom}`, `!{kit}-nineslice-edge{left,right}` (note prefix variations)
- Center: `{kit}-nineslice-center` (optional)

`SetAtlas()` prefers nine-slice kits over a single atlas. Kit names stored in `frame.nine_slice_atlas` trigger `emit_nine_slice_atlas()` rendering (4 corners + tiled top/bottom edges + tiled left/right edges + optional center fill).

## Texture Coordinate System

WoW uses 8 UV values: `(tlx, tly, blx, bly, trx, try, brx, bry)`. Internally stored as `Option<(left, right, top, bottom)>` (packed form).

**SetTexCoord**: coordinates are stored relative to the atlas sub-region. `Frame::file_tex_coords` maps them for masks and lines; other textures draw the sub-region as a crop:
```
result_left = atlas_left + user_left * (atlas_right - atlas_left)
```

## Rotated tiled edge prefix — 2026-10-15

Updated bounded source136 model proof: [owning contract](../../specs/rotated-tiled-edge-prefix.md), [central receipt](../../baselines/README.md#verified-scoped-receipts--2026-10-15). This does not cover the unbuilt current import change or native/cross-profile/full-parent acceptance.

`5ae7fb14e` changes partial rotated horizontal edge tiles in `src/iced_app/tiling.rs` to show the prefix of a complete rotated tile. Complete tiles keep reversed-V orientation: eight source red texels then eight blue produce blue then red. A 40-pixel row therefore ends with eight blue pixels after two complete 16-pixel tiles, not a red suffix.

The [owning contract](../../specs/rotated-tiled-edge-prefix.md) records exact-source CPU RED/GREEN. Historical pre-fix GPU reproduction showed a red tail against a blue reference. The [combined feedback GPU receipt](../../rendering-pipeline.md#combined-feedback-gpu-receipt--2026-10-15) now records blue tail and blue reference, with complete blue-then-red orientation preserved, at sealed source head `623294944`. Independent saved-capture verification PASS; this does not prove filtering/atlas-bleed correctness, native parity or full-test GREEN. Existing startup errors remain. The linked receipt owns the evidence epoch and separate Slider/colour observations.

## SetAtlas Lua API

`SetAtlas` resolves names or supported numeric element IDs, applies texture/UV/tiling metadata through `apply_atlas()`, and optionally applies atlas dimensions. Unknown names retain the requested name while clearing texture/UV state.

The explicit [application-result policy](../../specs/texture-atlas-application-result.md) returns exactly one boolean: true for resolved/applied atlases, false for accepted inactive inputs. Source `5bd208dba` has bounded Retail GREEN; exact tests/check/startup receipts and remaining profile gates belong to the linked spec. Unchanged cached TextureKit consumers use this result for `SetShown`. Native return parity remains unresolved; the spec owns conflicting evidence and proof boundaries.

`SetAtlas("")` is a clear operation. This matters because ElvUI's `StripTextures()` calls `SetTexture(E.ClearTexture)` followed by `SetAtlas("")`; the generated atlas database contains an accidental empty-name entry pointing at a casting-bar flipbook, but the Lua API must treat the empty atlas name as clearing texture/atlas state rather than resolving that entry.

**Button texture propagation and visibility**: only children of `Button` or `CheckButton` with recognized state-slot keys (`NormalTexture`, `PushedTexture`, `HighlightTexture`, `DisabledTexture`, `CheckedTexture`, `DisabledCheckedTexture`) synchronize atlas and visibility with the parent button state. Custom keys and children of other widget types retain their own visibility and render independently. This prevents atlas assignment from exposing explicitly XML-hidden animation textures.

When a recognized button texture child is cleared with `SetAtlas("")`, the corresponding parent button slot is cleared too. Without that propagation, stripped Normal/Pushed/Highlight children can leave stale parent button texture fields behind for the render path.

The cached vendor `GradualAnimatedStatusBar` template provides the bounded regression case: its gain-flare and level-up textures begin XML-hidden, `SetAnimationTextures()` assigns their atlases without showing them, and the animation lifecycle owns their temporary visibility. Targeted simulator tests pass; GUI XP/reputation startup proof and final checks remain pending. This is not native-client conformance evidence.

## Deferred Texture Loading

Quad batch uses `push_textured_path()` with deferred loading: quads store a path reference; during `WowUiPrimitive::prepare()`, paths are resolved to GPU atlas bindings. Ordinary RGBA uploads use the five size tiers; eligible compressed assets may use the separate BC1 or BC3 atlas. Mask requests use the same lookup, so a BC-backed mask receives a valid compressed-atlas binding and UV remap instead of being discarded as unresolved.

The live renderer keeps its GPU atlas in the pipeline across frames. For related headless before/after images, `render_batches_to_images(&[&QuadBatch], ...)` preloads the union of all requests and renders through one persistent atlas context. Separate `render_to_image()` calls repack slots independently; with bilinear filtering, atlas-edge samples can differ even when an unchanged quad's geometry is identical.

## Sources

- [Rotated tiled edge prefix](../../specs/rotated-tiled-edge-prefix.md) — partial-tail contract and bounded evidence

- [texture-atlas-system.md](../../texture-atlas-system.md) — TextureManager, AtlasInfo, nine-slice kits, tex coord remapping, StatusBar fill
- [atlas.rs](../../../crates/sim-frames/src/lua_api/frame/methods/widgets/texture/atlas.rs) — `SetAtlas("")` clear semantics and recognized Button/CheckButton slot propagation
- [texture atlas visibility](../../specs/texture-atlas-visibility.md) — behavior contract and targeted proof

## See Also

- [[rendering-pipeline]] — GPU atlas tiers, QuadBatch, nine-slice and tiling rendering
- [[widget-system]] — Frame fields: texture, atlas, tex_coords, nine_slice_atlas
- [Texture atlas visibility](../../specs/texture-atlas-visibility.md) — XML-hidden animation-texture regression
