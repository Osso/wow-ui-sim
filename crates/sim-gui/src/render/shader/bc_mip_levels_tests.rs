use super::*;

/// The index of texel (x, y) of a level, `bits` for each index, `skip` bytes into
/// each block.
fn index_at(level: &BcLevel, format: BcFormat, (x, y): (u32, u32), bits: u32, skip: usize) -> u64 {
    let size = format.bytes_per_block() as usize;
    let at = (y / 4 * level.blocks_wide + x / 4) as usize * size + skip;
    let count = 2 * bits as usize;
    let mut bytes = [0u8; 8];
    bytes[..count].copy_from_slice(&level.data[at..at + count]);
    (u64::from_le_bytes(bytes) >> ((y % 4 * 4 + x % 4) * bits)) & ((1 << bits) - 1)
}

fn sizes(levels: &[BcLevel]) -> Vec<(u32, u32)> {
    levels
        .iter()
        .map(|level| (level.blocks_wide, level.blocks_high))
        .collect()
}

/// A chain of BC1 blocks, each with its number in the first byte.
fn numbered_chain(width: u32, height: u32) -> Vec<u8> {
    let blocks: u32 = (0..level_count(width, height, true))
        .map(|level| bc_level_blocks(width, height, level))
        .map(|(wide, high)| wide * high)
        .sum();
    (0..blocks)
        .flat_map(|block| [block as u8, 0, 0, 0, 0, 0, 0, 0])
        .collect()
}

#[test]
fn a_file_of_the_cell_size_fills_each_level_without_a_gutter() {
    let chain = numbered_chain(256, 256);
    let levels = smaller_levels(256, 256, &chain, BcFormat::Bc1);

    let expected = [32, 16, 8, 4, 2, 1].map(|blocks| (blocks, blocks));
    assert_eq!(sizes(&levels), expected);
    let written: Vec<u8> = levels.into_iter().flat_map(|level| level.data).collect();
    assert_eq!(written, chain[64 * 64 * 8..], "the blocks changed");
}

#[test]
fn a_small_file_gets_one_more_block_of_its_edge() {
    let levels = smaller_levels(64, 16, &numbered_chain(64, 16), BcFormat::Bc1);

    assert_eq!(sizes(&levels), [(9, 3), (5, 2)]);
}

#[test]
fn the_added_blocks_have_the_end_colours_of_the_edge_blocks() {
    let levels = smaller_levels(16, 16, &numbered_chain(16, 16), BcFormat::Bc1);

    let numbers: Vec<u8> = levels[0].data.iter().step_by(8).copied().collect();
    assert_eq!(numbers, [16, 17, 17, 18, 19, 19, 18, 19, 19]);
}

#[test]
fn texels_outside_the_level_repeat_its_edge_texel() {
    // Texel (x, y) of the 6x6 and the 3x3 level has the index (x + y) % 4. The
    // other texels of their blocks have the index 3, which must not be drawn.
    let index = |x: u32, y: u32, size: u32| {
        if x < size && y < size { (x + y) % 4 } else { 3 }
    };
    let block = |left: u32, top: u32, size: u32| {
        let indices = (0..16).fold(0u32, |bits, texel| {
            bits | index(left + texel % 4, top + texel / 4, size) << (2 * texel)
        });
        [[1, 2, 3, 4], indices.to_le_bytes()].concat()
    };
    let half = [(0, 0), (4, 0), (0, 4), (4, 4)].map(|(left, top)| block(left, top, 6));
    let chain = [vec![0; 3 * 3 * 8], half.concat(), block(0, 0, 3)].concat();
    let levels = smaller_levels(12, 12, &chain, BcFormat::Bc1);

    assert_eq!(sizes(&levels), [(3, 3), (2, 2)]);
    for (level, size) in levels.iter().zip([6, 3]) {
        for y in 0..level.blocks_high * 4 {
            for x in 0..level.blocks_wide * 4 {
                let expected = index(x.min(size - 1), y.min(size - 1), size);
                let actual = index_at(level, BcFormat::Bc1, (x, y), 2, 4);
                assert_eq!(actual, u64::from(expected), "size {size} at ({x}, {y})");
            }
        }
    }
}

#[test]
fn the_alpha_of_bc3_moves_with_the_colour() {
    // Alpha index = column + row, colour index = column.
    let alpha = (0..16u64).fold(0, |bits, texel| {
        bits | (texel % 4 + texel / 4) << (3 * texel)
    });
    let mut block = vec![200, 100];
    block.extend_from_slice(&alpha.to_le_bytes()[..6]);
    block.extend_from_slice(&[1, 2, 3, 4, 0xe4, 0xe4, 0xe4, 0xe4]);
    // Four blocks of the 8x8 level, one of the 4x4 level.
    let levels = smaller_levels(8, 8, &block.repeat(5), BcFormat::Bc3);

    let first = &levels[0];
    for y in 0..8 {
        for x in 0..8 {
            let (column, row) = (u64::from(x.min(3)), u64::from(y.min(3)));
            let at = (x, y);
            assert_eq!(
                index_at(first, BcFormat::Bc3, at, 3, 2),
                column + row,
                "{at:?}"
            );
            assert_eq!(index_at(first, BcFormat::Bc3, at, 2, 12), column, "{at:?}");
        }
    }
    assert_eq!(first.data[..2], [200, 100]);
    assert_eq!(first.data[8..12], [1, 2, 3, 4]);
}

#[test]
fn a_short_chain_gives_the_levels_that_it_holds() {
    let chain = numbered_chain(16, 16);
    let count = |bytes: usize| smaller_levels(16, 16, &chain[..bytes], BcFormat::Bc1).len();

    assert_eq!(count(chain.len()), 2);
    assert_eq!(count(chain.len() - 8), 1);
    assert_eq!(count(16 * 8), 0);
}
