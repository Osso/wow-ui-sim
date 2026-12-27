# Mip levels of BC textures

DXT1 and DXT5 files of at most 256x256 texels go to the BC atlases as blocks. A file that is drawn smaller must not lose texels, so the atlases hold the mip levels of the file.

## What it must do

The tests of this spec were written without a build and have not run, so no item is checked.

- [ ] A smaller picture draws the levels of the file. The [filter](texture-filter-wrap-modes.md) selects one level or a mix of two.
- [ ] The simulator does not encode blocks. A file without all levels down to 1x1 takes the RGBA path, which makes its levels.
- [ ] Texels outside the file repeat the edge texel of each level. No picture shows the colour of the next cell.
- [ ] A transparent texel gives no colour to the mix of two levels.
- [ ] `NEAREST` draws level 0.

## Memory

Seven levels, from 4096x4096 to 64x64: the BC1 atlas has 10.7 MiB (8 MiB with one level), the BC3 atlas 21.3 MiB (16 MiB).

## Implementation inventory

- `crates/sim-texture/src/lib.rs`: reads all levels, refuses a chain with fewer levels.
- `src/render/shader/bc_mip_levels.rs`: blocks of each level of a cell.
- `src/render/shader/atlas_bc.rs`: atlas textures and upload.
- `src/render/shader/quad.wgsl`: `sample_bc_atlas`.

## Tests asserting this spec

- `src/render/shader/bc_mip_levels_tests.rs`
- `src/render/headless_bc_mip_tests.rs`
- `src/texture/tests.rs` (`bc_texture_result_*`)

## Known gaps

- [ ] DXT3 files take the RGBA path.
