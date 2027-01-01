//! Best-guess Azerite ring catalog, supplied by the scenario host.
use super::{build_selection_key, resolve_location_item_id};
use crate::c_api::helpers::set_table_array;
use crate::c_api::item_spell::parse_item_id_key;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table, create_table_with_fields,
};
use crate::lua_api::state::{AzeriteEmpoweredItemState, AzeriteEmpoweredSelectionKey, SimState};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_azerite_empowered_item::catalog::Catalog;
pub use sim_base::c_api::c_azerite_empowered_item::catalog::Tier;

pub(super) fn register(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, method) in [
        (
            "CanSelectPower",
            can_select as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetAllTierInfo", tiers_for_location),
        ("GetAllTierInfoByItemID", tiers_for_item),
        ("GetPowerInfo", power_info),
        ("GetSpecsForPower", specs_for_power),
        ("HasAnyUnselectedPowers", has_unselected),
        ("HasBeenViewed", has_been_viewed),
        ("IsAzeritePreviewSourceDisplayable", preview_displayable),
        ("IsPowerSelected", power_selected),
        ("SetHasBeenViewed", mark_viewed),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        builder.set_function("SetAzeriteEmpoweredCatalog", supply_catalog)
    } else {
        Ok(builder)
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn supply_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog: Catalog = serde_json::from_str(&json)
        .map_err(|e| runtime_error(format!("SetAzeriteEmpoweredCatalog: {e}")))?;
    let mut host = borrow_state_mut(state)?;
    host.azerite_empowered.empowered_items = catalog.items.keys().copied().collect();
    host.azerite_empowered.heart_equipped = catalog.heart_equipped;
    host.azerite_empowered.catalog = catalog;
    Ok(0)
}

fn item_tiers(host: &SimState, item: i32, class: i32) -> &[Tier] {
    host.azerite_empowered
        .catalog
        .items
        .get(&item)
        .and_then(|classes| classes.get(&class))
        .map_or(&[], Vec::as_slice)
}

fn read_item_and_class(state: &mut LuaState) -> LuaResult<(i32, i32)> {
    let value = stack_val(state, 1);
    let item = parse_item_id_key(state, value)
        .and_then(|id| i32::try_from(id).ok())
        .ok_or_else(|| runtime_error("expected item ID or link"))?;
    let class = Option::<i32>::from_stack(state, 2)?
        .unwrap_or(borrow_state(state)?.player.class_index as i32);
    Ok((item, class))
}

fn tiers_for_item(state: &mut LuaState) -> LuaResult<u32> {
    let (item, class) = read_item_and_class(state)?;
    let tiers = item_tiers(&*borrow_state(state)?, item, class).to_vec();
    push_tiers(state, &tiers)
}

fn tiers_for_location(state: &mut LuaState) -> LuaResult<u32> {
    let item = resolve_location_item_id(state, 1);
    let tiers = {
        let host = borrow_state(state)?;
        item.map_or_else(Vec::new, |id| {
            item_tiers(&host, id, host.player.class_index as i32).to_vec()
        })
    };
    push_tiers(state, &tiers)
}

fn push_tiers(state: &mut LuaState, tiers: &[Tier]) -> LuaResult<u32> {
    let array = create_table(state);
    state.push(array);
    for (i, tier) in tiers.iter().enumerate() {
        let powers = create_table(state);
        for (j, power) in tier.azerite_power_ids.iter().enumerate() {
            set_table_array(state, powers, j as i64 + 1, Val::Num(f64::from(*power)));
        }
        let row = create_table_with_fields(
            state,
            &[
                ("azeritePowerIDs", powers),
                ("unlockLevel", Val::Num(f64::from(tier.unlock_level))),
            ],
        );
        set_table_array(state, array, i as i64 + 1, row);
    }
    Ok(1)
}

fn preview_displayable(state: &mut LuaState) -> LuaResult<u32> {
    let (item, class) = read_item_and_class(state)?;
    let present = !item_tiers(&*borrow_state(state)?, item, class).is_empty();
    state.push(Val::Bool(present));
    Ok(1)
}

fn power_info(state: &mut LuaState) -> LuaResult<u32> {
    let power = i32::from_stack(state, 1)?;
    let spell = borrow_state(state)?
        .azerite_empowered
        .catalog
        .spell_for_power(power);
    let Some(spell) = spell else {
        return Ok(0);
    };
    let row = create_table_with_fields(
        state,
        &[
            ("azeritePowerID", Val::Num(f64::from(power))),
            ("spellID", Val::Num(f64::from(spell))),
        ],
    );
    state.push(row);
    Ok(1)
}

fn specs_for_power(state: &mut LuaState) -> LuaResult<u32> {
    let power = i32::from_stack(state, 1)?;
    let specs = borrow_state(state)?
        .azerite_empowered
        .catalog
        .powers
        .get(&power)
        .map(|p| p.specs.clone());
    let Some(specs) = specs else {
        return Ok(0);
    };
    let array = create_table(state);
    state.push(array);
    for (i, spec) in specs.iter().enumerate() {
        let row = create_table_with_fields(
            state,
            &[
                ("classID", Val::Num(f64::from(spec.class_id))),
                ("specID", Val::Num(f64::from(spec.spec_id))),
            ],
        );
        set_table_array(state, array, i as i64 + 1, row);
    }
    Ok(1)
}

fn selections<'a>(
    model: &'a AzeriteEmpoweredItemState,
    key: &AzeriteEmpoweredSelectionKey,
) -> &'a [i32] {
    model.selections.get(key).map_or(&[], Vec::as_slice)
}

fn power_selected(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let power = i32::from_stack(state, 2)?;
    let yes = key.is_some_and(|k| {
        borrow_state(state)
            .is_ok_and(|host| selections(&host.azerite_empowered, &k).contains(&power))
    });
    state.push(Val::Bool(yes));
    Ok(1)
}

fn has_unselected(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let yes = if let Some(key) = key {
        let host = borrow_state(state)?;
        let model = &host.azerite_empowered;
        let selected = selections(model, &key);
        model.heart_equipped
            && item_tiers(&host, key.item_id, host.player.class_index as i32)
                .iter()
                .any(|tier| {
                    tier.unlock_level <= model.catalog.heart_power_level
                        && !tier
                            .azerite_power_ids
                            .iter()
                            .any(|id| selected.contains(id))
                })
    } else {
        false
    };
    state.push(Val::Bool(yes));
    Ok(1)
}

fn can_select(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let power = i32::from_stack(state, 2)?;
    let allowed = if let Some(key) = key {
        can_select_power(&*borrow_state(state)?, &key, power)
    } else {
        false
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(super) fn can_select_power(
    host: &SimState,
    key: &AzeriteEmpoweredSelectionKey,
    power: i32,
) -> bool {
    let model = &host.azerite_empowered;
    if !model.heart_equipped {
        return false;
    }
    let selected = selections(model, key);
    item_tiers(host, key.item_id, host.player.class_index as i32)
        .iter()
        .any(|tier| {
            tier.unlock_level <= model.catalog.heart_power_level
                && tier.azerite_power_ids.contains(&power)
                && !tier
                    .azerite_power_ids
                    .iter()
                    .any(|id| selected.contains(id))
        })
}

fn has_been_viewed(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let yes = key.is_some_and(|k| {
        borrow_state(state).is_ok_and(|host| host.azerite_empowered.viewed.contains(&k))
    });
    state.push(Val::Bool(yes));
    Ok(1)
}

fn mark_viewed(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(key) = build_selection_key(state, 1) {
        let mut host = borrow_state_mut(state)?;
        if host
            .azerite_empowered
            .empowered_items
            .contains(&key.item_id)
        {
            host.azerite_empowered.viewed.insert(key);
        }
    }
    Ok(0)
}
