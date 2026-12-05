//! INFERRED: club profile mutations and supplied name/faction observations.
use super::club_members::{
    authorize_mutation, club_text_result, fire_club_event, read_club, string_arg,
};
use super::club_model::ClubMetadata;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("EditClub", edit_club as fn(&mut LuaState) -> LuaResult<u32>),
        (
            "DoesCommunityHaveMembersOfTheOppositeFaction",
            opposite_faction,
        ),
        ("GetCommunityNameResultText", name_result_text),
    ] {
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetClubOppositeFactionMembers", set_opposite_faction)?
        .set_function("SetClubNameResultText", set_name_result_text)
}

fn set_opposite_faction(state: &mut LuaState) -> LuaResult<u32> {
    let id = string_arg(state, 1)?;
    let opposite = bool::from_stack(state, 2)?;
    if read_club(state)?.is_none() {
        return Err(runtime_error("unknown club"));
    }
    borrow_state_mut(state)?
        .clubs
        .metadata
        .entry(id)
        .or_default()
        .opposite_faction = opposite;
    Ok(0)
}

fn set_name_result_text(state: &mut LuaState) -> LuaResult<u32> {
    let result = i32::from_stack(state, 1)?;
    let text = Option::<String>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(text) = text {
        if result != 0 {
            sim.clubs.name_result_text.insert(result, text);
        }
    } else {
        sim.clubs.name_result_text.remove(&result);
    }
    Ok(0)
}

fn name_result_text(state: &mut LuaState) -> LuaResult<u32> {
    let result = i32::from_stack(state, 1)?;
    let text = borrow_state(state)?
        .clubs
        .name_result_text
        .get(&result)
        .cloned();
    let value = text
        .as_deref()
        .map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
    Ok(1)
}

fn opposite_faction(state: &mut LuaState) -> LuaResult<u32> {
    let club = read_club(state)?;
    let opposite = {
        let sim = borrow_state(state)?;
        club.is_some_and(|club| {
            sim.clubs
                .metadata
                .get(&club.id)
                .is_some_and(|metadata| metadata.opposite_faction)
        })
    };
    state.push(Val::Bool(opposite));
    Ok(1)
}

struct ClubEdits {
    name: Option<String>,
    short_name: Option<String>,
    description: Option<String>,
    avatar_id: Option<u32>,
    broadcast: Option<String>,
    cross_faction: Option<bool>,
}

impl ClubEdits {
    fn read(state: &mut LuaState) -> LuaResult<Self> {
        Ok(Self {
            name: Option::<String>::from_stack(state, 2)?,
            short_name: Option::<String>::from_stack(state, 3)?,
            description: Option::<String>::from_stack(state, 4)?,
            avatar_id: Option::<u32>::from_stack(state, 5)?,
            broadcast: Option::<String>::from_stack(state, 6)?,
            cross_faction: Option::<bool>::from_stack(state, 7)?,
        })
    }

    fn names_valid(&self) -> bool {
        self.name
            .as_deref()
            .is_none_or(|text| club_text_result(text, 0) == 0)
            && self
                .short_name
                .as_deref()
                .is_none_or(|text| club_text_result(text, 1) == 0)
    }

    fn apply(self, club: &mut super::club_model::Club, metadata: &mut ClubMetadata) {
        if let Some(name) = self.name {
            club.name = name;
        }
        if let Some(description) = self.description {
            club.description = description;
        }
        if let Some(avatar) = self.avatar_id {
            club.avatar_id = avatar;
        }
        if let Some(short_name) = self.short_name {
            metadata.short_name = Some(short_name);
        }
        if let Some(broadcast) = self.broadcast {
            metadata.broadcast = broadcast;
        }
        if let Some(cross_faction) = self.cross_faction {
            if cross_faction || !metadata.opposite_faction {
                metadata.cross_faction = Some(cross_faction);
            }
        }
    }
}

fn edit_club(state: &mut LuaState) -> LuaResult<u32> {
    if !authorize_mutation(state)? {
        return Ok(0);
    }
    let Some(club) = read_club(state)?.filter(|club| club.privilege("canSetName")) else {
        return Ok(0);
    };
    let edits = ClubEdits::read(state)?;
    if !edits.names_valid() {
        return Ok(0);
    }
    {
        let mut sim = borrow_state_mut(state)?;
        let clubs = &mut sim.clubs;
        let metadata = clubs.metadata.entry(club.id.clone()).or_default();
        edits.apply(clubs.clubs.get_mut(&club.id).unwrap(), metadata);
    }
    fire_club_event(state, "CLUB_UPDATED", &club.id);
    Ok(0)
}
