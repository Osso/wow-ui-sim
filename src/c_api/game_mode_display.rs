//! R60 shared GameMode record selection. Rows are host input, never fabricated.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub use sim_game_rules::{GameModeDisplayState, GameModeRow};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod mode_selection;

fn selected_record(
    display: &GameModeDisplayState,
    cvars: &crate::cvars::CVarStorage,
) -> LuaResult<Option<i32>> {
    if let Some(record) = display.temporary_override() {
        return Ok(Some(record));
    }
    read_current_game_mode_record(cvars)
}

fn read_current_game_mode_record(cvars: &crate::cvars::CVarStorage) -> LuaResult<Option<i32>> {
    let record = if cvars.get("currentGameMode").is_none() {
        -1
    } else {
        cvars.cached_integer("currentGameMode").ok_or_else(|| {
            rilua::runtime_error(
                "currentGameMode: cached integer outside simulator coverage (native behavior unknown)",
            )
        })?
    };
    Ok((record != -1).then_some(record))
}

/// INFERRED (R88ak 5.5.4.70631 applied to Mists 5.5.4.70268): return the host
/// currentGameMode CVar without the unsupported AutoConnectToGameModeRealm path.
/// INFERRED for Era and Anniversary: their GameRulesDocumentation.lua and
/// Classic/GlueGameLogo.lua consumer are the same as on Mists.
pub(crate) fn register_classic_current_record_id(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentGameModeRecordID",
        current_record_id,
    )
}

fn current_record_id(state: &mut LuaState) -> LuaResult<u32> {
    let record = read_current_game_mode_record(&borrow_state(state)?.cvars)?;
    state.push(record.map_or(Val::Nil, |record| Val::Num(f64::from(record))));
    Ok(1)
}

// INFERRED: Retail GameRulesDocumentation.lua:63, Forever:72, PTR:99.
// The modern getter shares the display model, including its temporary override.
pub(crate) fn register_modern_current_record_id(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentGameModeRecordID",
        modern_current_record_id,
    )
}

fn modern_current_record_id(state: &mut LuaState) -> LuaResult<u32> {
    let record = {
        let sim = borrow_state(state)?;
        selected_record(&sim.game_rules.display, &sim.cvars)?
    };
    // The modern declaration is nonnullable; -1 is the existing CVar's unset value.
    state.push(Val::Num(f64::from(record.unwrap_or(-1))));
    Ok(1)
}

pub(crate) fn modern_profile() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

/// Classic clients with the documented current-mode getters. Wrath has neither.
pub(crate) fn classic_profile() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    )
}

pub(crate) fn cvar_set_callback(state: &mut LuaState, name: &str) -> LuaResult<()> {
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
pub(crate) fn glue_screen(state: &mut LuaState) -> LuaResult<u32> {
    let name = {
        let sim = borrow_state(state)?;
        let display = &sim.game_rules.display;
        let record = selected_record(display, &sim.cvars)?;
        display.glue_screen_name(record).map(str::to_owned)
    };
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}
pub(crate) fn current_display(state: &mut LuaState) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        let display = &sim.game_rules.display;
        let record = selected_record(display, &sim.cvars)?;
        display.display_info(record).cloned()
    };
    let value = row.map_or(Val::Nil, |row| display_table(state, &row));
    state.push(value);
    Ok(1)
}

fn display_table(state: &mut LuaState, row: &GameModeRow) -> Val {
    let table = create_table(state);
    for (name, value) in [
        ("logo", row.logo),
        ("logoHeight", row.logo_height),
        ("logoVerticalOffset", row.logo_vertical_offset),
        ("logoShrunkenHeight", row.logo_shrunken_height),
        (
            "characterCreateExtraHeight",
            row.character_create_extra_height,
        ),
        (
            "characterCreateOuterBorder",
            row.character_create_outer_border,
        ),
    ] {
        if value != 0 || !matches!(name, "logo" | "characterCreateOuterBorder") {
            table_set(state, table, name, Val::Num(f64::from(value)));
        }
    }
    table_set(
        state,
        table,
        "logoUsesDarkBackdrop",
        Val::Bool(row.logo_uses_dark_backdrop),
    );
    table
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn characterless_login(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.game_rules.characterless_login_active;
    state.push(Val::Bool(active));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn set_characterless_login(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let active = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .game_rules
        .characterless_login_active = active;
    Ok(0)
}

#[cfg(all(
    test,
    any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )
))]
mod tests {
    use super::GameModeRow;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn classic_current_mode_getters_read_the_supplied_row() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.state().borrow_mut().game_rules.display.rows.insert(
            17,
            GameModeRow {
                logo: 4567,
                logo_height: 80,
                logo_uses_dark_backdrop: true,
                ..GameModeRow::default()
            },
        );
        env.exec(
            r#"
            assert(C_GameRules.GetCurrentGameModeRecordID() == nil)
            assert(C_GameRules.GetCurrentGameModeDisplayInfo() == nil)
            local updates = 0
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("GAME_MODE_DISPLAY_INFO_UPDATED")
            listener:SetScript("OnEvent", function() updates = updates + 1 end)
            SetCVar("currentGameMode", "17")
            assert(updates == 1)
            assert(C_GameRules.GetCurrentGameModeRecordID() == 17)
            local info = C_GameRules.GetCurrentGameModeDisplayInfo()
            assert(info.logo == 4567 and info.logoHeight == 80)
            assert(info.logoUsesDarkBackdrop == true)
            "#,
        )
        .expect("current-mode getters should follow the host game mode");
    }
}
