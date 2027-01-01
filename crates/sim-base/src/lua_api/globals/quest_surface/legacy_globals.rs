pub fn legacy_quest_green_range(level: i32) -> u32 {
    const QUEST_GREEN_RANGES: [u32; 20] =
        [4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8];
    let band = (level.max(0) as usize / 5).min(QUEST_GREEN_RANGES.len() - 1);
    QUEST_GREEN_RANGES[band]
}
