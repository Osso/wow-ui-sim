//! INFERRED projections of the host-supplied legacy honor reward pack catalog.

use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_fields, table_set_num,
};
use crate::lua_api::state_types::RewardPack;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !crate::client_profile::is_active_retail_12_1_5() {
        return Ok(());
    }
    for (name, function) in [
        ("GetRewardPackItems", items as RustFn),
        ("GetRewardPackCurrencies", currencies),
        ("GetRewardPackMoney", money),
        ("GetRewardPackArtifactPower", artifact_power),
        ("GetRewardPackTitle", title),
        ("GetRewardPackTitleName", title_name),
    ] {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

fn project_pack<T>(
    state: &LuaState,
    project: impl FnOnce(&RewardPack) -> T,
) -> LuaResult<Option<T>> {
    let id = u32::from_stack(state, 1)?;
    Ok(borrow_state(state)?
        .world
        .reward_packs
        .get(&id)
        .map(project))
}

fn items(state: &mut LuaState) -> LuaResult<u32> {
    let Some(items) = project_pack(state, |pack| pack.items.clone())? else {
        return Ok(0);
    };
    push_array(state, items, |_, item| Val::Num(f64::from(item)));
    Ok(1)
}

fn currencies(state: &mut LuaState) -> LuaResult<u32> {
    let Some(currencies) = project_pack(state, |pack| pack.currencies.clone())? else {
        return Ok(0);
    };
    push_array(state, currencies, |state, (currency, quantity)| {
        create_table_with_fields(
            state,
            &[
                ("currencyType", Val::Num(f64::from(currency))),
                ("quantity", Val::Num(f64::from(quantity))),
            ],
        )
    });
    Ok(1)
}

fn push_array<T>(state: &mut LuaState, values: Vec<T>, emit: impl Fn(&mut LuaState, T) -> Val) {
    let array = create_table(state);
    state.push(array);
    let Val::Table(array) = array else {
        unreachable!()
    };
    for (index, value) in values.into_iter().enumerate() {
        let row = emit(state, value);
        table_set_num(state, array, (index + 1) as f64, row);
    }
}

fn money(state: &mut LuaState) -> LuaResult<u32> {
    let amount = project_pack(state, |pack| pack.money as f64)?;
    state.push(amount.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn artifact_power(state: &mut LuaState) -> LuaResult<u32> {
    let amount = project_pack(state, |pack| f64::from(pack.artifact_power))?;
    state.push(amount.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn title(state: &mut LuaState) -> LuaResult<u32> {
    let id = project_pack(state, |pack| pack.title)?.flatten();
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn title_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?.world.reward_titles.get(&id).cloned();
    let name = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(name);
    Ok(1)
}
