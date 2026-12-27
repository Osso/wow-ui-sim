//! The mip levels of one BC atlas cell, made from the levels of the file.
//!
//! The blocks are not encoded again. A cell gets one more block after the right
//! and bottom edge, and texels outside the level repeat its edge texel, so
//! filtering at an edge reads the colour of that edge.

use super::atlas_bc::{BC_CELL_SIZE, BcFormat};
use sim_texture::{bc_level_blocks, bc_level_count};

/// The levels of a BC atlas: down to one block for each cell, so two cells never
/// share a block.
pub(super) const BC_MIP_LEVEL_COUNT: u32 = (BC_CELL_SIZE / 4).ilog2() + 1;

/// The blocks to write at one level of a cell.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct BcLevel {
    pub(super) blocks_wide: u32,
    pub(super) blocks_high: u32,
    pub(super) data: Vec<u8>,
}

/// The blocks of one level of the file.
struct SourceLevel<'a> {
    width: u32,
    height: u32,
    blocks_wide: u32,
    blocks_high: u32,
    data: &'a [u8],
}

/// All levels of a cell for a file whose `chain` holds each level down to 1x1.
/// The levels after 1x1 repeat it. `None` if the chain is too short.
pub(super) fn cell_levels(
    width: u32,
    height: u32,
    chain: &[u8],
    format: BcFormat,
) -> Option<Vec<BcLevel>> {
    let sources = source_levels(width, height, chain, format)?;
    let last = sources.last()?;
    let levels = (0..BC_MIP_LEVEL_COUNT).map(|level| {
        let source = sources.get(level as usize).unwrap_or(last);
        extend_level(source, (BC_CELL_SIZE / 4) >> level, format)
    });
    Some(levels.collect())
}

fn source_levels(
    width: u32,
    height: u32,
    mut chain: &[u8],
    format: BcFormat,
) -> Option<Vec<SourceLevel<'_>>> {
    let mut levels = Vec::new();
    for level in 0..bc_level_count(width, height) {
        let (blocks_wide, blocks_high) = bc_level_blocks(width, height, level);
        let size = (blocks_wide * blocks_high * format.bytes_per_block()) as usize;
        let (data, rest) = chain.split_at_checked(size)?;
        chain = rest;
        levels.push(SourceLevel {
            width: (width >> level).max(1),
            height: (height >> level).max(1),
            blocks_wide,
            blocks_high,
            data,
        });
    }
    Some(levels)
}

fn extend_level(source: &SourceLevel<'_>, cell_blocks: u32, format: BcFormat) -> BcLevel {
    let blocks_wide = (source.blocks_wide + 1).min(cell_blocks);
    let blocks_high = (source.blocks_high + 1).min(cell_blocks);
    let block_size = format.bytes_per_block() as usize;
    let mut data = Vec::with_capacity((blocks_wide * blocks_high) as usize * block_size);
    for y in 0..blocks_high {
        let (block_y, rows) = edge_texels(y, source.blocks_high, source.height);
        for x in 0..blocks_wide {
            let (block_x, columns) = edge_texels(x, source.blocks_wide, source.width);
            let at = (block_y * source.blocks_wide + block_x) as usize * block_size;
            let block = &source.data[at..at + block_size];
            push_block(&mut data, block, columns, rows);
        }
    }
    BcLevel {
        blocks_wide,
        blocks_high,
        data,
    }
}

/// On one axis: the source block for `block`, and the texel of that block for each
/// of the four texels.
fn edge_texels(block: u32, source_blocks: u32, source_size: u32) -> (u32, [u32; 4]) {
    let source_block = block.min(source_blocks - 1);
    let texels = std::array::from_fn(|texel| {
        (block * 4 + texel as u32).min(source_size - 1) - source_block * 4
    });
    (source_block, texels)
}

/// Write `block` with its texels moved. A BC3 block is an alpha block (two end
/// values, 3 bits for each texel) before the colour block (two end colours, 2 bits
/// for each texel). The end values do not change.
fn push_block(data: &mut Vec<u8>, block: &[u8], columns: [u32; 4], rows: [u32; 4]) {
    let (alpha, colour) = block.split_at(block.len() - 8);
    if !alpha.is_empty() {
        data.extend_from_slice(&alpha[..2]);
        push_indices(data, &alpha[2..], 3, columns, rows);
    }
    data.extend_from_slice(&colour[..4]);
    push_indices(data, &colour[4..], 2, columns, rows);
}

/// The texel indices are little-endian, the first texel in the lowest bits.
fn push_indices(data: &mut Vec<u8>, indices: &[u8], bits: u32, columns: [u32; 4], rows: [u32; 4]) {
    let mut bytes = [0u8; 8];
    bytes[..indices.len()].copy_from_slice(indices);
    let source = u64::from_le_bytes(bytes);
    let mask = (1 << bits) - 1;
    let mut moved = 0u64;
    for (y, row) in rows.into_iter().enumerate() {
        for (x, column) in columns.into_iter().enumerate() {
            let index = (source >> ((row * 4 + column) * bits)) & mask;
            moved |= index << ((y as u32 * 4 + x as u32) * bits);
        }
    }
    data.extend_from_slice(&moved.to_le_bytes()[..indices.len()]);
}

#[cfg(test)]
#[path = "bc_mip_levels_tests.rs"]
mod tests;
