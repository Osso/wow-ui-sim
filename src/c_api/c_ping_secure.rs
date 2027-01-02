//! `C_PingSecure` callback slots, radial-frame creation, error display and sends.
//!
//! Retail 12.1.5 (WM38, WM38F, WM47, WM51) refuses tainted callers of every
//! member before reading arguments, creates the radial frame once, dispatches
//! `PING_SYSTEM_ERROR`, selects UI receivers and sends pings. Earlier epochs
//! keep callback storage and a no-op `CreateFrame`. Forever models selected
//! members on the secure namespace, following its pinned declaration; the
//! runtime semantics of those members are inferred from Retail and its consumers.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::create_frame::helpers_shared::create_frame_instance;
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::c_api::c_ping_secure::clear_pending_ping_off_screen_callback;
use sim_social::c_api::c_ping_secure::display_error;
use sim_social::c_api::c_ping_secure::is_retail_12_1_5;
use sim_social::c_api::c_ping_secure::notify_radial_wheel_created;
use sim_social::c_api::c_ping_secure::place_radial_frame;
use sim_social::c_api::c_ping_secure::register_callback_setters;
use sim_social::c_api::c_ping_secure::register_forever_public_members;
use sim_social::c_api::c_ping_secure::register_macro_ping;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_ping_secure::register_ping_target_options;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_ping_secure::toggle_ping_listener;

mod burst;
mod eligibility;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_actions;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_world;
mod sends;
mod targeting;

pub use burst::{PingBurst, PingCooldownInterval};
pub use sends::PingPendingTarget;

pub(crate) fn register_c_ping_secure_surface(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        let ping = ensure_namespace(state, "C_Ping")?;
        table_set_rust_fn_static(state, ping, "TogglePingListener", toggle_ping_listener)?;
    }
    #[cfg(modern_retail_api)]
    register_ping_target_options(state)?;
    let forever = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
    let table_ref = if is_retail_12_1_5() || forever {
        super::ensure_secure_namespace(state, "C_PingSecure")?
    } else {
        ensure_namespace(state, "C_PingSecure")?
    };
    table_set_rust_fn_static(state, table_ref, "CreateFrame", create_frame)?;
    register_callback_setters(state, table_ref)?;
    if is_retail_12_1_5() {
        register_macro_ping(state)?;
        sends::register(state, table_ref)?;
        targeting::register(state, table_ref)?;
        table_set_rust_fn_static(state, table_ref, "DisplayError", display_error)
    } else if forever {
        register_forever_public_members(state)?;
        register_forever_members(state, table_ref)
    } else {
        table_set_rust_fn_static(
            state,
            table_ref,
            "ClearPendingPingOffScreenCallback",
            clear_pending_ping_off_screen_callback,
        )
    }
}

// Forever 70707 PingManagerSecureDocumentation.lua:11,21,32,49,113.
fn register_forever_members(
    state: &mut LuaState,
    table: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    sends::register_pending_and_unit(state, table)?;
    #[cfg(feature = "client-wowforever")]
    {
        forever_actions::register(state, table)?;
        forever_world::register(state, table)?;
    }
    table_set_rust_fn_static(
        state,
        table,
        "GetTargetPingReceiver",
        targeting::get_target_ping_receiver,
    )?;
    table_set_rust_fn_static(state, table, "DisplayError", display_error)
}

/// WM38F: an unnamed native frame is created once, stored, then announced
/// synchronously to the installed radial callback; repeats are no-ops.
fn create_frame(state: &mut LuaState) -> LuaResult<u32> {
    if !is_retail_12_1_5() || refuse_tainted_caller(state)? {
        return Ok(0);
    }
    if borrow_state(state)?.ping_radial_frame.is_some() {
        return Ok(0);
    }
    let frame_id =
        create_frame_instance(state, WidgetType::Frame, "Frame", None, None, false, None)?;
    place_radial_frame(state, frame_id)?;
    borrow_state_mut(state)?.ping_radial_frame = Some(frame_id);
    notify_radial_wheel_created(state, frame_id)?;
    Ok(0)
}

#[cfg(all(test, not(classic_client_api)))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn registers_ping_secure_api() {
        let env = WowLuaEnv::new().expect("lua env");
        // Retail 12.1.5 PingManagerSecureDocumentation.lua lists no
        // ClearPendingPingOffScreenCallback; its checks belong to the 12.0.7 epoch.
        // The Forever 70707 document does not list it either.
        let pending_clear_published =
            !super::is_retail_12_1_5() && !cfg!(feature = "client-wowforever");
        env.exec(&format!(
            "PendingClearPublished = {pending_clear_published}"
        ))
        .expect("record pending-clear publication");
        let result: String = env
            .eval(
                r#"
                local C_PingSecure = __secureenv.C_PingSecure
                if type(C_PingSecure) ~= "table" then return "namespace" end
                if type(C_PingSecure.CreateFrame) ~= "function" then return "create_frame" end
                if type(C_PingSecure.SetPendingPingOffScreenCallback) ~= "function" then return "pending_callback" end
                if PendingClearPublished and type(C_PingSecure.ClearPendingPingOffScreenCallback) ~= "function" then return "clear_pending_callback" end
                if type(C_PingSecure.SetPingCooldownStartedCallback) ~= "function" then return "cooldown_callback" end
                if type(C_PingSecure.SetPingPinFrameAddedCallback) ~= "function" then return "pin_added_callback" end
                if type(C_PingSecure.SetPingPinFrameRemovedCallback) ~= "function" then return "pin_removed_callback" end
                if type(C_PingSecure.SetPingPinFrameScreenClampStateUpdatedCallback) ~= "function" then return "pin_clamp_callback" end
                if type(C_PingSecure.SetPingRadialWheelCreatedCallback) ~= "function" then return "radial_callback" end
                if type(C_PingSecure.SetSendMacroPingCallback) ~= "function" then return "send_macro_callback" end
                if type(C_PingSecure.SetTogglePingListenerCallback) ~= "function" then return "toggle_callback" end
                C_PingSecure.CreateFrame()
                local pending = function() return "pending" end
                C_PingSecure.SetPendingPingOffScreenCallback(pending)
                if debug.getregistry().__wow_ping_secure_callbacks.pendingPingOffScreen ~= pending then return "pending_stored" end
                if PendingClearPublished then
                    C_PingSecure.ClearPendingPingOffScreenCallback()
                    if debug.getregistry().__wow_ping_secure_callbacks.pendingPingOffScreen ~= nil then return "pending_cleared" end
                end
                C_PingSecure.SetPendingPingOffScreenCallback(function() end)
                C_PingSecure.SetPingCooldownStartedCallback(function() end)
                C_PingSecure.SetPingPinFrameAddedCallback(function() end)
                C_PingSecure.SetPingPinFrameRemovedCallback(function() end)
                C_PingSecure.SetPingPinFrameScreenClampStateUpdatedCallback(function() end)
                C_PingSecure.SetPingRadialWheelCreatedCallback(function() end)
                C_PingSecure.SetSendMacroPingCallback(function() end)
                C_PingSecure.SetTogglePingListenerCallback(function() end)
                if type(rawget(__secureenv, "C_PingSecure")) ~= "table" then return "secure_namespace" end
                return "ok"
                "#,
            )
            .expect("C_PingSecure probe");

        assert_eq!(result, "ok");
    }
}
