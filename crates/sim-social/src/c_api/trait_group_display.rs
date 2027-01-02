use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_set, table_set_num,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::trait_group_display::GroupDisplayRow;
pub use sim_base::c_api::trait_group_display::GroupDisplayState;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    // Forever SharedTraitsDocumentation.lua:297-310,1080-1092.
    let namespace = super::ensure_namespace(state, "C_Traits")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetGroupDisplayInfoByTreeID",
        get_display_info,
    )
}

fn read_tree_id(state: &LuaState) -> LuaResult<i32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(number) = value else {
        return Err(usage_error(
            state,
            1,
            "Usage: local displayInfos = C_Traits.GetGroupDisplayInfoByTreeID(treeID)",
        ));
    };
    if !number.is_finite() || !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(
            "C_Traits.GetGroupDisplayInfoByTreeID: treeID is outside signed 32-bit range",
        ));
    }
    Ok(number.trunc() as i32)
}

/// INFERRED WM101 seam: absent supplied tree relations are an empty provider.
/// No local Forever TraitNodeGroupDisplayInfo CSV exists; do not borrow Retail rows.
fn inferred_rows_for_tree(model: &GroupDisplayState, tree_id: i32) -> &[GroupDisplayRow] {
    model
        .rows_by_tree
        .get(&tree_id)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn get_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = read_tree_id(state)?;
    let records = {
        let sim = borrow_state(state)?;
        let model = &sim.talents.forever.group_display;
        inferred_rows_for_tree(model, tree_id)
            .iter()
            .map(|row| {
                let skill = model.skill_lines.get(&row.skill_line_id);
                (
                    row.clone(),
                    skill.map(|skill| skill.name.clone()).unwrap_or_default(),
                    skill.map_or(0, |skill| skill.icon),
                )
            })
            .collect::<Vec<_>>()
    };
    let result = create_table(state);
    let Val::Table(result_ref) = result else {
        unreachable!("create_table returns a table");
    };
    state.push(result);
    for (index, (row, name, icon)) in records.into_iter().enumerate() {
        let record = create_table(state);
        for (key, value) in [
            ("groupID", row.group_id),
            ("treeID", tree_id),
            ("skillLineID", row.skill_line_id),
            ("orderIndex", row.order_index),
        ] {
            table_set(state, record, key, Val::Num(f64::from(value)));
        }
        let name = create_string(state, &name);
        table_set(state, record, "displayName", name);
        table_set(state, record, "icon", Val::Num(f64::from(icon)));
        table_set_num(state, result_ref, (index + 1) as f64, record);
    }
    Ok(1)
}
