//! Wrath achievements and statistics from `data/achievements/wrath.tsv`.
//! `tools/gen_wrath_achievements.py` describes the rows.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::state::{AchievementInfo, SimState};

const ROWS: &str = include_str!("../../../../data/achievements/wrath.tsv");
const STATISTICS_ROOT: i32 = 1;
const TOP_LEVEL: i32 = -1;
const HORDE: i32 = 0;
const ALLIANCE: i32 = 1;

pub(crate) struct Category {
    pub(crate) id: i32,
    /// `TOP_LEVEL` for a category without a parent.
    pub(crate) parent: i32,
    pub(crate) name: &'static str,
    pub(crate) is_statistic: bool,
    pub(crate) achievements: Vec<i32>,
}

struct Achievement {
    id: i32,
    faction: i32,
    previous: i32,
    info: AchievementInfo,
}

#[derive(Default)]
pub(crate) struct Catalog {
    pub(crate) categories: Vec<Category>,
    achievements: Vec<Achievement>,
}

pub(crate) static CATALOG: LazyLock<Catalog> = LazyLock::new(|| parse(ROWS));

impl Catalog {
    pub(crate) fn records(&self) -> HashMap<i32, AchievementInfo> {
        let rows = self.achievements.iter();
        rows.map(|row| (row.id, row.info.clone())).collect()
    }

    pub(crate) fn previous(&self, id: i32) -> Option<i32> {
        let row = self.achievements.iter().find(|row| row.id == id)?;
        (row.previous != 0).then_some(row.previous)
    }

    pub(crate) fn next(&self, id: i32) -> Option<i32> {
        let mut rows = self.achievements.iter();
        rows.find(|row| id != 0 && row.previous == id)
            .map(|row| row.id)
    }

    /// Remove the achievements of the other faction.
    pub(crate) fn retain_player_faction(&self, sim: &SimState, ids: &mut Vec<i32>) {
        let faction = RACE_DATA.get(sim.player.race_index).map(|race| race.2);
        let other = if faction == Some("Horde") {
            ALLIANCE
        } else {
            HORDE
        };
        let hidden: Vec<_> = (self.achievements.iter())
            .filter(|row| row.faction == other)
            .map(|row| row.id)
            .collect();
        ids.retain(|id| !hidden.contains(id));
    }
}

fn parse(rows: &'static str) -> Catalog {
    let mut catalog = Catalog::default();
    for row in rows.lines().filter(|row| !row.starts_with('#')) {
        let fields: Vec<_> = row.split('\t').collect();
        match fields[..] {
            ["C", id, parent, name] => {
                catalog
                    .categories
                    .push(parse_category(number(id), number(parent), name));
            }
            ["A", id, category, ref fields @ ..] => {
                let id = number(id);
                let category = number(category);
                let category = (catalog.categories.iter_mut())
                    .find(|row| row.id == category)
                    .expect("wrath.tsv: achievement without category");
                category.achievements.push(id);
                catalog.achievements.push(parse_achievement(id, fields));
            }
            _ => panic!("wrath.tsv: unknown row {row:?}"),
        }
    }
    mark_statistics(&mut catalog.categories);
    catalog
}

fn parse_category(id: i32, parent: i32, name: &'static str) -> Category {
    Category {
        id,
        parent,
        name,
        is_statistic: false,
        achievements: Vec::new(),
    }
}

/// The panel shows two category levels, so the statistics root is not in the list
/// (`AchievementFrameCategories_GetCategoryList`). INFERRED.
fn mark_statistics(categories: &mut Vec<Category>) {
    let groups: Vec<_> = (categories.iter())
        .filter(|row| row.parent == STATISTICS_ROOT)
        .map(|row| row.id)
        .collect();
    categories.retain(|row| row.id != STATISTICS_ROOT);
    for row in categories {
        row.is_statistic = groups.contains(&row.id) || groups.contains(&row.parent);
        if row.parent == STATISTICS_ROOT {
            row.parent = TOP_LEVEL;
        }
    }
}

fn parse_achievement(id: i32, fields: &[&'static str]) -> Achievement {
    let &[
        faction,
        previous,
        points,
        flags,
        icon,
        name,
        description,
        reward,
    ] = fields
    else {
        panic!("wrath.tsv: achievement {id} has {} fields", fields.len());
    };
    let flags = number(flags);
    Achievement {
        id,
        faction: number(faction),
        previous: number(previous),
        info: AchievementInfo {
            achievement_id: id,
            name: name.into(),
            points: number(points),
            description: description.into(),
            flags,
            icon: number(icon),
            reward_text: reward.into(),
            is_guild: false,
            is_statistic: flags & 1 != 0,
            reward_item_id: None,
        },
    }
}

fn number(text: &str) -> i32 {
    text.parse()
        .unwrap_or_else(|_| panic!("wrath.tsv: {text:?} is not a number"))
}
