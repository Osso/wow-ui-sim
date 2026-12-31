//! Group-finder rows of the classic clients, from GroupFinder DB2 exports.
//! See docs/specs/vanilla-lfg-catalog.md.

use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};

pub(super) struct Catalog {
    pub(super) activities: &'static [ActivityRow],
    /// ID, name, order.
    pub(super) categories: &'static [(i32, &'static str, i32)],
    /// ID, category, name, order.
    pub(super) groups: &'static [(u32, i32, &'static str, i32)],
    pub(super) dungeons: &'static [DungeonRow],
}

pub(super) struct ActivityRow {
    pub(super) id: u32,
    pub(super) category: i32,
    pub(super) group: u32,
    pub(super) name: &'static str,
    pub(super) short_name: &'static str,
    pub(super) min_level: i32,
    pub(super) max_level: i32,
    pub(super) max_players: i32,
    pub(super) item_level: i32,
    pub(super) order: i32,
    pub(super) display_type: i32,
    pub(super) difficulty: i32,
}

/// Row of the client table `LFGDungeons`.
pub(super) struct DungeonRow {
    pub(super) id: i32,
    pub(super) name: &'static str,
    pub(super) type_id: i32,
    pub(super) min_level: i32,
    pub(super) max_level: i32,
    /// `LFG_SUBTYPEID_*` of the stock UI.
    pub(super) subtype: i32,
    /// Recommended level with its lowest and highest value; 0 where the table has none.
    pub(super) recommended: [i32; 3],
    pub(super) max_players: i32,
    pub(super) min_gear: i32,
    pub(super) expansion: i32,
    pub(super) difficulty: i32,
    /// ID of the header row in the dungeon list, or 0.
    pub(super) header: i32,
    pub(super) description: &'static str,
}

impl DungeonRow {
    pub(super) const EMPTY: Self = Self {
        id: 0,
        name: "",
        type_id: 0,
        min_level: 0,
        max_level: 0,
        subtype: 0,
        recommended: [0; 3],
        max_players: 0,
        min_gear: 0,
        expansion: 0,
        difficulty: 0,
        header: 0,
        description: "",
    };
}

pub(super) fn active() -> Option<&'static Catalog> {
    match ACTIVE {
        ClientProfile::WowForever => Some(&forever::CATALOG),
        ClientProfile::Mists => Some(&mists::CATALOG),
        ClientProfile::Era | ClientProfile::Anniversary => Some(&era::CATALOG),
        _ => None,
    }
}

impl Catalog {
    pub(super) fn category_info(&self) -> std::collections::HashMap<i32, LfgCategoryInfo> {
        self.categories
            .iter()
            .map(|&(id, name, order)| (id, category_info(name, order)))
            .collect()
    }

    pub(super) fn activity_groups(&self) -> Vec<LfgActivityGroupInfo> {
        self.groups
            .iter()
            .map(|&(id, cat, name, index)| lfg_activity_group(id, cat, name, index, filters(cat)))
            .collect()
    }

    pub(super) fn dungeon_infos(&self) -> Vec<LfdDungeonInfo> {
        self.dungeons.iter().map(dungeon_info).collect()
    }

    pub(super) fn activity_infos(&self) -> Vec<LfgActivityInfo> {
        self.activities.iter().map(activity_info).collect()
    }
}

/// `LfgType` of a random queue.
const RANDOM: i32 = 6;

/// The tables give no texture.
/// INFERRED: a row without a recommended level recommends its maximum level.
fn dungeon_info(row: &DungeonRow) -> LfdDungeonInfo {
    let recommended = |index: usize| match row.recommended[index] {
        0 => row.max_level,
        level => level,
    };
    let mut info = LfdDungeonInfo::from(LfdDungeonSeed {
        dungeon_id: row.id,
        name: row.name,
        type_id: row.type_id,
        subtype_id: row.subtype,
        min_level: row.min_level,
        max_level: row.max_level,
        rec_level: recommended(0),
        max_players: row.max_players,
        expansion_level: row.expansion,
        texture_filename: "",
        description: row.description,
        is_random: row.type_id == RANDOM,
        is_follower_dungeon: false,
    });
    info.min_rec_level = capped_character_level(recommended(1));
    info.max_rec_level = capped_character_level(recommended(2));
    info.group_id = row.header;
    info.difficulty = row.difficulty;
    info.min_gear = row.min_gear;
    info
}

/// Battlegrounds of the Vanilla clients, World PvP of Mists.
const PVP_CATEGORY: i32 = 118;
/// Battlegrounds and arenas of Mists.
const RATED_PVP_CATEGORIES: [i32; 2] = [125, 126];

// INFERRED: the other categories use the modeled PvE filter.
fn filters(category: i32) -> u32 {
    if category == PVP_CATEGORY || RATED_PVP_CATEGORIES.contains(&category) {
        LFG_FILTER_PVP
    } else {
        LFG_FILTER_PVE
    }
}

fn category_info(name: &str, order: i32) -> LfgCategoryInfo {
    LfgCategoryInfo {
        name: name.into(),
        order,
        separate_recommended: false,
        prefer_current_area: false,
        allow_cross_faction: false,
        auto_choose_activity: false,
        show_playstyle_dropdown: false,
    }
}

fn activity_info(row: &ActivityRow) -> LfgActivityInfo {
    LfgActivityInfo {
        activity_id: row.id,
        group_id: row.group,
        category_id: row.category,
        full_name: row.name.into(),
        short_name: row.short_name.into(),
        min_level: row.min_level,
        max_level_suggestion: row.max_level,
        max_players: row.max_players,
        item_level: row.item_level,
        filters: filters(row.category),
        display_type: row.display_type,
        order_index: row.order,
        use_honor_level: false,
        difficulty_id: row.difficulty,
        allow_cross_faction: false,
        is_current_raid_activity: false,
        is_current_area: false,
        challenge_map_id: None,
    }
}
