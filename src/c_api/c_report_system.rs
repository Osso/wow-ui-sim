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
    if ACTIVE.ships_api_documentation() {
        table_set_rust_fn_static(state, table_ref, "SendReport", send_report)?;
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "InitiateReportPlayer",
        initiate_report_player,
    )?;
    table_set_rust_fn_static(state, table_ref, "SendReportPlayer", send_report_player)?;
    if ACTIVE.ships_api_documentation() {
        register_report_categories(state, table_ref)?;
    }
    #[cfg(any(modern_retail_api, classic_client_api))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "ReportServerLag",
        super::c_chat_info::report_server_lag,
    )?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        table_set_rust_fn_static(state, state.global, "ReportPlayerIsPVPAFK", report_afk)?;
        // INFERRED: the same eligibility as for the other reports.
        table_set_rust_fn_static(
            state,
            table_ref,
            "CanReportPlayerForLanguage",
            can_report_player,
        )?;
        // INFERRED: only a message to the server, as `ReportServerLag`.
        table_set_rust_fn_static(
            state,
            table_ref,
            "ReportStuckInCombat",
            super::c_chat_info::report_server_lag,
        )?;
        super::permanent_shims::c_report_screenshot::register(state, table_ref)?;
    }
    Ok(())
}

fn register_report_categories(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // VERIFIED: ReportSystemDocumentation.lua:11,41,56 (Retail, Forever) and
    // :11,39,53,67,82,104 (Mists, Era, Anniversary) declare these queries.
    register_minor_categories(state, table_ref)?;
    table_set_rust_fn_static(state, table_ref, "CanReportPlayer", can_report_player)?;
    for (name, handler) in [
        (
            "GetMajorCategoriesForReportType",
            major_categories as rilua::RustFn,
        ),
        ("GetMajorCategoryString", major_category_string),
    ] {
        table_set_rust_fn_static(state, table_ref, name, handler)?;
    }
    Ok(())
}

// Retail UnitDocumentation.lua:536; Forever :545.
// INFERRED local AFK report request, no server transport (R88h232).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn report_afk(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    if !name.is_empty() {
        borrow_state_mut(state)?.afk_report_requests.push(name);
    }
    Ok(0)
}

pub(crate) fn register_admin(mut builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE.ships_api_documentation() {
        builder = builder.set_function("SetReportMajorCategories", set_major_categories)?;
        builder = builder.set_function("SetReportMinorCategories", set_minor_categories)?;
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
    // VERIFIED (R88h174, both builds): Friend lists name before communication.
    if report_type == FRIEND_REPORT {
        &[INAPPROPRIATE_NAME, INAPPROPRIATE_COMMUNICATION]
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

    queue_report_result(state, &report.report_type)?;
    Ok(0)
}

/// INFERRED: an accepted local submission records the report and delivers the
/// documented synchronous result; there is no external report transport.
#[derive(Debug)]
pub struct SubmittedReport {
    pub report_type: u32,
    pub major_category: u32,
    pub minor_flags: u32,
    pub comment: String,
    pub target_guid: Option<String>,
    pub battle_net_id: Option<u32>,
    pub crafting_order_id: Option<String>,
}

fn read_report_number(state: &mut LuaState, table: Val, key: &str) -> LuaResult<u32> {
    let value = crate::lua_api::methods::table_get(state, table, key);
    match value {
        Val::Num(number)
            if number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&number) =>
        {
            Ok(number as u32)
        }
        _ => Err(rilua::runtime_error(format!("invalid report field {key}"))),
    }
}

fn read_report_string(state: &mut LuaState, table: Val, key: &str) -> Option<String> {
    let value = crate::lua_api::methods::table_get(state, table, key);
    crate::lua_api::methods::val_to_string(state, value)
}

fn read_report(state: &mut LuaState) -> LuaResult<SubmittedReport> {
    let info = crate::lua_bridge::stack_val(state, 1);
    let location = crate::lua_bridge::stack_val(state, 2);
    if !matches!(info, Val::Table(_)) || !matches!(location, Val::Table(_) | Val::Nil) {
        return Err(rilua::runtime_error(
            "expected report and optional player location tables",
        ));
    }
    Ok(SubmittedReport {
        report_type: read_report_number(state, info, "reportType")?,
        major_category: read_report_number(state, info, "majorCategory")?,
        minor_flags: read_report_number(state, info, "minorCategoryFlags")?,
        comment: read_report_string(state, info, "comment").unwrap_or_default(),
        target_guid: read_report_string(state, location, "guid"),
        battle_net_id: read_report_number(state, location, "battleNetID").ok(),
        crafting_order_id: read_report_string(state, info, "craftingOrderID"),
    })
}

fn send_report(state: &mut LuaState) -> LuaResult<u32> {
    let report = read_report(state)?;
    let report_type = report.report_type;
    borrow_state_mut(state)?.submitted_reports.push(report);
    // ReportSystemConstantsDocumentation.lua:143, ReportSystemDocumentation.lua:160.
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "REPORT_PLAYER_RESULT",
        &[Val::Num(0.0), Val::Num(report_type.into())],
    )?;
    Ok(0)
}

/// The server's later reply. A type without an `Enum.ReportType` value gets none.
fn queue_report_result(state: &mut LuaState, report_type: &str) -> LuaResult<()> {
    if let Some(report_type) = report_type_argument(report_type) {
        borrow_state_mut(state)?.events.push(Event {
            name: "REPORT_PLAYER_RESULT".to_string(),
            args: vec![EventArg::Number(0.0), report_type],
        });
    }
    Ok(())
}

/// Clients with API documentation send `Enum.ReportType`. Wrath has none, so it
/// keeps the caller's string. INFERRED: the meaning of the three Blizzard
/// `PLAYER_REPORT_TYPE_*` strings (InWorld, Pet, BattlePet).
fn report_type_argument(report_type: &str) -> Option<EventArg> {
    if ACTIVE == ClientProfile::Wrath {
        return Some(EventArg::String(report_type.to_string()));
    }
    let value = match report_type {
        "cheater" => 1,
        "badpetname" => 9,
        "badbattlepetname" => 10,
        _ => return None,
    };
    Some(EventArg::Number(value.into()))
}

#[derive(Debug, Default)]
pub(crate) struct MinorCategoryPolicy {
    categories: Vec<u32>,
    screenshot: bool,
}

fn register_minor_categories(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        (
            "GetMinorCategoriesForReportTypeAndMajorCategory",
            minor_categories as rilua::RustFn,
        ),
        ("GetMinorCategoryString", minor_category_string),
        ("RequiresScreenshotForReportType", requires_screenshot),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn set_minor_categories(state: &mut LuaState) -> LuaResult<u32> {
    let report_type = u32::from_stack(state, 1)?;
    let major = u32::from_stack(state, 2)?;
    category_string(major)?;
    let screenshot = bool::from_stack(state, 3)?;
    let categories = (4..=(state.top - state.base) as i32)
        .map(|arg| u32::from_stack(state, arg))
        .collect::<LuaResult<Vec<_>>>()?;
    for &category in &categories {
        minor_key(category)?;
    }
    borrow_state_mut(state)?.report_minor_categories.insert(
        (report_type, major),
        MinorCategoryPolicy {
            categories,
            screenshot,
        },
    );
    Ok(0)
}

fn minor_categories(state: &mut LuaState) -> LuaResult<u32> {
    let key = (u32::from_stack(state, 1)?, u32::from_stack(state, 2)?);
    let categories = borrow_state(state)?
        .report_minor_categories
        .get(&key)
        .map(|policy| policy.categories.clone())
        .unwrap_or_default();
    let list = create_table(state);
    for (index, category) in categories.into_iter().enumerate() {
        set_table_array(state, list, index as i64 + 1, Val::Num(category.into()));
    }
    state.push(list);
    Ok(1)
}

fn requires_screenshot(state: &mut LuaState) -> LuaResult<u32> {
    let key = (u32::from_stack(state, 1)?, u32::from_stack(state, 2)?);
    let required = borrow_state(state)?
        .report_minor_categories
        .get(&key)
        .is_some_and(|policy| policy.screenshot);
    state.push(Val::Bool(required));
    Ok(1)
}

fn minor_category_string(state: &mut LuaState) -> LuaResult<u32> {
    let key = minor_key(u32::from_stack(state, 1)?)?;
    let value = create_string_static(state, key);
    state.push(value);
    Ok(1)
}

// INFERRED: join declared enum flags to the corresponding shipped localization keys.
const MINOR_KEYS: &[&str] = &[
    "REPORTING_MINOR_CATEGORY_TEXT_CHAT",
    "REPORTING_MINOR_CATEGORY_BOOSTING",
    "REPORTING_MINOR_CATEGORY_SPAM",
    "REPORTING_MINOR_CATEGORY_AFK",
    "REPORTING_MINOR_CATEGORY_FEEDING",
    "REPORTING_MINOR_CATEGORY_BLOCKING_PROG",
    "REPORTING_MINOR_CATEGORY_HACKING",
    "REPORTING_MINOR_CATEGORY_BOTTING",
    "REPORTING_MINOR_CATEGORY_ADVERTISEMENT",
    "REPORTING_MINOR_CATEGORY_BTAG",
    "REPORTING_MINOR_CATEGORY_GROUP_NAME",
    "REPORTING_MINOR_CATEGORY_CHARACTER_NAME",
    "REPORTING_MINOR_CATEGORY_GUILD_NAME",
    "REPORTING_MINOR_CATEGORY_DESCRIPTION",
    "REPORTING_MINOR_CATEGORY_NAME",
    "REPORTING_MINOR_CATEGORY_HARMFUL_TO_MINORS",
    "REPORTING_MINOR_CATEGORY_DISRUPTION",
    "REPORTING_MINOR_CATEGORY_TVEC",
    "REPORTING_MINOR_CATEGORY_CSEA",
    "REPORTING_MINOR_CATEGORY_NEIGHBORHOOD_NAME",
    "REPORTING_MINOR_CATEGORY_HOUSING_BLUEPRINT",
];

fn minor_key(category: u32) -> LuaResult<&'static str> {
    if !category.is_power_of_two() {
        return Err(rilua::runtime_error("expected a valid ReportMinorCategory"));
    }
    MINOR_KEYS
        .get(category.trailing_zeros() as usize)
        .copied()
        .ok_or_else(|| rilua::runtime_error("expected a valid ReportMinorCategory"))
}
