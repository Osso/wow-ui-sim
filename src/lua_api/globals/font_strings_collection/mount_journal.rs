//! C_MountJournal namespace.

use crate::lua_api::client_events;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

use super::set_global_val;

fn mount_matches_search(mount: &crate::lua_api::state_types::MountData, search_text: &str) -> bool {
    search_text.is_empty() || mount.name.to_lowercase().contains(search_text)
}

fn displayed_mount_count(st: &crate::lua_api::state::SimState) -> i32 {
    st.world
        .mounts
        .iter()
        .filter(|mount| mount_matches(st, mount))
        .count() as i32
}

pub(crate) fn displayed_mount(
    st: &crate::lua_api::state::SimState,
    index: i32,
) -> Option<&crate::lua_api::state_types::MountData> {
    if index <= 0 {
        return None;
    }
    let i = (index - 1) as usize;
    st.world
        .mounts
        .iter()
        .filter(|mount| mount_matches(st, mount))
        .nth(i)
}

fn displayed_mount_snapshot(
    st: &crate::lua_api::state::SimState,
    index: i32,
) -> Option<MountInfoSnapshot> {
    displayed_mount(st, index).map(|mount| MountInfoSnapshot::from_state(st, mount))
}

fn push_mount_info(state: &mut LuaState, info: &MountInfoSnapshot) -> u32 {
    let name_val = create_string(state, &info.name);
    state.push(name_val);
    state.push(Val::Num(info.spell_id));
    state.push(Val::Num(info.icon));
    state.push(Val::Bool(info.is_active));
    state.push(Val::Bool(info.is_usable));
    state.push(Val::Num(info.source_type));
    state.push(Val::Bool(info.is_favorite));
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Bool(info.is_collected));
    state.push(Val::Num(info.mount_id));
    12
}

fn register_mount_counts(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("GetNumMounts", |state| {
        let count = borrow_state(state)?.world.mounts.len() as i32;
        count.into_stack(state)
    })?
    .set_function("GetNumDisplayedMounts", |state| {
        let count = {
            let st = borrow_state(state)?;
            displayed_mount_count(&st)
        };
        count.into_stack(state)
    })?
    .set_function("GetDisplayedMountID", |state| {
        let index = i32::from_stack(state, 1)?;
        let mount_id = {
            let st = borrow_state(state)?;
            displayed_mount(&st, index).map(|mount| mount.mount_id as f64)
        };
        match mount_id {
            Some(id) => id.into_stack(state),
            None => Ok(0),
        }
    })
}

struct MountInfoSnapshot {
    name: String,
    spell_id: f64,
    icon: f64,
    is_active: bool,
    is_favorite: bool,
    is_usable: bool,
    is_collected: bool,
    source_type: f64,
    mount_id: f64,
}

impl MountInfoSnapshot {
    fn from_state(
        st: &crate::lua_api::state::SimState,
        m: &crate::lua_api::state_types::MountData,
    ) -> Self {
        Self {
            name: m.name.clone(),
            spell_id: m.spell_id as f64,
            icon: m.icon as f64,
            is_active: st.world.active_mount_id == Some(m.mount_id),
            is_favorite: st.world.favorite_mounts.contains(&m.mount_id),
            is_usable: m.is_usable,
            is_collected: m.is_collected,
            source_type: m.source_type as f64,
            mount_id: m.mount_id as f64,
        }
    }

    fn push(self, state: &mut LuaState) -> u32 {
        push_mount_info(state, &self)
    }
}

fn mount_get_displayed_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let snapshot = {
        let st = borrow_state(state)?;
        displayed_mount_snapshot(&st, index)
    };
    let Some(snapshot) = snapshot else {
        return Ok(0);
    };
    Ok(snapshot.push(state))
}

fn mount_get_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let mount_id = u32::from_stack(state, 1)?;
    let snapshot = {
        let st = borrow_state(state)?;
        st.world
            .mounts
            .iter()
            .find(|m| m.mount_id == mount_id)
            .map(|mount| MountInfoSnapshot::from_state(&st, mount))
    };
    let Some(snapshot) = snapshot else {
        return Ok(0);
    };
    Ok(snapshot.push(state))
}

fn mount_get_info_extra_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let mount_id = u32::from_stack(state, 1)?;
    let info = {
        let st = borrow_state(state)?;
        st.world
            .mounts
            .iter()
            .find(|m| m.mount_id == mount_id)
            .map(|m| {
                (
                    m.mount_type as f64,
                    m.source_text.clone(),
                    m.lore_text.clone(),
                )
            })
    };
    push_mount_extra(state, info)
}

pub(crate) fn push_mount_extra(
    state: &mut LuaState,
    info: Option<(f64, String, String)>,
) -> LuaResult<u32> {
    let Some((mount_type, source_text, lore_text)) = info else {
        return Ok(0);
    };
    let lore = create_string(state, &lore_text);
    let source = create_string(state, &source_text);
    state.push(Val::Num(0.0));
    state.push(lore);
    state.push(source);
    state.push(Val::Bool(false));
    state.push(Val::Num(mount_type));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    Ok(9)
}

fn register_mount_info(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = tb
        .set_function("GetDisplayedMountInfo", mount_get_displayed_info)?
        .set_function("GetMountInfoByID", mount_get_info_by_id)?
        .set_function("GetMountInfoExtraByID", mount_get_info_extra_by_id)?;
    #[cfg(feature = "retail-12-1-5")]
    let tb = tb.set_function(
        "GetDisplayedMountInfoExtra",
        crate::c_api::c_mount_spell_lookup::displayed_mount_extra,
    )?;
    crate::c_api::journal_collected::register_has_displayable_mount(tb)
}

fn register_mount_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = register_mount_id_stubs(tb)?;
    let tb = register_mount_equipment_stubs(tb)?;
    let tb = register_mount_fanfare_stubs(tb)?;
    let tb = register_mount_filter_stubs(tb)?;
    let tb = register_mount_favorite_stubs(tb)?;
    register_mount_action_stubs(tb)
}

fn register_mount_id_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("GetMountIDs", mount_get_ids)?
        .set_function("GetMountAllCreatureDisplayInfoByID", |state| {
            create_table(state).into_stack(state)
        })
}

fn mount_get_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = {
        let st = borrow_state(state)?;
        st.world
            .mounts
            .iter()
            .map(|mount| mount.mount_id as f64)
            .collect::<Vec<_>>()
    };
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        return Ok(0);
    };
    for (index, mount_id) in ids.into_iter().enumerate() {
        if let Some(array) = state.gc.tables.get_mut(table_ref) {
            let _ = array.raw_set(
                Val::Num(index as f64 + 1.0),
                Val::Num(mount_id),
                &state.gc.string_arena,
            );
        }
        state.gc.barrier_back(table_ref);
    }
    table.into_stack(state)
}

fn register_mount_equipment_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = tb
        .set_function("AreMountEquipmentEffectsSuppressed", |state| {
            false.into_stack(state)
        })?
        .set_function(
            "GetMountEquipmentUnlockLevel",
            crate::c_api::collections_availability::mount_equipment_unlock_level,
        )?;
    #[cfg(feature = "retail-12-1-5")]
    let tb = crate::c_api::scenario_observations::mount_equipment::register(tb)?;
    #[cfg(not(feature = "retail-12-1-5"))]
    let tb = tb
        .set_function("GetAppliedMountEquipmentID", |_state| Ok(0))?
        .set_function("IsItemMountEquipment", |state| false.into_stack(state))?
        .set_function("IsMountEquipmentApplied", |state| false.into_stack(state))?;
    crate::c_api::collections_availability::register_mount_equipment_available(tb)
}

fn register_mount_fanfare_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("ClearRecentFanfares", |_state| Ok(0))?
        .set_function("ClearFanfare", |_state| Ok(0))?
        .set_function("NeedsFanfare", |state| false.into_stack(state))?
        .set_function("GetNumMountsNeedingFanfare", |state| {
            (0i32).into_stack(state)
        })
}

fn register_mount_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = tb.set_function("IsDragonridingUnlocked", |state| false.into_stack(state))?;
    if modeled_mount_filters() {
        return register_modeled_mount_filters(tb);
    }
    let tb = tb
        .set_function("IsValidSourceFilter", |state| true.into_stack(state))?
        .set_function("IsValidTypeFilter", |state| true.into_stack(state))?;
    let tb = register_collected_filter_stubs(tb)?;
    let tb = register_default_filter_stubs(tb)?;
    let tb = register_source_filter_stubs(tb)?;
    register_type_filter_stubs(tb)
}

fn modeled_mount_filters() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

fn only_collected(st: &crate::lua_api::state::SimState) -> bool {
    st.cvars.get("onlyShowCollectedItemsInJournal").as_deref() == Some("1")
}

fn register_modeled_mount_filters(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = register_mount_filter_validity(tb)?;
    let tb = register_mount_filter_reads(tb)?;
    let tb = register_mount_filter_writes(tb)?;
    // Forever MountJournalDocumentation.lua:546–552; INFERRED same bulk mask.
    tb.set_function("SetAllTypeFilters", |state| {
        let checked = bool::from_stack(state, 1)?;
        update_mount_filters(state, |f| f.all_types(checked))
    })
}

fn register_mount_filter_validity(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsValidSourceFilter", |state| {
        let index = i32::from_stack(state, 1)?;
        let valid = borrow_state(state)?.world.mount_filters.valid_source(index);
        valid.into_stack(state)
    })?
    .set_function("IsValidTypeFilter", |state| {
        crate::c_api::mount_filters::MountFilters::valid_type(i32::from_stack(state, 1)?)
            .into_stack(state)
    })
}

fn register_mount_filter_reads(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsUsingDefaultFilters", |state| {
        let sim = borrow_state(state)?;
        let value = sim.world.mount_filters.is_default(only_collected(&sim));
        drop(sim);
        value.into_stack(state)
    })?
    .set_function("GetCollectedFilterSetting", |state| {
        let index = i32::from_stack(state, 1)?;
        let value = borrow_state(state)?.world.mount_filters.collected(index);
        value.into_stack(state)
    })?
    .set_function("IsSourceChecked", |state| {
        let index = i32::from_stack(state, 1)?;
        let value = borrow_state(state)?.world.mount_filters.source(index);
        value.into_stack(state)
    })?
    .set_function("IsTypeChecked", |state| {
        let index = i32::from_stack(state, 1)?;
        let value = borrow_state(state)?.world.mount_filters.mount_type(index);
        value.into_stack(state)
    })
}

fn register_mount_filter_writes(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = tb
        .set_function("SetDefaultFilters", |state| {
            let collected_only = {
                let sim = borrow_state(state)?;
                only_collected(&sim)
            };
            update_mount_filters(state, |filters| filters.reset(collected_only))
        })?
        .set_function("SetCollectedFilterSetting", |state| {
            let index = i32::from_stack(state, 1)?;
            let checked = bool::from_stack(state, 2)?;
            if !(0..4).contains(&index) {
                return Err(rilua::runtime_error(
                    "SetCollectedFilterSetting: invalid filter index",
                ));
            }
            update_mount_filters(state, |f| f.set_collected(index, checked))
        })?
        .set_function("SetSourceFilter", |state| {
            let index = i32::from_stack(state, 1)?;
            let checked = bool::from_stack(state, 2)?;
            update_mount_filters(state, |f| f.set_source(index, checked))
        })?
        .set_function("SetAllSourceFilters", |state| {
            let checked = bool::from_stack(state, 1)?;
            update_mount_filters(state, |f| f.all_sources(checked))
        })?;
    register_mount_type_filter_write(tb)
}

fn register_mount_type_filter_write(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("SetTypeFilter", |state| {
        let index = i32::from_stack(state, 1)?;
        let checked = bool::from_stack(state, 2)?;
        if !crate::c_api::mount_filters::MountFilters::valid_type(index) {
            return Err(rilua::runtime_error(format!(
                "Invalid mount type filter set: {index}"
            )));
        }
        update_mount_filters(state, |f| f.set_type(index, checked))
    })
}

fn update_mount_filters(
    state: &mut LuaState,
    change: impl FnOnce(&mut crate::c_api::mount_filters::MountFilters),
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let before = displayed_mount_ids(&sim);
    change(&mut sim.world.mount_filters);
    let changed = before != displayed_mount_ids(&sim);
    drop(sim);
    if changed {
        signal_search_updated(state)?;
    }
    Ok(0)
}

/// The retail-line journal refreshes its list during the call that changed it.
fn signal_search_updated(state: &mut LuaState) -> LuaResult<()> {
    if modeled_mount_filters() {
        client_events::signal(state, "MOUNT_JOURNAL_SEARCH_UPDATED", &[])?;
    }
    Ok(())
}

fn displayed_mount_ids(st: &crate::lua_api::state::SimState) -> Vec<u32> {
    st.world
        .mounts
        .iter()
        .filter(|m| mount_matches(st, m))
        .map(|m| m.mount_id)
        .collect()
}

fn mount_matches(
    st: &crate::lua_api::state::SimState,
    mount: &crate::lua_api::state_types::MountData,
) -> bool {
    if !mount_matches_search(mount, &st.world.mount_search_text) {
        return false;
    }
    if !modeled_mount_filters() {
        return true;
    }
    let f = &st.world.mount_filters;
    let collected = if mount.is_collected { 1 } else { 2 };
    // INFERRED: unowned mounts belong to Not Collected even when unsummonable.
    let unusable = !mount.is_usable
        && (mount.is_collected || crate::client_profile::ACTIVE.uses_retail_model());
    if !f.collected(collected) || (unusable && !f.collected(3)) {
        return false;
    }
    let source = crate::c_api::mount_filters::MountFilters::source_index(mount.source_type);
    f.source(source) && f.mount_type(mount.filter_type)
}

fn register_collected_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("GetCollectedFilterSetting", |state| true.into_stack(state))?
        .set_function("SetCollectedFilterSetting", |_state| Ok(0))
}

fn register_default_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsUsingDefaultFilters", |state| true.into_stack(state))?
        .set_function("SetDefaultFilters", |_state| Ok(0))
}

fn register_source_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsSourceChecked", |state| false.into_stack(state))?
        .set_function("SetSourceFilter", |_state| Ok(0))?
        .set_function("SetAllSourceFilters", |_state| Ok(0))
}

fn register_type_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsTypeChecked", |state| false.into_stack(state))?
        .set_function("SetTypeFilter", |_state| Ok(0))
}

fn register_mount_favorite_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    let tb = tb.set_function(
        "GetMountLink",
        crate::c_api::c_mount_spell_lookup::get_mount_link,
    )?;
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    let tb = tb.set_function("GetMountLink", |state| {
        state.push(Val::Nil);
        Ok(1)
    })?;
    tb.set_function("GetIsFavorite", mount_get_is_favorite)?
        .set_function("SetIsFavorite", mount_set_is_favorite)?
        .set_function(
            "GetMountUsabilityByID",
            crate::c_api::mount_usability::get_mount_usability_by_id,
        )
}

fn register_mount_action_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("Summon", |_state| Ok(0))?
        .set_function("SummonByID", mount_summon_by_id)?
        .set_function("Dismiss", mount_dismiss)?
        .set_function("SetSearch", mount_set_search)?
        .set_function("GetDynamicFlightModeSpellID", |state| {
            (0i32).into_stack(state)
        })?
        .set_function("PickupDynamicFlightMode", |_state| Ok(0))?
        .set_function("SwapDynamicFlightMode", |_state| Ok(0))
}

fn mount_id_from_display_index(st: &crate::lua_api::state::SimState, index: i32) -> Option<u32> {
    displayed_mount(st, index)
        .filter(|mount| mount.is_collected)
        .map(|mount| mount.mount_id)
}

fn mount_get_is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let result = {
        let st = borrow_state(state)?;
        let mount_id = mount_id_from_display_index(&st, index);
        let is_favorite = mount_id
            .map(|id| st.world.favorite_mounts.contains(&id))
            .unwrap_or(false);
        let can_favorite = mount_id.is_some();
        (is_favorite, can_favorite)
    };
    result.into_stack(state)
}

fn mount_set_is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let is_favorite = bool::from_stack(state, 2)?;
    let changed = {
        let mut st = borrow_state_mut(state)?;
        let Some(mount_id) = mount_id_from_display_index(&st, index) else {
            return Ok(0);
        };
        if is_favorite {
            st.world.favorite_mounts.insert(mount_id)
        } else {
            st.world.favorite_mounts.remove(&mount_id)
        }
    };
    if changed {
        dispatch_event_now(state, "MOUNT_JOURNAL_SEARCH_UPDATED", &[])?;
    }
    Ok(0)
}

fn mount_summon_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let requested_id = u32::from_stack(state, 1)?;
    summon_mount_by_id(state, requested_id)?;
    Ok(0)
}

pub(crate) fn summon_mount_by_id(state: &mut LuaState, requested_id: u32) -> LuaResult<bool> {
    let target = {
        let sim = borrow_state(state)?;
        sim.world
            .mounts
            .iter()
            .filter(|mount| {
                mount.is_collected
                    && mount.is_usable
                    && if requested_id == 0 {
                        sim.world.favorite_mounts.contains(&mount.mount_id)
                    } else {
                        mount.mount_id == requested_id
                    }
            })
            .map(|mount| mount.mount_id)
            .min()
    };
    if let Some(target) = target {
        set_player_mount(state, Some(target))?;
        return Ok(true);
    }
    Ok(false)
}

/// The end of a cast of a mount spell: the same as `C_MountJournal.SummonByID`. Another spell does
/// nothing.
pub(crate) fn finish_mount_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let mount_id = mount_id_of_spell(&*borrow_state(state)?, spell_id);
    if let Some(mount_id) = mount_id {
        summon_mount_by_id(state, mount_id)?;
    }
    Ok(())
}

pub(crate) fn mount_id_of_spell(
    sim: &crate::lua_api::state::SimState,
    spell_id: u32,
) -> Option<u32> {
    let mut mounts = sim.world.mounts.iter();
    mounts
        .find(|mount| mount.spell_id == spell_id)
        .map(|mount| mount.mount_id)
}

/// Dismount if this mount is the active one, and tell whether it was. VERIFIED on Retail and Mists
/// (clean room answer 305, item 1): the client makes this test before a cast by name and before a
/// spell of an action slot, and then it does not cast. INFERRED on the other clients and for the
/// mount action of a slot.
pub(crate) fn dismiss_if_active(state: &mut LuaState, mount_id: Option<u32>) -> LuaResult<bool> {
    let is_active = {
        let sim = borrow_state(state)?;
        mount_id.is_some() && sim.world.active_mount_id == mount_id && sim.player.movement.mounted
    };
    if is_active {
        set_player_mount(state, None)?;
    }
    Ok(is_active)
}

pub(crate) fn mount_dismiss(state: &mut LuaState) -> LuaResult<u32> {
    set_player_mount(state, None)?;
    Ok(0)
}

fn set_player_mount(state: &mut LuaState, mount_id: Option<u32>) -> LuaResult<()> {
    let journal_changed = {
        let mut sim = borrow_state_mut(state)?;
        let mounted = mount_id.is_some();
        let journal_changed = sim.world.active_mount_id != mount_id;
        if !journal_changed && sim.player.movement.mounted == mounted {
            return Ok(());
        }
        sim.world.active_mount_id = mount_id;
        sim.player.movement.mounted = mounted;
        journal_changed
    };
    dispatch_event_now(state, "PLAYER_MOUNT_DISPLAY_CHANGED", &[])?;
    if journal_changed {
        let companion_type = create_string(state, "MOUNT");
        dispatch_event_now(state, "COMPANION_UPDATE", &[companion_type])?;
        // INFERRED: the pinned Journal refreshes only equipment for the player
        // display event; its model-scene observer also refreshes the button.
        dispatch_event_now(state, "UI_MODEL_SCENE_INFO_UPDATED", &[])?;
    }
    Ok(())
}

fn mount_set_search(state: &mut LuaState) -> LuaResult<u32> {
    let search_text = Option::<String>::from_stack(state, 1)?
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let mut sim = borrow_state_mut(state)?;
    let before = displayed_mount_ids(&sim);
    sim.world.mount_search_text = search_text;
    let changed = before != displayed_mount_ids(&sim);
    drop(sim);
    if changed {
        signal_search_updated(state)?;
    }
    Ok(0)
}

pub fn register_rilua_mount_journal(lua: &mut rilua::Lua) -> LuaResult<()> {
    let tb = TableBuilder::new(lua.state_mut());
    let tb = register_mount_counts(tb)?;
    let tb = register_mount_info(tb)?;
    let tb = register_mount_stubs(tb)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let tb = crate::c_api::journal_collected::register_dragonriding_mounts(tb)?;
    #[cfg(collections_api)]
    let tb = crate::c_api::mount_pickup::register(tb)?;
    let t = tb.build();
    set_global_val(lua.state_mut(), "C_MountJournal", t);
    Ok(())
}
