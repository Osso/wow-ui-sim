//! Which activities and queues of the group finder the player can choose.
//! See docs/specs/lfg-activity-catalog.md.

use super::SimState;
use crate::client_profile::ACTIVE;
use crate::lua_api::state_types::{LfdDungeonInfo, LfgActivityInfo, lfg_list_filter};
use sim_data::mythic_plus_season_maps::MAPS;
use std::{cmp::Reverse, collections::HashSet};

/// `Difficulty` ID of a heroic dungeon.
const HEROIC_DIFFICULTY: i32 = 2;

impl SimState {
    /// The activities open to the player that have every bit of `filters`.
    ///
    /// INFERRED: `LFGList.lua` of Retail asks for combinations such as
    /// `CurrentSeason | PvE`, so one shared bit is not enough.
    pub(crate) fn available_lfg_activities(
        &self,
        filters: u32,
    ) -> impl Iterator<Item = &LfgActivityInfo> {
        let season = SeasonGroups::of(self);
        self.lfg_activities.iter().filter(move |activity| {
            self.opens_lfg_activity(activity, &season)
                && season.filters(activity) & filters == filters
        })
    }

    /// INFERRED: a keystone dungeon is open in its seasons, and always for a Remix character.
    fn opens_lfg_activity(&self, activity: &LfgActivityInfo, season: &SeasonGroups) -> bool {
        let in_remix = self.active_timerunning_season_id != 0;
        let keystone_open = activity
            .challenge_map_id
            .is_none_or(|map| activity.remix || season.maps.contains(&map));
        self.player.level >= activity.required_level
            && (in_remix || !activity.remix)
            && keystone_open
    }

    /// Whether the finder offers a dungeon, a raid wing or a random queue to the player.
    ///
    /// INFERRED: from the level, the event, the season and the mode of the row.
    pub(crate) fn opens_finder_dungeon(&self, dungeon: &LfdDungeonInfo) -> bool {
        dungeon.admits_level(self.player.level) && self.runs_finder_dungeon(dungeon)
    }

    /// Whether the event, the season and the mode of the row are active, for any level.
    pub(crate) fn runs_finder_dungeon(&self, dungeon: &LfdDungeonInfo) -> bool {
        !dungeon.is_closed
            && (self.active_timerunning_season_id != 0 || !dungeon.remix)
            && self.opens_in_season(dungeon)
    }

    /// The random queues of the Dungeon Finder; the Scenario Finder has its own list.
    pub(crate) fn random_dungeons(&self) -> impl Iterator<Item = &LfdDungeonInfo> {
        self.lfd_dungeons
            .iter()
            .filter(|row| row.is_random_dungeon())
    }

    /// INFERRED: the most advanced queue that is open to the player; of equal ones the first.
    pub(crate) fn best_random_dungeon(&self) -> Option<&LfdDungeonInfo> {
        self.random_dungeons()
            .filter(|row| self.opens_finder_dungeon(row))
            .min_by_key(|row| Reverse((row.expansion_level, row.min_level, row.difficulty)))
    }

    /// INFERRED: the heroic queue of a season replaces the plain one of the same expansion.
    fn opens_in_season(&self, dungeon: &LfdDungeonInfo) -> bool {
        let display_season = self.mythic_plus.display_season_id;
        if dungeon.season != 0 {
            return dungeon.season == display_season;
        }
        display_season == 0
            || dungeon.difficulty != HEROIC_DIFFICULTY
            || !self.lfd_dungeons.iter().any(|queue| {
                queue.is_random
                    && queue.season == display_season
                    && queue.expansion_level == dungeon.expansion_level
            })
    }
}

/// The keystone dungeons of the display season and their activity groups.
struct SeasonGroups {
    maps: HashSet<i32>,
    groups: HashSet<u32>,
}

impl SeasonGroups {
    fn of(sim: &SimState) -> Self {
        let season = sim.mythic_plus.display_season_id;
        let maps: HashSet<i32> = MAPS
            .iter()
            .filter(|&&(id, _)| id as i32 == season)
            .map(|&(_, map)| map as i32)
            .collect();
        let groups = sim
            .lfg_activities
            .iter()
            .filter(|activity| {
                activity
                    .challenge_map_id
                    .is_some_and(|map| maps.contains(&map))
            })
            .map(|activity| activity.group_id)
            .collect();
        Self { maps, groups }
    }

    /// All difficulties of a season dungeon are in the season.
    fn filters(&self, activity: &LfgActivityInfo) -> u32 {
        let season = if self.groups.contains(&activity.group_id) {
            lfg_list_filter::CURRENT_SEASON
        } else {
            lfg_list_filter::NOT_CURRENT_SEASON
        };
        let expansion = if activity.expansion == ACTIVE.current_expansion_level() {
            lfg_list_filter::CURRENT_EXPANSION
        } else {
            0
        };
        activity.filters | season | expansion
    }
}
