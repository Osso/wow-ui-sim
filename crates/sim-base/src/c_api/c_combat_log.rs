// R88h138: VERIFIED 70688 arithmetic, INFERRED for 70783. The masks
// match Retail CombatLogConstantsDocumentation.lua:68–72.
const OBJECT_GROUPS: [u32; 4] = [0x000f, 0x00f0, 0x0300, 0xfc00];
const SPECIAL_OBJECT_GROUP: u32 = 0xffff_0000;

pub fn object_matches_filter(mask: u32, flags: u32) -> bool {
    let shared = mask & flags;
    shared & SPECIAL_OBJECT_GROUP != 0 || OBJECT_GROUPS.iter().all(|group| shared & group != 0)
}

pub fn flag_word(word: i64) -> Option<u32> {
    u32::try_from(word)
        .or_else(|_| i32::try_from(word).map(|signed| signed as u32))
        .ok()
}
