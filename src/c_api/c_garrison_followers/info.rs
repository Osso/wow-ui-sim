//! The table that describes a follower. A catalogue follower has fewer fields than an owned one.

use super::identity::{FollowerKey, Selected, id_text, select};
use super::model::{FollowerRow, OwnedFollower};
use crate::c_api::garrison_catalogue;
use crate::c_api::helpers::set_table_array;
use crate::global_strings::get_global_string;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED (answer 523-A): the mission flag that the status text tests.
pub(in crate::c_api) const COMBAT_ALLY_MISSION: u32 = 0x10;

pub(super) fn get_follower_info(state: &mut LuaState) -> LuaResult<u32> {
    let key = FollowerKey::from_stack(state, 1)?;
    let Some(selected) = select(state, key)? else {
        return Ok(0);
    };
    let info = match selected {
        Selected::Row(of) => catalogue_info(state, of),
        Selected::Owned(of, follower) => owned_info(state, of, &follower)?,
    };
    state.push(info);
    Ok(1)
}

/// The fields of one table, written in order.
struct Fields<'a> {
    state: &'a mut LuaState,
    table: Val,
}

impl Fields<'_> {
    fn set(&mut self, key: &'static str, value: Val) {
        table_set_static(self.state, self.table, key, value);
    }

    fn number(&mut self, key: &'static str, value: u32) {
        self.set(key, Val::Num(f64::from(value)));
    }

    fn flag(&mut self, key: &'static str, value: bool) {
        self.set(key, Val::Bool(value));
    }

    fn text(&mut self, key: &'static str, value: &str) {
        let value = create_string(self.state, value);
        self.set(key, value);
    }

    /// An empty text leaves the field out.
    fn filled_text(&mut self, key: &'static str, value: &str) {
        if !value.is_empty() {
            self.text(key, value);
        }
    }

    /// What both kinds of follower have from their rows.
    fn row(&mut self, of: FollowerRow) {
        self.number("portraitIconID", of.side.icon);
        self.number("followerTypeID", of.row.follower_type);
        self.text("flavorText", &of.row.flavor_text);
        self.filled_text("textureKit", &of.side.texture_kit);
        // INFERRED: the rows name no size, so the model has its own size.
        for key in ["scale", "height", "displayScale", "displayHeight"] {
            self.number(key, 1);
        }
        let displays = display_ids(self.state, of);
        self.set("displayIDs", displays);
        self.class(of);
    }

    fn class(&mut self, of: FollowerRow) {
        let Some(class) = of.class_spec() else {
            return;
        };
        self.number("classSpec", of.side.class_spec_id);
        self.text("className", of.class_name().unwrap_or_default());
        self.filled_text("classAtlas", &class.atlas);
    }

    fn progress(&mut self, of: FollowerRow, level: u32, quality: u32, item_level: u32) {
        self.number("level", level);
        self.flag("isMaxLevel", of.is_max_level(level));
        self.number("iLevel", item_level);
        self.number("quality", quality);
    }

    fn troop(&mut self, of: FollowerRow, follower: &OwnedFollower) {
        self.flag("isTroop", of.is_troop());
        if of.is_troop() {
            self.number("durability", follower.durability);
            self.number("maxDurability", of.row.vitality);
        }
        self.flag("isAutoTroop", of.is_auto_troop());
        self.flag("isSoulbind", of.is_soulbind());
    }
}

fn display_ids(state: &mut LuaState, of: FollowerRow) -> Val {
    let list = create_table(state);
    if of.side.display_id != 0 {
        let display = create_table(state);
        let mut fields = Fields {
            state: &mut *state,
            table: display,
        };
        fields.number("id", of.side.display_id);
        fields.number("followerPageScale", 1);
        fields.flag("showWeapon", true);
        set_table_array(state, list, 1, display);
    }
    list
}

pub(super) fn catalogue_info(state: &mut LuaState, of: FollowerRow) -> Val {
    let table = create_table(state);
    let mut fields = Fields { state, table };
    fields.number("followerID", of.id);
    fields.text("name", of.name());
    fields.progress(of, of.row.level, of.row.quality, of.item_level());
    fields.flag("isFavorite", false);
    fields.row(of);
    table
}

pub(in crate::c_api) fn owned_info(
    state: &mut LuaState,
    of: FollowerRow,
    follower: &OwnedFollower,
) -> LuaResult<Val> {
    let status = status_text(state, follower)?;
    let table = create_table(state);
    let mut fields = Fields { state, table };
    fields.flag("isCollected", true);
    fields.text("followerID", &id_text(follower.db_id));
    fields.number("garrFollowerID", of.id);
    fields.text("name", &follower.name(of));
    fields.progress(of, follower.level, follower.quality, follower.item_level());
    fields.number("xp", follower.xp);
    fields.number("levelXP", of.xp_to_next(follower.level, follower.quality));
    fields.filled_text("status", status.unwrap_or_default());
    fields.flag("isFavorite", follower.is_favorite);
    fields.troop(of, follower);
    fields.row(of);
    Ok(table)
}

/// VERIFIED (answer 523-A): the first condition that holds gives the text.
pub(in crate::c_api) fn status_text(
    state: &LuaState,
    follower: &OwnedFollower,
) -> LuaResult<Option<&'static str>> {
    let name = if follower.is_inactive {
        "GARRISON_FOLLOWER_INACTIVE"
    } else if is_on_started_mission(state, follower)? {
        mission_status(follower)
    } else if follower.plot_id.is_some() {
        "GARRISON_FOLLOWER_WORKING"
    } else if follower.mission.is_some() {
        "GARRISON_FOLLOWER_IN_PARTY"
    } else if follower.is_exhausted {
        "GARRISON_FOLLOWER_EXHAUSTED"
    } else {
        return Ok(None);
    };
    Ok(get_global_string(name))
}

fn mission_status(follower: &OwnedFollower) -> &'static str {
    let id = follower.mission.map_or(0, |place| place.mission_id);
    let is_ally = garrison_catalogue::missions()
        .and_then(|rows| rows.missions.get(&id))
        .is_some_and(|mission| mission.flags & COMBAT_ALLY_MISSION != 0);
    if is_ally {
        "GARRISON_FOLLOWER_COMBAT_ALLY"
    } else {
        "GARRISON_FOLLOWER_ON_MISSION"
    }
}

/// INFERRED: a mission key of the native follower exists from the start of the mission until its
/// rewards are taken; before the start the follower is in the party.
pub(in crate::c_api) fn is_on_started_mission(
    state: &LuaState,
    follower: &OwnedFollower,
) -> LuaResult<bool> {
    let Some(place) = follower.mission else {
        return Ok(false);
    };
    let sim = borrow_state(state)?;
    let mut missions = sim.garrison_mission_lists.missions.iter();
    Ok(missions.any(|mission| {
        mission.mission_id == place.mission_id && (mission.in_progress || mission.completed)
    }))
}
