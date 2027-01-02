# Large texture atlas

Textures whose longer side is above 512 texels.

## Requirements

- [x] A texture up to 2048x2048 texels keeps all its texels, no matter how many large textures are in use. Before, four places existed for all of them, and the fifth one was drawn from 512x512 texels.
- [x] A texture above 2048 texels is scaled to 2048.
- [x] The atlas starts with one layer of 4096x4096 texels (64 MiB, as before). A layer has 16 cells of 1024 texels or 4 cells of 2048 texels. One more layer is added only when no cell of the needed size is free.
- [x] One more layer costs 64 MiB, or about 85 MiB after the first large file with mip levels is uploaded. While the atlas grows, the old and the new texture exist together for a short time.
- [x] When the device permits no more layers, the texture is not uploaded.

## Measured need

15 starts per client at 1600x1000, each with one panel open: 3 to 11 large textures per start. Before this change, 6 of 15 starts on Retail and 7 of 15 on Forever drew one to seven of them from 512x512 texels (talents, spell book, guild, encounter journal). All 15 panels together have 24 large textures on Retail and 25 on Forever, which is 4 layers.

## Tests

- `crates/sim-gui/src/render/shader/atlas_large.rs::tests::each_large_picture_keeps_its_size_when_a_layer_is_full`
