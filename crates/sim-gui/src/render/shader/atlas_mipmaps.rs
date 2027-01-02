//! Mip levels of the atlas textures. An atlas has level 0 only until the first file
//! with more levels arrives, which a TRILINEAR quad requests.

/// Number of mip levels inside an atlas cell of `cell_size × cell_size` texels.
///
/// Stops at 1×1 per cell so neighboring atlas slots never merge into the same texel.
pub(super) const fn tier_mip_level_count(cell_size: u32) -> u32 {
    cell_size.trailing_zeros() + 1
}

/// Total RGBA8 byte size of a square texture and its `mip_level_count` mip chain.
pub(super) fn mip_chain_bytes(base_size: u32, mip_level_count: u32) -> usize {
    (0..mip_level_count)
        .map(|level| {
            let dim = (base_size >> level).max(1) as usize;
            dim * dim * 4
        })
        .sum()
}

/// Replace a one-level atlas by one with `level_count` levels and the same level 0.
pub(super) fn add_levels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    (texture, view): (&mut wgpu::Texture, &mut wgpu::TextureView),
    level_count: u32,
) {
    if texture.mip_level_count() > 1 {
        return;
    }
    let levels = resized(
        device,
        queue,
        texture,
        texture.depth_or_array_layers(),
        level_count,
    );
    *view = levels.create_view(&Default::default());
    *texture = levels;
}

/// A texture with more layers or levels and the content of `texture`.
pub(super) fn resized(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    layer_count: u32,
    mip_level_count: u32,
) -> wgpu::Texture {
    let size = texture.size();
    let larger = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("WoW UI Atlas with more layers or levels"),
        size: wgpu::Extent3d {
            depth_or_array_layers: layer_count,
            ..size
        },
        mip_level_count,
        sample_count: 1,
        dimension: texture.dimension(),
        format: texture.format(),
        usage: texture.usage(),
        view_formats: &[],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    for mip_level in 0..texture.mip_level_count() {
        let level = |texture| wgpu::TexelCopyTextureInfo {
            texture,
            mip_level,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        };
        let extent = wgpu::Extent3d {
            width: size.width >> mip_level,
            height: size.height >> mip_level,
            ..size
        };
        encoder.copy_texture_to_texture(level(texture), level(&larger), extent);
    }
    queue.submit([encoder.finish()]);
    larger
}

/// Width, height and RGBA of the levels after level 0, as many as `chain` holds.
pub(super) fn smaller_rgba_levels(width: u32, height: u32, chain: &[u8]) -> Vec<(u32, u32, &[u8])> {
    let mut rest = chain.get((width * height * 4) as usize..).unwrap_or(&[]);
    let levels = (1..sim_texture::level_count(width, height, false)).map_while(|level| {
        let (width, height) = ((width >> level).max(1), (height >> level).max(1));
        let (rgba, smaller) = rest.split_at_checked((width * height * 4) as usize)?;
        rest = smaller;
        Some((width, height, rgba))
    });
    levels.collect()
}

/// Write one level of a cell whose level 0 starts at `cell_origin`.
pub(super) fn write_cell_level(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    mip_level: u32,
    cell_origin: wgpu::Origin3d,
    dim: u32,
    rgba: &[u8],
) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level,
            origin: wgpu::Origin3d {
                x: cell_origin.x >> mip_level,
                y: cell_origin.y >> mip_level,
                z: cell_origin.z,
            },
            aspect: wgpu::TextureAspect::All,
        },
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(dim * 4),
            rows_per_image: Some(dim),
        },
        wgpu::Extent3d {
            width: dim,
            height: dim,
            depth_or_array_layers: 1,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_mip_level_counts_stop_at_one_texel_per_cell() {
        let counts: Vec<u32> = [64, 128, 256, 512, 2048]
            .into_iter()
            .map(tier_mip_level_count)
            .collect();
        assert_eq!(counts, vec![7, 8, 9, 10]);
    }

    #[test]
    fn a_chain_gives_the_levels_that_it_holds() {
        // 4x2, 2x1 and 1x1 texels.
        let chain: Vec<u8> = (0..(8 + 2 + 1) * 4).collect();

        let levels = smaller_rgba_levels(4, 2, &chain);

        assert_eq!(levels, [(2, 1, &chain[32..40]), (1, 1, &chain[40..44])]);
        assert_eq!(smaller_rgba_levels(4, 2, &chain[..40]).len(), 1);
        assert!(smaller_rgba_levels(4, 2, &chain[..32]).is_empty());
    }
}
