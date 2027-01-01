//! R60 shared GameMode record selection. Rows are host input, never fabricated.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn modern_profile() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

/// Classic clients with the documented current-mode getters. Wrath has neither.
pub fn classic_profile() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    )
}

pub fn cvar_set_callback(state: &mut LuaState, name: &str) -> LuaResult<()> {
    let current_game_mode = name.eq_ignore_ascii_case("currentGameMode");
    if current_game_mode && (modern_profile() || classic_profile()) {
        if modern_profile() {
            borrow_state_mut(state)?
                .game_rules
                .display
                .clear_realm_list();
        }
        // R88ak applicability is INFERRED on the Mists 5.5.4.70268, Era and Anniversary caches.
        // Synchronous dispatch timing remains simulator policy.
        dispatch_event_now(state, "GAME_MODE_DISPLAY_INFO_UPDATED", &[])?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn characterless_login(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.game_rules.characterless_login_active;
    state.push(Val::Bool(active));
    Ok(1)
}
