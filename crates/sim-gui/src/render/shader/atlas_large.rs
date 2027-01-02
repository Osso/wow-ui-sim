//! The atlas for textures above 512 texels: a texture array that gets one more layer
//! when the cells of a size are in use. See `docs/specs/large-texture-atlas.md`.

use super::atlas::ATLAS_SIZE;
use super::atlas_mipmaps::resized;

/// Cell sizes of a layer. All cells of a layer have one size.
pub(super) const LARGE_CELL_SIZES: [u32; 2] = [1024, 2048];

/// `tex_index` of layer 0 with the first cell size. The shader reads the cell size
/// from the lowest bit of the distance to it, and the layer from the other bits.
const FIRST_TEX_INDEX: u32 = 8;

struct Layer {
    /// Index in `LARGE_CELL_SIZES`.
    size_index: usize,
    used: u32,
}

impl Layer {
    fn grid_size(&self) -> u32 {
        ATLAS_SIZE / LARGE_CELL_SIZES[self.size_index]
    }

    fn is_full(&self) -> bool {
        self.used >= self.grid_size() * self.grid_size()
    }
}

/// A free cell: its `tex_index`, its size, and the texel origin with the layer in `z`.
pub(super) struct AtlasCell {
    pub tex_index: i32,
    pub size: u32,
    pub origin: wgpu::Origin3d,
}

pub(super) struct LargeAtlas {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    /// The layers that hold cells. The texture has at least one layer.
    layers: Vec<Layer>,
}

impl LargeAtlas {
    pub fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("WoW UI Large Atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = array_view(&texture);
        Self {
            texture,
            view,
            layers: Vec::new(),
        }
    }

    /// Take a cell for a picture whose longer side is `side`. A longer side than the
    /// largest cell gets the largest cell. `None`: the device has no more layers.
    pub fn allocate(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        side: u32,
    ) -> Option<AtlasCell> {
        let size_index = usize::from(side > LARGE_CELL_SIZES[0]);
        let has_room = |layer: &Layer| layer.size_index == size_index && !layer.is_full();
        let index = match self.layers.iter().position(has_room) {
            Some(index) => index,
            None => self.add_layer(device, queue, size_index)?,
        };
        let layer = &mut self.layers[index];
        let size = LARGE_CELL_SIZES[size_index];
        let (column, row) = (
            layer.used % layer.grid_size(),
            layer.used / layer.grid_size(),
        );
        layer.used += 1;
        let layer = index as u32;
        Some(AtlasCell {
            tex_index: (FIRST_TEX_INDEX + 2 * layer + size_index as u32) as i32,
            size,
            origin: wgpu::Origin3d {
                x: column * size,
                y: row * size,
                z: layer,
            },
        })
    }

    fn add_layer(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size_index: usize,
    ) -> Option<usize> {
        let index = self.layers.len();
        let needed = index as u32 + 1;
        if needed > device.limits().max_texture_array_layers {
            return None;
        }
        if needed > self.texture.depth_or_array_layers() {
            self.resize(device, queue, needed, self.texture.mip_level_count());
        }
        self.layers.push(Layer {
            size_index,
            used: 0,
        });
        Some(index)
    }

    /// Give the layers the levels of the largest cell.
    pub fn add_levels(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.texture.mip_level_count() == 1 {
            let levels = super::atlas_mipmaps::tier_mip_level_count(LARGE_CELL_SIZES[1]);
            self.resize(device, queue, self.texture.depth_or_array_layers(), levels);
        }
    }

    fn resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, layers: u32, levels: u32) {
        self.texture = resized(device, queue, &self.texture, layers, levels);
        self.view = array_view(&self.texture);
    }

    /// Forget the cells. The texture keeps its layers.
    pub fn clear(&mut self) {
        self.layers.clear();
    }

    /// Number of cells in use.
    pub fn used_cells(&self) -> usize {
        self.layers.iter().map(|layer| layer.used as usize).sum()
    }

    /// Texels of level 0 of the cells in use.
    pub fn used_texels(&self) -> usize {
        let texels = |layer: &Layer| {
            let size = LARGE_CELL_SIZES[layer.size_index] as usize;
            layer.used as usize * size * size
        };
        self.layers.iter().map(texels).sum()
    }
}

fn array_view(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::shader::{GpuTextureAtlas, request_atlas_test_device};

    #[test]
    fn each_large_picture_keeps_its_size_when_a_layer_is_full() {
        let _gpu = crate::render::headless::lock_gpu_device_lifetime();
        let (device, queue) = request_atlas_test_device();
        let mut atlas = GpuTextureAtlas::new(&device);
        // Five pictures of 2048 texels need a second layer; the small one starts a third.
        let sides = [2048, 2048, 2048, 2048, 2048, 1024];
        let places: Vec<_> = sides
            .iter()
            .enumerate()
            .map(|(number, &side)| {
                let rgba = vec![number as u8; (side * side * 4) as usize];
                let path = format!("large-{number}");
                let entry = atlas
                    .upload(&queue, &path, side, side, &rgba)
                    .expect("a place for each picture");
                assert_eq!((entry.cell_size, entry.original_width), (side, side));
                (entry.tex_index, entry.uv_x, entry.uv_y)
            })
            .collect();
        assert_eq!(
            places,
            [
                (9, 0.0, 0.0),
                (9, 0.5, 0.0),
                (9, 0.0, 0.5),
                (9, 0.5, 0.5),
                (11, 0.0, 0.0),
                (12, 0.0, 0.0),
            ]
        );
    }
}
