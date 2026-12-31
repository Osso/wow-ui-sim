# Mip levels of texture files

The client uses the smaller mip levels of a file only for `TRILINEAR` (answer 367). Its UI files ask for that filter only on the world map. See [filters](texture-filter-wrap-modes.md).

## What it must do

The tests of this spec have not run, so no item is checked.

- [ ] `LINEAR` and `NEAREST` draw level 0, from the BC atlases and from the RGBA atlases.
- [ ] `TRILINEAR` mixes the two levels next to the size of the picture. All levels come from the file; the simulator makes none. The mix is on straight RGBA, not premultiplied (INFERRED).
- [ ] The levels of a DXT file end when the smaller side is 4 texels or less (256x256: 7, 256x64: 5), the levels of the other formats at 1x1.
- [ ] A file with fewer levels uses the levels that it has. A file with one level looks as with `LINEAR`.
- [ ] Texels outside the file repeat the edge texel of each level. No picture shows the colour of the next cell.
- [ ] Only a texture that a `TRILINEAR` quad uses takes memory for its smaller levels. The same file can also be loaded without them.

## Memory

An atlas starts with level 0 only. The first file with smaller levels adds a chain to its atlas, which is one third more: 2.7 MiB for BC1, 5.3 MiB for BC3, 21.3 MiB for one RGBA tier (calculated).

## Implementation inventory

- `crates/sim-gui/src/iced_app/quad_builders_sampling.rs`: `TRILINEAR` adds `@levels` to the request path, so the file has one more texture, with levels.
- `src/texture.rs`, `crates/sim-texture/src/lib.rs`: read the levels for such a path and put them after level 0.
- `crates/sim-gui/src/render/shader/bc_mip_levels.rs`: blocks of each smaller level of a BC cell.
- `crates/sim-gui/src/render/shader/atlas_mipmaps.rs`: adds the chain to an atlas, writes RGBA levels.
- `crates/sim-gui/src/render/shader/quad.wgsl`: `quad_lod`, `sample_tier`.

## Tests asserting this spec

- `crates/sim-gui/src/render/headless_mip_level_tests.rs`
- `crates/sim-gui/src/render/shader/bc_mip_levels_tests.rs`
- `crates/sim-gui/src/render/shader/atlas_mipmaps.rs`
- `crates/sim-gui/src/iced_app/quad_builders_sampling.rs`

## Known gaps

- [ ] DXT3 files take the RGBA path.
- [ ] A file larger than 2048 texels, or one that finds no free cell of its size, draws level 0.
- [ ] The filter of masks and of `SetPortraitTexture` is UNKNOWN. They draw as `LINEAR`.
