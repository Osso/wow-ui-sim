//! `C_ReportSystem` probe surface backed by report state.
//!
//! Report tokens and pending reports live in `SimState.pending_player_reports`
//! so tests and addon flows can inspect or clear them deterministically.

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::{Event, EventArg};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string_static, create_table};
use crate::lua_api::state::PendingPlayerReport;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register_c_report_system_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_ReportSystem")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "InitiateReportPlayer",
        initiate_report_player,
    )?;
    table_set_rust_fn_static(state, table_ref, "SendReportPlayer", send_report_player)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        // VERIFIED: Both profiles declare these queries in ReportSystemDocumentation.lua:11,41,56.
        table_set_rust_fn_static(state, table_ref, "CanReportPlayer", can_report_player)?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetMajorCategoriesForReportType",
            major_categories,
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetMajorCategoryString",
            major_category_string,
        )?;
    }
    Ok(())
}

pub(crate) fn register_admin(mut builder: TableBuilder) -> LuaResult<TableBuilder> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        builder = builder.set_function("SetReportMajorCategories", set_major_categories)?;
    }
    if ACTIVE == ClientProfile::WowForever {
        builder =
            builder.set_function("SetReportPlayerEligibility", set_report_player_eligibility)?;
    }
    Ok(builder)
}

// VERIFIED: Retail and Forever ReportSystemConstantsDocumentation.lua:19–31,91–106.
const FRIEND_REPORT: u32 = 8;
const INAPPROPRIATE_COMMUNICATION: u32 = 0;
const INAPPROPRIATE_NAME: u32 = 3;
const MAJOR_CATEGORY_STRINGS: &[&str] = &[
    "REPORTING_MAJOR_CATEGORY_INAPPROPRIATE_COMMUNICATION",
    "REPORTING_MAJOR_CATEGORY_GAMEPLAY_SABOTAGE",
    "REPORTING_MAJOR_CATEGORY_CHEATING",
    "REPORTING_MAJOR_CATEGORY_INAPPROPRIATE_NAME",
    "REPORTING_MAJOR_CATEGORY_INAPPROPRIATE_DECOR",
    "REPORTING_MAJOR_CATEGORY_INAPPROPRIATE_BLUEPRINT",
];

fn baseline_categories(report_type: u32) -> &'static [u32] {
    // INFERRED: support the communication and name categories relevant to a friend invitation.
    if report_type == FRIEND_REPORT {
        &[INAPPROPRIATE_COMMUNICATION, INAPPROPRIATE_NAME]
    } else {
        &[]
    }
}

fn set_major_categories(state: &mut LuaState) -> LuaResult<u32> {
    let report_type = u32::from_stack(state, 1)?;
    let nargs = (state.top - state.base) as i32;
    let categories = (2..=nargs)
        .map(|arg| u32::from_stack(state, arg))
        .collect::<LuaResult<Vec<_>>>()?;
    for &category in &categories {
        category_string(category)?;
    }
    borrow_state_mut(state)?
        .report_major_categories
        .insert(report_type, categories);
    Ok(0)
}

fn major_categories(state: &mut LuaState) -> LuaResult<u32> {
    let report_type = u32::from_stack(state, 1)?;
    let categories = borrow_state(state)?
        .report_major_categories
        .get(&report_type)
        .cloned()
        .unwrap_or_else(|| baseline_categories(report_type).to_vec());
    let list = create_table(state);
    for (index, category) in categories.into_iter().enumerate() {
        set_table_array(state, list, index as i64 + 1, Val::Num(category.into()));
    }
    state.push(list);
    Ok(1)
}

fn category_string(category: u32) -> LuaResult<&'static str> {
    MAJOR_CATEGORY_STRINGS
        .get(category as usize)
        .copied()
        .ok_or_else(|| rilua::runtime_error("expected a valid ReportMajorCategory"))
}

fn major_category_string(state: &mut LuaState) -> LuaResult<u32> {
    let category = u32::from_stack(state, 1)?;
    let key = create_string_static(state, category_string(category)?);
    state.push(key);
    Ok(1)
}

fn set_report_player_eligibility(state: &mut LuaState) -> LuaResult<u32> {
    let eligible = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.report_player_eligible = eligible;
    Ok(0)
}

fn can_report_player(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(crate::lua_bridge::stack_val(state, 1), Val::Table(_)) {
        return Err(rilua::runtime_error(
            "playerLocation requires a PlayerLocation table",
        ));
    }
    let eligible = borrow_state(state)?.report_player_eligible;
    state.push(Val::Bool(eligible));
    Ok(1)
}

fn initiate_report_player(state: &mut LuaState) -> LuaResult<u32> {
    let report_type = String::from_stack(state, 1)?;
    let _location = crate::lua_bridge::stack_val(state, 2);
    let token = {
        let mut sim = borrow_state_mut(state)?;
        let token = sim.next_report_token;
        sim.next_report_token += 1;
        sim.pending_player_reports.insert(
            token,
            PendingPlayerReport {
                report_type: report_type.clone(),
                comment: None,
            },
        );
        token
    };

    state.push(Val::Num(token as f64));
    Ok(1)
}

fn send_report_player(state: &mut LuaState) -> LuaResult<u32> {
    let token = i64::from_stack(state, 1)?;
    let comment = Option::<String>::from_stack(state, 2)?;
    let report = {
        let mut sim = borrow_state_mut(state)?;
        let Some(mut report) = sim.pending_player_reports.remove(&token) else {
            return Ok(0);
        };
        report.comment = comment;
        report
    };

    queue_report_result(state, &report.report_type);
    Ok(0)
}

fn queue_report_result(state: &mut LuaState, report_type: &str) {
    let mut sim = match borrow_state_mut(state) {
        Ok(sim) => sim,
        Err(_) => return,
    };
    sim.events.push(Event {
        name: "REPORT_PLAYER_RESULT".to_string(),
        args: vec![
            EventArg::Number(0.0),
            EventArg::String(report_type.to_string()),
        ],
    });
}
