//! INFERRED: supplied match rewards, flag positions and leave penalty.
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_api::sim_substates::BattlefieldStatus;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::gc::arena::GcRef, vm::state::LuaState, vm::table::Table};

pub use crate::lua_api::state_types::data::pvp_fields::MatchObservations;

pub use crate::lua_api::state_types::data::pvp_fields::PostMatchCurrency;

pub use crate::lua_api::state_types::data::pvp_fields::PostMatchItem;

pub use crate::lua_api::state_types::data::pvp_fields::BattlefieldFlag;

pub use crate::lua_api::state_types::data::pvp_fields::RatedMatchDeserterPenalty;

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in [
        ("GetPostMatchCurrencyRewards", currencies as rilua::RustFn),
        ("GetPostMatchItemRewards", items),
        ("GetBattlefieldFlagPosition", flag_position),
        ("GetAssignedSpecForBattlefieldQueue", assigned_spec),
        ("GetPVPActiveRatedMatchDeserterPenalty", deserter_penalty),
    ] {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    Ok(())
}

fn currencies(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?
        .pvp_match_observations
        .currencies
        .clone();
    let array = create_table(state);
    state.push(array);
    for (index, currency) in rows.iter().enumerate() {
        let row = create_table(state);
        set_table_array(state, array, (index + 1) as i64, row);
        table_set(
            state,
            row,
            "currencyType",
            Val::Num(currency.currency_type.into()),
        );
        table_set(
            state,
            row,
            "quantityChanged",
            Val::Num(currency.quantity_changed as f64),
        );
    }
    Ok(1)
}

fn items(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.pvp_match_observations.items.clone();
    let array = create_table(state);
    state.push(array);
    for (index, item) in rows.iter().enumerate() {
        let row = create_table(state);
        set_table_array(state, array, (index + 1) as i64, row);
        fill_item(state, row, item);
    }
    Ok(1)
}

fn fill_item(state: &mut LuaState, row: Val, item: &PostMatchItem) {
    let kind = create_string(state, &item.kind);
    let link = create_string(state, &item.link);
    for (key, value) in [
        ("type", kind),
        ("link", link),
        ("quantity", Val::Num(item.quantity as f64)),
        ("specID", Val::Num(item.spec_id.into())),
        ("sex", Val::Num(item.sex.into())),
        ("isUpgraded", Val::Bool(item.is_upgraded)),
    ] {
        table_set(state, row, key, value);
    }
}

pub(crate) fn flag_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        if sim.is_active_battlefield {
            sim.pvp_match_observations.flags.len()
        } else {
            0
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn flag_position(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let map = i32::from_stack(state, 2)?;
    let flag = {
        let sim = borrow_state(state)?;
        sim.is_active_battlefield
            .then(|| {
                index
                    .checked_sub(1)
                    .and_then(|index| sim.pvp_match_observations.flags.get(index as usize))
                    .map(|flag| (flag.positions.get(&map).copied(), flag.texture))
            })
            .flatten()
    };
    let (position, texture) = flag.map_or((None, Val::Nil), |(p, t)| (p, Val::Num(t as f64)));
    state.push(position.map_or(Val::Nil, |(x, _)| Val::Num(x)));
    state.push(position.map_or(Val::Nil, |(_, y)| Val::Num(y)));
    state.push(texture);
    Ok(3)
}

fn assigned_spec(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let spec = {
        let sim = borrow_state(state)?;
        let queue = &sim.battlefield_queue;
        if queue.index == index && queue.status == BattlefieldStatus::Queued {
            queue.assigned_spec
        } else {
            None
        }
    };
    state.push(spec.map_or(Val::Nil, |id| Val::Num(id.into())));
    Ok(1)
}

fn deserter_penalty(state: &mut LuaState) -> LuaResult<u32> {
    let penalty = borrow_state(state)?.pvp_match_observations.deserter_penalty;
    let Some(penalty) = penalty else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let row = create_table(state);
    state.push(row);
    for (key, value) in [
        ("personalRatingChange", penalty.personal_rating_change),
        ("queuePenaltySpellID", penalty.queue_penalty_spell_id),
        ("queuePenaltyDuration", penalty.queue_penalty_duration),
    ] {
        table_set(state, row, key, Val::Num(value.into()));
    }
    Ok(1)
}
