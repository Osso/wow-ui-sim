//! The followers that the player owns.

use super::recruiter::Recruiter;
use crate::c_api::garrison_catalogue;
use sim_data::garrison_follower_xp::FOLLOWER_LEVEL_XP;
use sim_data::garrison_followers::{Ability, ClassSpec, Follower, FollowerSide, Quality};
use std::collections::HashMap;

/// INFERRED from the rows: the class specializations of troops have bit 0.
const TROOP_CLASS: u32 = 1;
const COVENANT_FOLLOWER: u32 = 123;
/// INFERRED from the rows: a named covenant follower has bit 0, an auto troop does not.
const NAMED_FOLLOWER: u32 = 1;
/// INFERRED from the rows: only the followers of soulbinds have this quality.
const SOULBIND_QUALITY: u32 = 5;

#[derive(Clone, Debug, Default)]
pub struct GarrisonFollowers {
    pub(super) owned: Vec<OwnedFollower>,
    pub(super) last_db_id: u64,
    /// The day of the last activation, by garrison type.
    pub(super) activation_days: HashMap<u32, i64>,
    pub(super) recruiter: Recruiter,
}

#[derive(Clone, Debug)]
pub(in crate::c_api) struct OwnedFollower {
    pub db_id: u64,
    pub follower_id: u32,
    pub custom_name: Option<String>,
    pub level: u32,
    pub quality: u32,
    pub xp: u32,
    pub weapon_item_level: u32,
    pub armor_item_level: u32,
    /// Abilities and traits in their order.
    pub abilities: Vec<u32>,
    pub is_favorite: bool,
    pub is_exhausted: bool,
    pub is_inactive: bool,
    pub plot_id: Option<u32>,
    pub durability: u32,
    /// Abilities that the follower got lately, with the server time.
    pub gained: Vec<(u32, i64)>,
    pub mission: Option<MissionPlace>,
}

/// The mission that a follower is assigned to; it is on it once the mission has started.
#[derive(Clone, Copy, Debug)]
pub(in crate::c_api) struct MissionPlace {
    pub mission_id: u32,
    /// The place among the followers of the mission.
    pub order: u32,
    pub board_index: Option<u32>,
}

/// The rows of a follower, seen by the faction of the player.
#[derive(Clone, Copy)]
pub(in crate::c_api) struct FollowerRow {
    pub id: u32,
    pub row: &'static Follower,
    pub side: &'static FollowerSide,
}

impl FollowerRow {
    pub fn find(id: u32, horde: bool) -> Option<Self> {
        let row = garrison_catalogue::followers()?.followers.get(&id)?;
        let side = garrison_catalogue::follower_side(id, horde)?;
        Some(Self { id, row, side })
    }

    /// The item level that the follower comes with.
    pub fn item_level(&self) -> u32 {
        (self.row.weapon_item_level + self.row.armor_item_level) / 2
    }

    pub fn class_spec(&self) -> Option<&'static ClassSpec> {
        let rows = garrison_catalogue::followers()?;
        rows.class_specs.get(&self.side.class_spec_id)
    }

    /// INFERRED: the title of the row, else the name of the creature.
    pub fn name(&self) -> &'static str {
        if self.row.title.is_empty() {
            &self.side.name
        } else {
            &self.row.title
        }
    }

    /// The class in the grammatical gender of the follower. INFERRED: many classes have only the
    /// plain name, which then counts for both.
    pub fn class_name(&self) -> Option<&'static str> {
        let class = self.class_spec()?;
        let gendered = [&class.male_name, &class.female_name][self.row.gender as usize % 2];
        let mut names = [gendered, &class.male_name, &class.name].into_iter();
        names.find(|name| !name.is_empty()).map(String::as_str)
    }

    pub fn is_troop(&self) -> bool {
        self.class_spec()
            .is_some_and(|class| class.flags & TROOP_CLASS != 0)
    }

    pub fn is_auto_troop(&self) -> bool {
        self.row.follower_type == COVENANT_FOLLOWER && self.row.flags & NAMED_FOLLOWER == 0
    }

    pub fn is_soulbind(&self) -> bool {
        self.row.follower_type == COVENANT_FOLLOWER && self.row.quality == SOULBIND_QUALITY
    }

    pub fn is_max_level(&self, level: u32) -> bool {
        is_max_level(self.row.follower_type, level)
    }

    /// The experience to the next level, or to the next quality at the highest level.
    pub fn xp_to_next(&self, level: u32, quality: u32) -> u32 {
        match xp_of_level(self.row.follower_type, level) {
            0 => self.quality_row(quality).map_or(0, |row| row.xp_to_next),
            xp => xp,
        }
    }

    /// The row of the class specialization wins over the general one.
    fn quality_row(&self, quality: u32) -> Option<&'static Quality> {
        let rows = garrison_catalogue::followers()?;
        let of = |class_spec_id| {
            rows.qualities.iter().find(move |row| {
                row.follower_type == self.row.follower_type
                    && row.quality == quality
                    && row.class_spec_id == class_spec_id
            })
        };
        of(self.side.class_spec_id).or_else(|| of(0))
    }

    /// The traits that the follower comes with.
    pub fn trait_count(&self) -> u32 {
        self.quality_row(self.row.quality)
            .map_or(0, |row| row.trait_count)
    }
}

pub(in crate::c_api) fn is_max_level(follower_type: u32, level: u32) -> bool {
    xp_of_level(follower_type, level) == 0
}

fn xp_of_level(follower_type: u32, level: u32) -> u32 {
    let wanted = (follower_type as i32, level as i32);
    let mut rows = FOLLOWER_LEVEL_XP.iter();
    rows.find(|(kind, level, _)| (*kind, *level) == wanted)
        .map_or(0, |(_, _, xp)| *xp as u32)
}

pub(in crate::c_api) fn ability(id: u32) -> Option<&'static Ability> {
    garrison_catalogue::followers()?.abilities.get(&id)
}

impl OwnedFollower {
    pub fn from_row(db_id: u64, of: FollowerRow) -> Self {
        Self {
            db_id,
            follower_id: of.id,
            custom_name: None,
            level: of.row.level,
            quality: of.row.quality,
            xp: 0,
            weapon_item_level: of.row.weapon_item_level,
            armor_item_level: of.row.armor_item_level,
            abilities: of.side.abilities.clone(),
            is_favorite: false,
            is_exhausted: false,
            is_inactive: false,
            plot_id: None,
            durability: of.row.vitality,
            gained: Vec::new(),
            mission: None,
        }
    }

    pub fn is_assigned_to(&self, mission_id: u32) -> bool {
        self.mission
            .is_some_and(|place| place.mission_id == mission_id)
    }

    pub fn name(&self, of: FollowerRow) -> String {
        let name = self.custom_name.as_deref();
        name.unwrap_or(of.name()).to_owned()
    }

    /// VERIFIED (answer 523-A): the sum of both item levels, halved toward zero.
    pub fn item_level(&self) -> u32 {
        (self.weapon_item_level + self.armor_item_level) / 2
    }

    /// Adds experience; a full bar gives a level, and at the highest level the next quality.
    pub fn gain_xp(&mut self, of: FollowerRow, xp: u32) {
        self.xp += xp;
        loop {
            let wanted = of.xp_to_next(self.level, self.quality);
            if wanted == 0 {
                self.xp = 0;
            }
            if wanted == 0 || self.xp < wanted {
                return;
            }
            self.xp -= wanted;
            if of.is_max_level(self.level) {
                self.quality += 1;
            } else {
                self.level += 1;
            }
        }
    }
}

impl GarrisonFollowers {
    /// Gives the player the follower of the row, with what `change` makes different.
    pub(super) fn add(
        &mut self,
        of: FollowerRow,
        change: impl FnOnce(&mut OwnedFollower),
    ) -> OwnedFollower {
        self.last_db_id += 1;
        let mut follower = OwnedFollower::from_row(self.last_db_id, of);
        change(&mut follower);
        self.owned.push(follower.clone());
        follower
    }

    pub(in crate::c_api) fn remove(&mut self, db_id: u64) {
        self.owned.retain(|own| own.db_id != db_id);
    }

    pub(in crate::c_api) fn find(&self, db_id: u64) -> Option<&OwnedFollower> {
        self.owned.iter().find(|follower| follower.db_id == db_id)
    }

    pub(in crate::c_api) fn find_mut(&mut self, db_id: u64) -> Option<&mut OwnedFollower> {
        let mut owned = self.owned.iter_mut();
        owned.find(|follower| follower.db_id == db_id)
    }

    pub(in crate::c_api) fn on_mission(
        &self,
        mission_id: u32,
    ) -> impl Iterator<Item = &OwnedFollower> {
        let owned = self.owned.iter();
        owned.filter(move |follower| follower.is_assigned_to(mission_id))
    }
}
