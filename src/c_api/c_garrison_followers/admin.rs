//! `A_Admin.AddGarrisonFollower(garrFollowerID [, json])`: the player gets a follower.

use super::identity::{id_text, row};
use super::model::{FollowerRow, OwnedFollower};
use super::requests::list_changed;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// What differs from the row of the follower.
#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
struct Differences {
    name: Option<String>,
    level: Option<u32>,
    quality: Option<u32>,
    xp: Option<u32>,
    weapon_item_level: Option<u32>,
    armor_item_level: Option<u32>,
    #[serde(rename = "abilityIDs")]
    abilities: Option<Vec<u32>>,
    durability: Option<u32>,
    /// Pairs of ability ID and server time.
    recently_gained: Vec<(u32, i64)>,
    is_favorite: bool,
    is_exhausted: bool,
    is_inactive: bool,
}

impl Differences {
    fn apply(self, own: &mut OwnedFollower) {
        let numbers = [
            (&mut own.level, self.level),
            (&mut own.quality, self.quality),
            (&mut own.xp, self.xp),
            (&mut own.weapon_item_level, self.weapon_item_level),
            (&mut own.armor_item_level, self.armor_item_level),
            (&mut own.durability, self.durability),
        ];
        for (field, given) in numbers {
            *field = given.unwrap_or(*field);
        }
        if let Some(abilities) = self.abilities {
            own.abilities = abilities;
        }
        own.custom_name = self.name;
        own.gained = self.recently_gained;
        own.is_favorite = self.is_favorite;
        own.is_exhausted = self.is_exhausted;
        own.is_inactive = self.is_inactive;
    }
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("AddGarrisonFollower", add_follower)
}

/// Returns the ID text of the new follower.
fn add_follower(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let input = Option::<String>::from_stack(state, 2)?;
    let differences: Differences = match input {
        Some(input) => serde_json::from_str(&input)
            .map_err(|error| runtime_error(format!("AddGarrisonFollower: {error}")))?,
        None => Differences::default(),
    };
    let of = row(state, id)?
        .ok_or_else(|| runtime_error(format!("AddGarrisonFollower: unknown follower {id}")))?;
    let follower = store(state, of, differences)?;
    announce(state, of, &follower)?;
    let text = create_string(state, &id_text(follower.db_id));
    state.push(text);
    Ok(1)
}

fn store(state: &LuaState, of: FollowerRow, differences: Differences) -> LuaResult<OwnedFollower> {
    let mut sim = borrow_state_mut(state)?;
    let followers = &mut sim.garrison_followers;
    followers.last_db_id += 1;
    let mut follower = OwnedFollower::from_row(followers.last_db_id, of);
    differences.apply(&mut follower);
    followers.owned.push(follower.clone());
    Ok(follower)
}

fn announce(state: &mut LuaState, of: FollowerRow, follower: &OwnedFollower) -> LuaResult<()> {
    let follower_type = of.row.follower_type;
    let class = of.class_name().unwrap_or_default();
    let args = [
        create_string(state, &id_text(follower.db_id)),
        create_string(state, &follower.name(of)),
        create_string(state, class),
        Val::Num(f64::from(follower.level)),
        Val::Num(f64::from(follower.quality)),
        Val::Bool(false),
        create_string(state, &of.side.texture_kit),
        Val::Num(f64::from(follower_type)),
    ];
    dispatch_event_now(state, "GARRISON_FOLLOWER_ADDED", &args)?;
    list_changed(state, follower_type)
}
