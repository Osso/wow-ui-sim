//! C_MountJournal namespace.

use crate::c_api::mount_summon;
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::lua_api::globals::font_strings_collection::mount_journal::displayed_mount;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_get_displayed_info;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_get_ids;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_get_info_by_id;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_get_info_extra_by_id;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_get_is_favorite;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_set_is_favorite;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::mount_set_search;
#[cfg(modern_retail_api)]
pub(crate) use sim_frames::lua_api::globals::font_strings_collection::mount_journal::push_mount_extra;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::register_mount_counts;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::register_mount_fanfare_stubs;
use sim_frames::lua_api::globals::font_strings_collection::mount_journal::register_mount_filter_stubs;

use super::set_global_val;

fn register_mount_info(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = tb
        .set_function("GetDisplayedMountInfo", mount_get_displayed_info)?
        .set_function("GetMountInfoByID", mount_get_info_by_id)?
        .set_function("GetMountInfoExtraByID", mount_get_info_extra_by_id)?;
    #[cfg(modern_retail_api)]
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
        .set_function(
            "GetMountAllCreatureDisplayInfoByID",
            crate::c_api::c_mount_spell_lookup::mount_all_displays,
        )?
        .set_function(
            "GetDisplayedMountAllCreatureDisplayInfo",
            crate::c_api::c_mount_spell_lookup::displayed_mount_all_displays,
        )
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
    #[cfg(modern_retail_api)]
    let tb = crate::c_api::scenario_observations::mount_equipment::register(tb)?;
    #[cfg(not(modern_retail_api))]
    let tb = tb
        .set_function("GetAppliedMountEquipmentID", |_state| Ok(0))?
        .set_function("IsItemMountEquipment", |state| false.into_stack(state))?
        .set_function("IsMountEquipmentApplied", |state| false.into_stack(state))?;
    crate::c_api::collections_availability::register_mount_equipment_available(tb)
}

fn register_mount_favorite_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = tb.set_function(
        "GetMountLink",
        crate::c_api::c_mount_spell_lookup::get_mount_link,
    )?;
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
        .set_function("Dismiss", mount_summon::dismiss)?
        .set_function("SetSearch", mount_set_search)?
        .set_function("GetDynamicFlightModeSpellID", |state| {
            (0i32).into_stack(state)
        })?
        .set_function("PickupDynamicFlightMode", |_state| Ok(0))?
        .set_function("SwapDynamicFlightMode", |_state| Ok(0))
}

fn mount_summon_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let requested_id = u32::from_stack(state, 1)?;
    mount_summon::summon_by_id(state, requested_id)?;
    Ok(0)
}

pub fn register_rilua_mount_journal(lua: &mut rilua::Lua) -> LuaResult<()> {
    let tb = TableBuilder::new(lua.state_mut());
    let tb = register_mount_counts(tb)?;
    let tb = register_mount_info(tb)?;
    let tb = register_mount_stubs(tb)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let tb = crate::c_api::journal_collected::register_dragonriding_mounts(tb)?;
    #[cfg(not(feature = "client-wrath"))]
    let tb = crate::c_api::mount_pickup::register(tb)?;
    let t = tb.build();
    set_global_val(lua.state_mut(), "C_MountJournal", t);
    Ok(())
}
