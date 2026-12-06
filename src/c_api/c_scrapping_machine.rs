//! Pending scrapping selection, using owned bag locations and supplied eligibility.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::{real::cursor_model, state_backed_queries::dispatch_event_now};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, HashSet};

#[derive(Default)]
pub(crate) struct ScrappingSelection {
    spell_id: u32,
    eligible: HashSet<u32>,
    slots: BTreeMap<u32, (i32, i32, u32)>,
    active: Option<u32>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_ScrappingMachineUI")?;
    for (name, func) in [
        ("CloseScrappingMachine", remove_all as rilua::RustFn),
        ("RemoveAllScrapItems", remove_all),
        ("ValidateScrappingList", validate_selection),
        ("HasScrappableItems", has_scrappable_items),
        ("GetScrappingMachineName", machine_name),
        (
            "GetCurrentPendingScrapItemLocationByIndex",
            pending_item_location,
        ),
        ("GetScrapSpellID", get_spell),
        ("RemoveItemToScrap", remove_slot),
        ("DropPendingScrapItemFromCursor", drop_cursor),
        ("ScrapItems", scrap_items),
        ("RemoveCurrentScrappingItem", remove_current),
    ] {
        table_set_rust_fn_static(state, namespace, name, func)?;
    }
    Ok(())
}

fn changed(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "SCRAPPING_MACHINE_PENDING_ITEM_CHANGED", &[])?;
    Ok(0)
}

fn remove_all(state: &mut LuaState) -> LuaResult<u32> {
    let had_items = {
        let mut sim = borrow_state_mut(state)?;
        let selection = &mut sim.scrapping_selection;
        let had_items = !selection.slots.is_empty();
        selection.slots.clear();
        selection.active = None;
        had_items
    };
    if had_items { changed(state) } else { Ok(0) }
}

fn validate_selection(state: &mut LuaState) -> LuaResult<u32> {
    let stale = {
        let sim = borrow_state(state)?;
        sim.scrapping_selection
            .slots
            .iter()
            .filter_map(|(&index, &(bag, slot, id))| {
                (!sim
                    .bag_items
                    .get(&(bag, slot))
                    .is_some_and(|item| item.item_id == id))
                .then_some(index)
            })
            .collect::<Vec<_>>()
    };
    for index in stale {
        remove_index(state, index)?;
    }
    Ok(0)
}

fn has_scrappable_items(state: &mut LuaState) -> LuaResult<u32> {
    let has = !borrow_state(state)?.scrapping_selection.slots.is_empty();
    state.push(Val::Bool(has));
    Ok(1)
}

fn pending_item_location(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let location = borrow_state(state)?
        .scrapping_selection
        .slots
        .get(&index)
        .copied();
    if let Some((bag, slot, _)) = location {
        let location =
            super::c_cursor::item_location_val(state, CursorItemOrigin::Bag { bag, slot });
        state.push(location);
        Ok(1)
    } else {
        Ok(0)
    }
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        builder
            .set_function("SetScrappingMachineName", set_machine_name)?
            .set_function("SetScrappingMachineSpellID", set_spell)?
            .set_function("SetScrappingMachineItemEligible", set_eligible)?
            .set_function("GetCurrentScrappingIndex", current_index)
    } else {
        Ok(builder)
    }
}

fn set_machine_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.scrapping_machine_name = name;
    Ok(0)
}

fn machine_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?.scrapping_machine_name.clone();
    let value = create_string(state, &name);
    state.push(value);
    Ok(1)
}

fn set_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.scrapping_selection.spell_id = id;
    Ok(0)
}

fn get_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.scrapping_selection.spell_id;
    state.push(Val::Num(id.into()));
    Ok(1)
}

fn set_eligible(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if enabled {
        sim.scrapping_selection.eligible.insert(id);
    } else {
        sim.scrapping_selection.eligible.remove(&id);
    }
    Ok(0)
}

fn current_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = borrow_state(state)?.scrapping_selection.active;
    state.push(index.map_or(Val::Nil, |index| Val::Num(index.into())));
    Ok(1)
}

fn remove_slot(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    remove_index(state, index)
}

fn remove_index(state: &mut LuaState, index: u32) -> LuaResult<u32> {
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        let selection = &mut sim.scrapping_selection;
        let removed = selection.slots.remove(&index).is_some();
        if selection.active == Some(index) {
            selection.active = selection.slots.keys().next().copied();
        }
        removed
    };
    if removed {
        dispatch_event_now(
            state,
            "SCRAPPING_MACHINE_ITEM_REMOVED",
            &[Val::Num(index.into())],
        )?;
        changed(state)
    } else {
        Ok(0)
    }
}

fn eligible_cursor(state: &LuaState, index: u32) -> LuaResult<Option<(i32, i32, u32)>> {
    let sim = borrow_state(state)?;
    let Some(CursorInfo::Item {
        origin: CursorItemOrigin::Bag { bag, slot },
        item_id,
        ..
    }) = sim.cursor_item
    else {
        return Ok(None);
    };
    let selection = &sim.scrapping_selection;
    let eligible = index < 9
        && selection.eligible.contains(&item_id)
        && !selection.slots.contains_key(&index)
        && !selection
            .slots
            .values()
            .any(|&(b, s, _)| (b, s) == (bag, slot));
    Ok(eligible.then_some((bag, slot, item_id)))
}

fn drop_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some((bag, slot, id)) = eligible_cursor(state, index)? else {
        return Ok(0);
    };
    if !super::container_inventory::restore_cursor_to_empty_bag_slot(state, bag, slot)? {
        return Ok(0);
    }
    borrow_state_mut(state)?
        .scrapping_selection
        .slots
        .insert(index, (bag, slot, id));
    cursor_model::clear(state)?;
    cursor_model::legacy_changed(state);
    dispatch_event_now(
        state,
        "SCRAPPING_MACHINE_ITEM_ADDED",
        &[Val::Num(index.into())],
    )?;
    changed(state)
}

fn scrap_items(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let selection = &mut sim.scrapping_selection;
    if selection.active.is_none() {
        selection.active = selection.slots.keys().next().copied();
    }
    Ok(0)
}

fn remove_current(state: &mut LuaState) -> LuaResult<u32> {
    let index = borrow_state(state)?.scrapping_selection.active;
    if let Some(index) = index {
        remove_index(state, index)
    } else {
        Ok(0)
    }
}
