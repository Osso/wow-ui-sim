# Texture & Atlas System

## Overview

Three interconnected layers:

1. **Loading Layer** (`src/texture.rs`) - File I/O, BLP/PNG/WebP parsing, texture caching
2. **Atlas Resolution** (`crates/sim-frames/src/atlas.rs`) - WoW atlas name lookup, nine-slice kit detection, size fallback logic
3. **Rendering Layer** (`src/iced_app/render.rs`, `src/iced_app/nine_slice.rs`, `src/iced_app/tiling.rs`) - Quad batch generation, GPU submission

---

## Texture Loading (TextureManager)

**File:** `src/texture.rs`

### Structure

`TextureManager` owns ordered addon roots, decoded RGBA/BC data, dimensions and crop caches. `TextureData.pixels` is `Arc<[u8]>` (RGBA8).

The [source-cache system](wiki/systems/texture-source-resolution-cache.md) owns the shared resolver, directory index, CPU-negative freshness and invalidation limits.

### Path Resolution Strategy

The [CASC loading contract](specs/casc-loading.md#texture-resolution) owns source priority and extraction behavior, including the extracted-interface-art path. The [source-cache contract](specs/texture-source-resolution-cache.md) owns repeated lookup and miss freshness.

### Path Normalization

Replace backslashes with forward slashes, remove file extension. Example: `Interface\Buttons\UI-Panel-Button-Up.blp` -> `Interface/Buttons/UI-Panel-Button-Up`.

### File Format Support

- **BLP**: `image_blp` crate (0.24 compat layer, since simulator uses `image` 0.25)
- **PNG/WebP/TGA/JPG**: Standard `image` crate, all converted to RGBA8

---

## Atlas System

### Atlas Data Structure (src/data/atlas.rs, auto-generated)

```rust
pub struct AtlasInfo {
    pub file: &'static str,              // e.g. "Interface\Buttons\UI-Panel-Button-Up"
    pub width: f32,                      // logical size, can have a fraction
    pub height: f32,
    pub raw_size: (u32, u32),            // member rectangle in texels
    pub left_tex_coord: f32,             // UV coordinates (0.0-1.0)
    pub right_tex_coord: f32,
    pub top_tex_coord: f32,
    pub bottom_tex_coord: f32,
    pub tiles_horizontally: bool,
    pub tiles_vertically: bool,
}

pub struct AtlasLookup {
    pub info: &'static AtlasInfo,
    pub is_2x_fallback: bool,            // True if the texels are the high resolution art
    pub logical_size: Option<(u32, u32)>, // Element size, then
}
```

The atlas database is a **perfect hash map** (`phf_map!`) with ~50K entries, compiled at build time from WoW CSV exports.

### Atlas Lookup (crates/sim-frames/src/atlas.rs)

`get_atlas_info(name)` finds element names only, ignoring letter case; the name of an atlas member finds nothing. The table has one entry for each element, and a `hires:<element>` entry where the element has other art for high resolution, which `get_render_atlas_info` can draw at the element size. The member selection is in the [Forever atlas data contract](specs/forever-atlas-data.md#member-selection). The Classic clients still use the Retail table and have a stand-in for the four `-2x` frame names of their `SharedUIPanelTemplates.lua`.

### Nine-Slice Atlas Kits (crates/sim-frames/src/atlas.rs:8-71)

A nine-slice kit is a set of 9 atlas entries for borders: 4 corners + 4 edges + optional center.

**Detection** (lines 37-46): Probes for `{kit}-nineslice-cornertopleft`. If it exists, it's a kit.

**Entry naming convention:**
- Corners: `{kit}-nineslice-cornertopleft`, `cornertopright`, `cornerbottomleft`, `cornerbottomright`
- Edges: `_{kit}-nineslice-edgetop`, `edgebottom`, `!{kit}-nineslice-edgeleft`, `edgeright` (note underscore/exclamation prefixes)
- Center: `{kit}-nineslice-center` (optional)

```rust
pub struct NineSliceAtlasInfo {
    pub corner_tl: NineSlicePiece,
    pub corner_tr: NineSlicePiece,
    pub corner_bl: NineSlicePiece,
    pub corner_br: NineSlicePiece,
    pub edge_top: NineSlicePiece,
    pub edge_bottom: NineSlicePiece,
    pub edge_left: NineSlicePiece,
    pub edge_right: NineSlicePiece,
    pub center: Option<NineSlicePiece>,
}

pub struct NineSlicePiece {
    pub file: &'static str,
    pub left: f32, pub right: f32,
    pub top: f32, pub bottom: f32,
    pub width: f32, pub height: f32,
}
```

---

## Texture Coordinates System

### Eight-Value TexCoord Format

WoW uses 8 texture coordinate values: **tlx, tly, blx, bly, trx, try, brx, bry** (top-left, bottom-left, top-right, bottom-right, each with x,y in UV space 0.0-1.0).

**Rust representation:** `Option<(f32, f32, f32, f32)>` = `(left, right, top, bottom)` (packed, unpacks to 8 values in Lua).

**Code:** `src/lua_api/frame/methods/methods_texture.rs:386-413`

### Texture Coordinate Remapping (lines 425-446)

`Frame::tex_coords` and `tex_coords_quad` hold what `SetTexCoord()` got and `GetTexCoord()` returns: coordinates relative to the atlas sub-region when an atlas is active. The renderer draws the sub-region through its own `@crop:` path, so they need no mapping there. Masks and lines read the whole file and use `Frame::file_tex_coords()`.

**Example:** Atlas coords (0.5, 0.75, 0.2, 0.4), user calls `SetTexCoord(0.0, 0.5, 0.0, 1.0)`:
`GetTexCoord()` returns the given values; `file_tex_coords()` gives `(0.5, 0.625, 0.2, 0.4)`.

---

## SetAtlas Lua API

**Source:** [atlas methods](../crates/sim-frames/src/lua_api/frame/methods/widgets/texture/atlas.rs).

`SetAtlas` validates the atlas argument, resolves names or supported numeric element IDs, clears texture/atlas state for blank names, and applies resolved atlas metadata through `apply_atlas()`. Unknown names change nothing. [Filter and wrap arguments](specs/texture-filter-wrap-modes.md). `useAtlasSize` applies resolved dimensions.

The explicit [application-result policy](specs/texture-atlas-application-result.md) returns exactly one boolean: true for a resolved/applied atlas, false for accepted inactive inputs. Argument errors and mutation behavior remain unchanged. This is simulator compatibility policy, not native return parity; the spec owns conflicting generated-documentation/Wowless evidence, bounded Retail runtime proof and remaining profile gates.

Only recognized Button/CheckButton state-slot children propagate texture/UV state and button-owned visibility. Other children retain independent visibility. Unchanged cached `TextureUtil.lua::SetupTextureKitOnFrame` separately consumes the result for `SetShown`; this is not a renderer visibility override. See [atlas visibility contract](specs/texture-atlas-visibility.md).

---

## Tiling System

**File:** `src/iced_app/tiling.rs`

### Tile Dimensions (lines 6-11)

If frame has explicit size, use it. Otherwise estimate from UV region (scaled by 128px baseline, minimum 8px).

### Tiling Modes (lines 13-31)

- `horiz_tile && !vert_tile` -> horizontal tiles
- `vert_tile && !horiz_tile` -> vertical tiles
- Both -> grid tiles

### Horizontal Tiling (lines 33-44)

Loop across bounds.width in steps of tile_w. Crop UV width for partial tiles at the right edge. Push each as a separate quad.

---

## Nine-Slice Rendering

**File:** `src/iced_app/nine_slice.rs`

### emit_nine_slice_with_center_color

Used for the tooltip. Renders a solid center color, then 4 corners + 4 tiled edges:
1. `emit_corners()` -- 4 fixed-size corner quads
2. `emit_horiz_edges()` -- top/bottom edges tiled horizontally
3. `emit_vert_edges()` -- left/right edges tiled vertically

### Corner Layout (lines 27-50)

Top-left at bounds origin, top-right at right edge, bottom-left at bottom edge, bottom-right at opposite corner.

### Edge Tiling (lines 52-92)

Horizontal edges (top/bottom) tiled horizontally; vertical edges (left/right) tiled vertically.

---

## StatusBar Fill Rendering

**File:** `src/iced_app/statusbar.rs`

```rust
pub(super) struct StatusBarFill {
    pub fraction: f32,      // 0.0-1.0
    pub reverse: bool,      // Fill from right to left
    pub color: Option<Color>,
}
```

### Color Tinting (render.rs:225-231)

Bar texture tinted with StatusBar color. If no color, white (no tint).

### Fill UV Clipping (render.rs:276-292)

Both bounds and UV coordinates are clipped to the fill fraction. Normal: left portion. Reversed: right portion.

---

## Key Design Patterns

1. **Parallel Lua/Rust State:** Textures/atlas info exist in both `widget::Frame` fields and Lua `FrameHandle`. Changes via Lua update Rust immediately.
2. **Deferred Texture Loading:** Quads created with path references (`push_textured_path_uv`), resolved to GPU indices during `prepare()`.
3. **Atlas-Relative Remapping:** `SetTexCoord()` and `GetTexCoord()` are relative to the atlas sub-region when an atlas is active.
4. **Nine-Slice Auto-Detection:** `SetAtlas()` probes for corner-top-left entry. Kit names are preferred over a single atlas.
5. **Button Texture Propagation:** Standard parentKey children sync atlas info to parent button. Custom parentKeys render independently.

---

## File Reference

| System | File | Key Items |
|--------|------|-----------|
| Texture Loading | `src/texture.rs` | `TextureManager`, `load()`, `resolve_path()` |
| Atlas Lookup | `crates/sim-frames/src/atlas.rs` | `get_atlas_info()`, `get_nine_slice_atlas_info()` |
| Atlas Data | `data/atlas.rs` (auto-gen) | `AtlasInfo`, `ATLAS_DB` |
| Lua Texture API | `src/lua_api/frame/methods/methods_texture.rs` | `SetAtlas()`, `SetTexture()`, `SetTexCoord()` |
| Quad Batching | `crates/sim-gui/src/render/shader/quad.rs` | `QuadBatch`, `QuadVertex` |
| Rendering | `src/iced_app/render.rs` | `build_texture_quads()`, `build_button_quads()` |
| Tiling | `src/iced_app/tiling.rs` | `emit_tiled_texture()` |
| Nine-Slice | `src/iced_app/nine_slice.rs` | `emit_nine_slice_with_center_color()` |
| StatusBar | `src/iced_app/statusbar.rs` | `StatusBarFill` |
