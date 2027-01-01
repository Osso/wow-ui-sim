use super::{
    FromStack, LuaResult, LuaState, Val, borrow_state, create_string, table_set_num,
    table_set_static,
};
use crate::lua_api::methods::create_table;

#[cfg(feature = "client-wowforever")]
mod forever;
#[cfg(feature = "client-wowforever")]
use forever::CATEGORIES;
#[cfg(feature = "retail-12-1-5")]
mod retail;
#[cfg(feature = "retail-12-1-5")]
#[cfg(not(feature = "client-wowforever"))]
use retail::CATEGORIES;

struct Category {
    id: i32,
    name: &'static str,
    currencies: &'static [i32],
    children: &'static [i32],
}

/// `CurrencyCategory` rows with the flag 4 (hidden) or 8 (virtual) of Retail, PTR and Forever.
const HIDDEN_CATEGORIES: [i32; 12] = [82, 89, 142, 144, 248, 251, 252, 253, 254, 255, 256, 278];

pub(in crate::c_api) fn is_in_hidden_category(currency: i32) -> bool {
    CATEGORIES
        .iter()
        .filter(|row| HIDDEN_CATEGORIES.contains(&row.id))
        .any(|row| row.currencies.contains(&currency))
}

pub(super) fn get(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let include_account = Option::<bool>::from_stack(state, 2)?.unwrap_or(true);
    let category = CATEGORIES.iter().find(|row| row.id == id);
    let info = create_table(state);
    if let Some(row) = category {
        let name = create_string(state, row.name);
        table_set_static(state, info, "categoryName", name);
    }
    let members = category.map_or(&[][..], |row| row.currencies);
    let children = category.map_or(&[][..], |row| row.children);
    let currencies = player_currencies(state, members, include_account)?;
    let types = id_array(state, &currencies)?;
    let child_ids = id_array(state, children)?;
    table_set_static(state, info, "currencyTypes", types);
    table_set_static(state, info, "childCategories", child_ids);
    state.push(info);
    Ok(1)
}

// R88h316 verifies the inputs, not the native membership predicate.
fn player_currencies(
    state: &LuaState,
    members: &[i32],
    include_account: bool,
) -> LuaResult<Vec<i32>> {
    let sim = borrow_state(state)?;
    Ok(members
        .iter()
        .copied()
        .filter(|id| {
            sim.currency_info.get(id).is_some_and(|info| {
                if info.is_account_wide {
                    include_account
                } else {
                    info.discovered
                }
            })
        })
        .collect())
}

fn id_array(state: &mut LuaState, ids: &[i32]) -> LuaResult<Val> {
    let Val::Table(array) = create_table(state) else {
        return Err(rilua::runtime_error(
            "GetPlayerCurrencyCategoryInfo: table allocation failed",
        ));
    };
    for (index, id) in ids.iter().enumerate() {
        table_set_num(state, array, (index + 1) as f64, Val::Num(f64::from(*id)));
    }
    Ok(Val::Table(array))
}
