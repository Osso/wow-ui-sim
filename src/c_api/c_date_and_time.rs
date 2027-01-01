//! Calendar comparison, civil arithmetic and supplied server-time observations.

use sim_system::c_api::c_date_and_time::compare_calendar_time;
#[cfg(modern_retail_api)]
use sim_system::c_api::c_date_and_time::is_day_time;
pub(crate) use sim_system::c_api::c_date_and_time::register_admin;
use sim_system::c_api::c_date_and_time::seconds_until_daily_reset;
use sim_system::c_api::c_date_and_time::seconds_until_weekly_reset;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_system::c_api::c_date_and_time::weekly_reset_start;
mod civil_arithmetic;

use crate::c_api::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_DateAndTime")?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, namespace, "IsDayTime", is_day_time)?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "CompareCalendarTime",
        compare_calendar_time,
    )?;
    // 3.3.5 has no `C_DateAndTime`.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        register_clock(state, namespace)?;
    }
    Ok(())
}

fn register_clock(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentCalendarTime",
        crate::c_api::c_calendar::civil::current_calendar_time,
    )?;
    // Mists, Era and Anniversary do not have the start of the week.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetWeeklyResetStartTime",
        weekly_reset_start,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSecondsUntilWeeklyReset",
        seconds_until_weekly_reset,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSecondsUntilDailyReset",
        seconds_until_daily_reset,
    )?;
    civil_arithmetic::register(state, namespace)
}
