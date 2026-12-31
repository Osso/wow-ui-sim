//! Group-finder rows of each client, from GroupFinder DB2 exports.
//! See docs/specs/lfg-activity-catalog.md.

use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};

pub(super) struct Catalog {
    pub(super) activities: &'static [ActivityRow],
    /// ID, name, search prompt, order, flags.
    pub(super) categories: &'static [(i32, &'static str, &'static str, i32, u32)],
    /// ID, name, order.
    pub(super) groups: &'static [(u32, &'static str, i32)],
    /// Empty for Retail, PTR and Wrath, which have authored rows.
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
    pub(super) map: i32,
    pub(super) expansion: i32,
    pub(super) flags: u32,
    /// `MapChallengeMode` ID of a keystone dungeon, or 0.
    pub(super) challenge_map: i32,
    /// Level of the condition of the row, or 0.
    pub(super) required_level: i32,
    /// Only for a Remix character.
    pub(super) remix: bool,
}

impl ActivityRow {
    pub(super) const EMPTY: Self = Self {
        id: 0,
        category: 0,
        group: 0,
        name: "",
        short_name: "",
        min_level: 0,
        max_level: 0,
        max_players: 0,
        item_level: 0,
        order: 0,
        display_type: 0,
        difficulty: 0,
        map: 0,
        expansion: 0,
        flags: 0,
        challenge_map: 0,
        required_level: 0,
        remix: false,
    };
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

pub(super) fn active() -> &'static Catalog {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => &retail::CATALOG,
        ClientProfile::WowForever => &forever::CATALOG,
        ClientProfile::Mists => &mists::CATALOG,
        ClientProfile::Wrath => &wrath::CATALOG,
        ClientProfile::Era | ClientProfile::Anniversary => &era::CATALOG,
    }
}

impl Catalog {
    pub(super) fn category_info(&self) -> std::collections::HashMap<i32, LfgCategoryInfo> {
        self.categories
            .iter()
            .map(|&(id, name, prompt, order, flags)| {
                (id, category_info(name, prompt, order, flags))
            })
            .collect()
    }

    pub(super) fn activity_groups(&self) -> Vec<LfgActivityGroupInfo> {
        self.groups
            .iter()
            .map(|&(group_id, name, order_index)| LfgActivityGroupInfo {
                group_id,
                name: name.into(),
                order_index,
            })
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

/// Bits of `GroupFinderCategory.Flags`. INFERRED from the rows that have them.
const CATEGORY_SEPARATES_RECOMMENDED: u32 = 1;
const CATEGORY_CHOOSES_ACTIVITY: u32 = 2;
const CATEGORY_PREFERS_CURRENT_AREA: u32 = 4;
const CATEGORY_SHOWS_PLAYSTYLE: u32 = 32;
const CATEGORY_CROSS_FACTION: u32 = 256;

/// Bits of `GroupFinderActivity.Flags`. INFERRED from the rows that have them.
const ACTIVITY_RECOMMENDED: u32 = 1;
const ACTIVITY_PVE: u32 = 2;
const ACTIVITY_PVP: u32 = 4;
const ACTIVITY_CROSS_FACTION: u32 = 32;
const ACTIVITY_REMIX: u32 = 1024;

/// The filter bits of a row. `SimState::available_lfg_activities` adds the season and
/// the expansion.
fn filters(row: &ActivityRow) -> u32 {
    let has = |flag: u32| row.flags & flag != 0;
    [
        (has(ACTIVITY_RECOMMENDED), lfg_list_filter::RECOMMENDED),
        (!has(ACTIVITY_RECOMMENDED), lfg_list_filter::NOT_RECOMMENDED),
        (has(ACTIVITY_PVE), lfg_list_filter::PVE),
        (has(ACTIVITY_PVP), lfg_list_filter::PVP),
        (has(ACTIVITY_REMIX), lfg_list_filter::TIMERUNNING),
    ]
    .into_iter()
    .filter_map(|(set, bit)| set.then_some(bit))
    .fold(0, |bits, bit| bits | bit)
}

fn category_info(name: &str, prompt: &str, order: i32, flags: u32) -> LfgCategoryInfo {
    let has = |flag: u32| flags & flag != 0;
    LfgCategoryInfo {
        name: name.into(),
        search_prompt: prompt.into(),
        order,
        separate_recommended: has(CATEGORY_SEPARATES_RECOMMENDED),
        prefer_current_area: has(CATEGORY_PREFERS_CURRENT_AREA),
        allow_cross_faction: has(CATEGORY_CROSS_FACTION),
        auto_choose_activity: has(CATEGORY_CHOOSES_ACTIVITY),
        show_playstyle_dropdown: has(CATEGORY_SHOWS_PLAYSTYLE),
    }
}

fn activity_info(row: &ActivityRow) -> LfgActivityInfo {
    LfgActivityInfo {
        activity_id: row.id,
        group_id: row.group,
        category_id: row.category,
        full_name: row.name.into(),
        short_name: row.short_name.into(),
        min_level: row.min_level.max(row.required_level),
        required_level: row.required_level,
        max_level_suggestion: row.max_level,
        max_players: row.max_players,
        item_level: row.item_level,
        filters: filters(row),
        display_type: row.display_type,
        order_index: row.order,
        difficulty_id: row.difficulty,
        map_id: row.map,
        allow_cross_faction: row.flags & ACTIVITY_CROSS_FACTION != 0,
        remix: row.remix,
        expansion: row.expansion,
        is_current_area: false,
        challenge_map_id: (row.challenge_map != 0).then_some(row.challenge_map),
    }
}
