//! `C_ProfSpecs.GetStateForTab` (WM87, Retail 12.1.5 build 70688).

use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const USAGE: &str = "Usage: local tabInfo = C_ProfSpecs.GetStateForTab(tabTreeID, configID)";
/// `Enum.ProfessionsSpecTabState.Locked`, the native state without a tab relation.
const TAB_STATE_LOCKED: i32 = 0;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // PTR 70493 ProfessionsSpecializationsTemplates.lua:144 consumes this API.
    // Same contract as Retail WM87; INFERRED for PTR pending native evidence.
    // Forever ProfessionSpecUIDocumentation.lua declares it byte-identically.
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) || !cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_ProfSpecs")?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "CanUnlockTab", can_unlock_tab)?;
    table_set_rust_fn_static(state, namespace, "GetStateForTab", get_state_for_tab)
}

fn read_id_argument(state: &LuaState, index: i32) -> LuaResult<i32> {
    super::helpers::read_untainted_signed32_argument(state, index, "GetStateForTab", USAGE)
}

/// UNKNOWN (WM87): the simulator has no trait-configuration identity, so the
/// validated configID selects nothing; supplied tab states stand for the
/// player's profession configuration. An unsupplied tree is native Locked.
fn supplied_tab_state(sim: &SimState, tree_id: i32) -> i32 {
    u32::try_from(tree_id)
        .ok()
        .and_then(|tree| sim.profession_spec_inputs.tab_states.get(&tree))
        .copied()
        .unwrap_or(TAB_STATE_LOCKED)
}

fn get_state_for_tab(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = read_id_argument(state, 1)?;
    read_id_argument(state, 2)?;
    let tab_state = supplied_tab_state(&*borrow_state(state)?, tree_id);
    state.push(Val::Num(f64::from(tab_state)));
    Ok(1)
}

// ProfessionSpecUIDocumentation.lua:27; ProfessionSpecConstantsDocumentation.lua:53 defines Unlockable=2.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn can_unlock_tab(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let tree = i32::from_stack(state, 1)?;
    let _config = i32::from_stack(state, 2)?;
    let allowed = supplied_tab_state(&*borrow_state(state)?, tree)
        == super::c_prof_specs_reminders::TAB_STATE_UNLOCKABLE;
    state.push(Val::Bool(allowed));
    Ok(1)
}
