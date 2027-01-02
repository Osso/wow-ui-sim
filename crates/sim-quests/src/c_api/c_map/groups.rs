//! `C_Map.GetMapGroupID` and `GetMapGroupMembersInfo`: the `UiMapGroupMember` rows of the client.
//! Era, Anniversary and Forever have no rows. A group supplied with `A_Admin.SetMapGroupMember` wins.
use super::super::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, create_string, create_table_with_capacity, table_set_static,
};
use crate::lua_api::state::MapData;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone)]
struct Member {
    group_id: i32,
    map_id: i32,
    floor: i32,
    height: i32,
    name: String,
}

static MEMBERS: LazyLock<Vec<Member>> = LazyLock::new(|| {
    let table = match ACTIVE {
        ClientProfile::Retail => {
            include_str!("../../../../../data/blizzard/ui_map_groups/retail.tsv")
        }
        ClientProfile::Ptr => include_str!("../../../../../data/blizzard/ui_map_groups/ptr.tsv"),
        ClientProfile::Mists => {
            include_str!("../../../../../data/blizzard/ui_map_groups/mists.tsv")
        }
        _ => "",
    };
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(member)
        .collect()
});

fn member(line: &str) -> Member {
    let mut fields = line.split('\t');
    let mut field = || fields.next().expect("map group row has five fields");
    let number = |text: &str| {
        text.parse()
            .expect("map group row starts with four numbers")
    };
    Member {
        group_id: number(field()),
        map_id: number(field()),
        floor: number(field()),
        height: number(field()),
        name: field().to_owned(),
    }
}

pub(super) fn map_group_id(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = super::read_scalar_map_id(state)?;
    let supplied = borrow_state(state)?
        .maps
        .get(&map_id)
        .and_then(|map| map.map_group_id);
    let listed = || MEMBERS.iter().find(|row| row.map_id == map_id);
    let Some(group_id) = supplied.or_else(|| Some(listed()?.group_id)) else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(group_id)));
    Ok(1)
}

pub(super) fn map_group_members_info(state: &mut LuaState) -> LuaResult<u32> {
    let group_id = i32::from_stack(state, 1)?;
    let members = group_members(&borrow_state(state)?.maps, group_id);
    if members.is_empty() {
        return Ok(0);
    }
    let result = create_table_with_capacity(state, members.len());
    for (index, member) in members.iter().enumerate() {
        let info = push_member_info(state, member);
        set_table_array(state, result, index as i64 + 1, info);
    }
    state.push(result);
    Ok(1)
}

fn group_members(maps: &HashMap<i32, MapData>, group_id: i32) -> Vec<Member> {
    let mut members: Vec<_> = maps
        .values()
        .filter(|map| map.map_group_id == Some(group_id))
        .map(|map| Member {
            group_id,
            map_id: map.ui_map_id,
            floor: 0,
            height: map.map_group_relative_height_index,
            name: map.name.to_string(),
        })
        .collect();
    if members.is_empty() {
        let listed = MEMBERS.iter().filter(|row| row.group_id == group_id);
        members.extend(listed.cloned());
    }
    // INFERRED (R88cy pending): lower relative heights first, then the floor number.
    members.sort_by_key(|row| (row.height, row.floor, row.map_id));
    members
}

fn push_member_info(state: &mut LuaState, member: &Member) -> Val {
    let info = create_table_with_capacity(state, 3);
    let name = create_string(state, &member.name);
    table_set_static(state, info, "mapID", Val::Num(f64::from(member.map_id)));
    table_set_static(
        state,
        info,
        "relativeHeightIndex",
        Val::Num(f64::from(member.height)),
    );
    table_set_static(state, info, "name", name);
    info
}
