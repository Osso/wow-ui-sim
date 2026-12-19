//! Scenario-backed dual-specialization lifecycle for Camelot.

use crate::c_api::forever_talents::{ForeverTalentState, LoadedTraitConfig};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::talent_state::TalentState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

// WM99: flags of the loaded combat config records, separate from the active tab.
const PRIMARY_FOR_SPEC: u32 = 1;
const SECONDARY_FOR_SPEC: u32 = 8;

impl ForeverTalentState {
    pub(crate) fn combat_config_id_for_group(&self, group: i32) -> Option<i32> {
        let flag = if group == 1 {
            PRIMARY_FOR_SPEC
        } else {
            SECONDARY_FOR_SPEC
        };
        self.loaded_configs
            .iter()
            .find(|config| config.is_combat && config.combat_flags & flag != 0)
            .map(|config| config.id)
    }

    #[cfg(feature = "client-wowforever")]
    pub(crate) fn spec_group_count(&self) -> u32 {
        1 + u32::from(self.combat_config_id_for_group(2).is_some_and(|id| id > 0))
    }
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "SetActiveSpecGroup", set_active_spec_group)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSecondarySpecConfig", supply_secondary_config)
}

fn supply_secondary_config(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    configure_secondary(&mut borrow_state_mut(state)?.talents, config_id)?;
    dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])?;
    Ok(0)
}

fn configure_secondary(talents: &mut TalentState, config_id: i32) -> LuaResult<()> {
    talents.seed_camelot_primary_config();
    if config_id <= 0 || talents.forever.combat_config_id_for_group(1) == Some(config_id) {
        return Err(runtime_error(
            "SetSecondarySpecConfig requires a distinct positive ID",
        ));
    }
    if talents.forever.current_group == 1 {
        return Err(runtime_error(
            "cannot replace the active secondary spec config",
        ));
    }
    talents
        .forever
        .loaded_configs
        .retain(|row| row.combat_flags & SECONDARY_FOR_SPEC == 0);
    talents.forever.loaded_configs.push(LoadedTraitConfig {
        id: config_id,
        is_combat: true,
        combat_flags: SECONDARY_FOR_SPEC,
    });
    talents.ensure_config_state(config_id);
    Ok(())
}

fn set_active_spec_group(state: &mut LuaState) -> LuaResult<u32> {
    let group = i32::from_stack(state, 1)?;
    let change = activate_group(&mut borrow_state_mut(state)?.talents, group);
    if let Some((previous, config)) = change {
        dispatch_event_now(
            state,
            "ACTIVE_TALENT_GROUP_CHANGED",
            &[Val::Num(group.into()), Val::Num(previous as f64)],
        )?;
        dispatch_event_now(
            state,
            "ACTIVE_COMBAT_CONFIG_CHANGED",
            &[Val::Num(config.into())],
        )?;
        dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])?;
    }
    Ok(0)
}

fn activate_group(talents: &mut TalentState, group: i32) -> Option<(usize, i32)> {
    if !matches!(group, 1 | 2) || !talents.can_change_talents {
        return None;
    }
    let previous = talents.forever.current_group + 1;
    if previous == group as usize {
        return None;
    }
    let config = talents
        .forever
        .combat_config_id_for_group(group)
        .filter(|&id| id > 0)?;
    talents.switch_to_loadout(talents.active_spec_id, config);
    talents.forever.current_group = group as usize - 1;
    Some((previous, config))
}
