//! Activity rows consumed by the Great Vault progress cells.
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_api::state::{GreatVaultActivity, GreatVaultActivityReward};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Retail/Forever WeeklyRewardsDocumentation.lua:43,314. R88h79: the
// activity and tier identities are non-nil, separate server catalogue keys.
pub(crate) fn get_activities(state: &mut LuaState) -> LuaResult<u32> {
    let filter_type = Option::<f64>::from_stack(state, 1)?.map(|value| value as i32);
    let activities = borrow_state(state)?
        .world
        .great_vault_activities
        .iter()
        .filter(|activity| filter_type.is_none_or(|expected| activity.activity_type == expected))
        .cloned()
        .collect::<Vec<_>>();
    let array = create_table(state);
    state.push(array);
    for (index, activity) in activities.into_iter().enumerate() {
        let row = activity_table(state, &activity);
        set_table_array(state, array, index as i64 + 1, row);
        state.pop();
    }
    Ok(1)
}

fn activity_table(state: &mut LuaState, activity: &GreatVaultActivity) -> Val {
    let row = create_table(state);
    state.push(row);
    for (key, value) in [
        ("type", f64::from(activity.activity_type)),
        ("index", f64::from(activity.index)),
        ("threshold", f64::from(activity.threshold)),
        ("progress", f64::from(activity.progress)),
        ("level", f64::from(activity.level)),
        ("id", f64::from(activity.id)),
        ("activityTierID", f64::from(activity.activity_tier_id)),
    ] {
        table_set(state, row, key, Val::Num(value));
    }
    if let Some(format) = &activity.raid_string {
        let text = create_string(state, format);
        table_set(state, row, "raidString", text);
    }
    let rewards = activity_rewards(state, &activity.rewards);
    table_set(state, row, "rewards", rewards);
    state.pop();
    row
}

fn activity_rewards(state: &mut LuaState, rewards: &[GreatVaultActivityReward]) -> Val {
    let array = create_table(state);
    state.push(array);
    for (index, reward) in rewards.iter().enumerate() {
        let row = create_table(state);
        state.push(row);
        table_set(state, row, "type", Val::Num(f64::from(reward.reward_type)));
        table_set(state, row, "id", Val::Num(f64::from(reward.id)));
        table_set(state, row, "quantity", Val::Num(f64::from(reward.quantity)));
        if let Some(id) = reward.item_db_id {
            let value = if id <= 9_007_199_254_740_991 {
                Val::Num(id as f64)
            } else {
                create_string(state, &format!("0x{id:016x}"))
            };
            table_set(state, row, "itemDBID", value);
        }
        set_table_array(state, array, index as i64 + 1, row);
        state.pop();
    }
    array
}
