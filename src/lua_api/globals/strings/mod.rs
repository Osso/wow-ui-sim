//! UI string registration for the rilua global surface.

pub mod string_data;

use crate::client_profile::{ACTIVE_RETAIL_API_EPOCH, RetailApiEpoch};
use crate::loader::helpers::resolve_lua_escapes;
use crate::lua_api::methods::{create_string, registry_get, registry_set, table_get, table_set};
use rilua::LuaApiMut;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::global_string_flags;

#[derive(Clone, Copy)]
enum ExistingGlobalPolicy {
    Replace,
    Preserve,
}

const APPLIED_GLUE_KEY: &str = "__wow_db2_glue";

pub fn register_all_ui_strings(lua: &mut rilua::Lua) -> crate::Result<()> {
    let screen_kind = current_screen_kind(lua.state_mut());
    register_ui_strings(lua, ExistingGlobalPolicy::Replace, screen_kind)
}

pub fn register_all_ui_strings_for_screen(
    lua: &mut rilua::Lua,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    register_ui_strings(lua, ExistingGlobalPolicy::Replace, screen_kind)
}

pub fn restore_missing_ui_strings(lua: &mut rilua::Lua) -> crate::Result<()> {
    let screen_kind = current_screen_kind(lua.state_mut());
    register_ui_strings(lua, ExistingGlobalPolicy::Preserve, screen_kind)
}

/// Republish only DB2 GlobalStrings for a Game/Glue crossing. Callers keep
/// every unrelated value; rows outside the new mask are removed.
pub fn republish_db2_global_strings_for_screen(
    lua: &mut rilua::Lua,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    if !global_string_flags::has_flags() {
        return Ok(());
    }
    let state = lua.state_mut();
    if registry_get(state, APPLIED_GLUE_KEY) == Val::Bool(screen_kind.is_glue()) {
        return Ok(());
    }
    let global = Val::Table(state.global);
    let secure_global = retail_secure_env(state)?;
    clear_db2_global_strings(state, global, secure_global);
    publish_db2_global_strings(
        state,
        global,
        secure_global,
        screen_kind,
        ExistingGlobalPolicy::Replace,
    );
    record_applied_global_string_mask(state, screen_kind);
    Ok(())
}

// Bootstrap mode can differ from the runtime screen until the first selection.
fn record_applied_global_string_mask(state: &mut LuaState, screen_kind: crate::screen::ScreenKind) {
    if global_string_flags::has_flags() {
        registry_set(state, APPLIED_GLUE_KEY, Val::Bool(screen_kind.is_glue()));
    }
}

fn register_ui_strings(
    lua: &mut rilua::Lua,
    existing_policy: ExistingGlobalPolicy,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    let state = lua.state_mut();
    let global = Val::Table(state.global);
    let secure_global = retail_secure_env(state)?;
    publish_db2_global_strings(state, global, secure_global, screen_kind, existing_policy);
    record_applied_global_string_mask(state, screen_kind);
    register_integer_constants(state, global, secure_global, existing_policy);
    register_float_constants(state, global, existing_policy);
    register_string_constants(state, global, existing_policy);
    Ok(())
}

/// Only Retail also publishes GlobalStrings to the secure environment.
fn retail_secure_env(state: &mut LuaState) -> crate::Result<Option<Val>> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Retail {
        return Ok(None);
    }
    let table = crate::lua_api::globals::security::secure_env_table(state)?;
    Ok(Some(Val::Table(table)))
}

fn current_screen_kind(state: &mut LuaState) -> crate::screen::ScreenKind {
    use crate::screen::ScreenKind;
    // Bare Lua instances have no Glue bootstrap.
    match registry_get(state, APPLIED_GLUE_KEY) {
        Val::Bool(true) => ScreenKind::Login,
        _ => ScreenKind::Game,
    }
}

/// `GlobalStrings.Flags` bit that the screen loads: 1 = Game, 2 = Glue
/// (VERIFIED Retail R88ac.ac2 and Mists; INFERRED for the other clients).
fn flags_visible(flags: u8, screen_kind: crate::screen::ScreenKind) -> bool {
    let mask = if screen_kind.is_glue() { 2 } else { 1 };
    flags & mask != 0
}

/// A `GetBuildInfo` string: empty where its flags keep it off the screen.
pub(crate) fn build_info_string(
    name: &str,
    screen_kind: crate::screen::ScreenKind,
) -> &'static str {
    // A table without flags takes the Retail value 2 (INFERRED).
    let flags = global_string_flags::flags_of(name).unwrap_or(2);
    if !flags_visible(flags, screen_kind) {
        return "";
    }
    crate::global_strings::GLOBAL_STRINGS
        .get(name)
        .expect("every GlobalStrings table has the build strings")
}

/// The text of a GlobalStrings row for a message of the client itself, also of a row that is no Lua
/// global on this screen. INFERRED: a Lua program that changes the global does not change it. Wrath
/// and the historical Retail epochs have no table of their own; there the Lua global has the text.
pub(crate) fn client_string(state: &mut LuaState, name: &str) -> rilua::LuaResult<Val> {
    if !global_string_flags::has_flags() {
        return Ok(crate::c_api::global_val(state, name));
    }
    let text = crate::global_strings::get_global_string(name)
        .ok_or_else(|| rilua::runtime_error(format!("GlobalStrings has no row {name}")))?;
    Ok(create_string(state, &resolve_lua_escapes(text)))
}

/// A table without flags publishes every row on every screen.
fn db2_row_visible(name: &str, screen_kind: crate::screen::ScreenKind) -> bool {
    global_string_flags::flags_of(name).is_none_or(|flags| flags_visible(flags, screen_kind))
}

fn publish_db2_global_strings(
    state: &mut LuaState,
    global: Val,
    secure_global: Option<Val>,
    screen_kind: crate::screen::ScreenKind,
    existing_policy: ExistingGlobalPolicy,
) {
    for (name, value) in crate::global_strings::GLOBAL_STRINGS.entries() {
        if db2_row_visible(name, screen_kind) {
            publish_db2_row(state, global, secure_global, name, value, existing_policy);
        }
    }
}

fn publish_db2_row(
    state: &mut LuaState,
    global: Val,
    secure_global: Option<Val>,
    name: &str,
    value: &str,
    existing_policy: ExistingGlobalPolicy,
) {
    let preserve_existing = match existing_policy {
        ExistingGlobalPolicy::Preserve => table_get(state, global, name) != Val::Nil,
        ExistingGlobalPolicy::Replace => is_forever_function(state, global, name),
    };
    if preserve_existing {
        return;
    }
    let lua_value = create_string(state, &resolve_lua_escapes(value));
    table_set(state, global, name, lua_value);
    if let Some(secure_global) = secure_global {
        // VERIFIED (Retail 12.1.5, R88ac.ac2/W20): rows passing the
        // Game/Glue Flags mask publish to both environments.
        table_set(state, secure_global, name, lua_value);
    }
}

/// Forever keeps a function that has the name of a GlobalStrings row.
fn is_forever_function(state: &mut LuaState, global: Val, name: &str) -> bool {
    cfg!(feature = "client-wowforever")
        && matches!(table_get(state, global, name), Val::Function(_))
}

fn clear_db2_global_strings(state: &mut LuaState, global: Val, secure_global: Option<Val>) {
    for (name, _) in crate::global_strings::GLOBAL_STRINGS.entries() {
        if is_forever_function(state, global, name) {
            continue;
        }
        table_set(state, global, name, Val::Nil);
        if let Some(secure_global) = secure_global {
            table_set(state, secure_global, name, Val::Nil);
        }
    }
}

fn register_integer_constants(
    state: &mut LuaState,
    global: Val,
    secure_global: Option<Val>,
    existing_policy: ExistingGlobalPolicy,
) {
    for defs in INT_DEFS {
        for &(name, value) in defs.iter() {
            let supported = should_register_int_constant(name, ACTIVE_RETAIL_API_EPOCH);
            if supported && should_set_global(state, global, name, existing_policy) {
                let value = Val::Num(value as f64);
                table_set(state, global, name, value);
                if let Some(secure_global) = secure_global {
                    // VERIFIED for CSV-listed LE_GAME_*; INFERRED for other rows Evidence: pr46-49-decomp-answers.md, sections R88ac.ac3.
                    // because the R88ac shared numeric name list is unavailable. Evidence: pr46-49-decomp-answers.md, sections R88ac.
                    table_set(state, secure_global, name, value);
                }
            }
        }
    }
}

fn register_float_constants(
    state: &mut LuaState,
    global: Val,
    existing_policy: ExistingGlobalPolicy,
) {
    for defs in FLOAT_DEFS {
        for &(name, value) in defs.iter() {
            if should_set_global(state, global, name, existing_policy) {
                table_set(state, global, name, Val::Num(value));
            }
        }
    }
}

fn register_string_constants(
    state: &mut LuaState,
    global: Val,
    existing_policy: ExistingGlobalPolicy,
) {
    for defs in STRING_DEFS {
        for &(name, value) in defs.iter() {
            if crate::client_profile::is_active_retail_12_1_5()
                && crate::global_strings::GLOBAL_STRINGS.contains_key(name)
            {
                continue;
            }
            if should_set_global(state, global, name, existing_policy) {
                let resolved = resolve_lua_escapes(value);
                let lua_value = create_string(state, &resolved);
                table_set(state, global, name, lua_value);
            }
        }
    }
}

fn should_set_global(
    state: &mut LuaState,
    global: Val,
    name: &str,
    existing_policy: ExistingGlobalPolicy,
) -> bool {
    match existing_policy {
        ExistingGlobalPolicy::Replace => true,
        ExistingGlobalPolicy::Preserve => matches!(table_get(state, global, name), Val::Nil),
    }
}

const INT_DEFS: &[&[crate::lua_api::globals::strings::string_data::IntDef]] = &[
    string_data::GAME_INT_CONSTANTS,
    string_data::EXPANSION_CONSTANTS,
    string_data::AUTOCOMPLETE_CONSTANTS,
    string_data::INVENTORY_SLOT_CONSTANTS,
    string_data::GUILD_NEWS_CONSTANTS,
    string_data::COMBAT_LOG_RAID_TARGET_CONSTANTS,
    string_data::TOTEM_SLOT_CONSTANTS,
    string_data::LFG_CATEGORY_CONSTANTS,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    string_data::LAIR_LFG_CATEGORY_CONSTANTS,
    #[cfg(feature = "client-wowforever")]
    string_data::FOREVER_LFG_CATEGORY_COUNT,
    string_data::GAME_ERRORS,
    string_data::ACTIONBAR_STATE_CONSTANTS,
    string_data::FRAME_TUTORIAL_CONSTANTS,
];

const FLOAT_DEFS: &[&[crate::lua_api::globals::strings::string_data::FloatDef]] = &[
    string_data::TAXI_FLOAT_CONSTANTS,
    string_data::MOVEMENT_FLOAT_CONSTANTS,
];

const STRING_DEFS: &[&[crate::lua_api::globals::strings::string_data::StringDef]] = &[
    string_data::FONT_COLOR_CODE_STRINGS,
    #[cfg(feature = "retail-12-1-0")]
    string_data::RETAIL_12_1_GLOBAL_STRINGS,
];

fn should_register_int_constant(name: &str, epoch: RetailApiEpoch) -> bool {
    !(epoch == RetailApiEpoch::Retail12_0_0 && name == "LE_FRAME_TUTORIAL_LINK_TRANSMOG_OUTFIT")
}

#[cfg(test)]
mod tests {
    use super::{register_all_ui_strings, restore_missing_ui_strings};
    #[cfg(not(feature = "client-wrath"))]
    use crate::lua_api::WowLuaEnv;
    #[cfg(not(feature = "client-wrath"))]
    use crate::screen::ScreenKind;

    #[test]
    fn ui_string_restore_preserves_all_non_nil_values_and_fills_deleted_keys() {
        let mut lua = rilua::Lua::new().unwrap();
        crate::lua_api::globals::security::create_secure_environment(&mut lua).unwrap();
        register_all_ui_strings(&mut lua).unwrap();
        lua.exec(
            r#"
            ACCEPT = false
            CANCEL = 19
            YES = function() return 'custom' end
            NO = {}
            SavedYes, SavedNo = YES, NO
        "#,
        )
        .unwrap();
        restore_missing_ui_strings(&mut lua).unwrap();
        lua.exec(
            r#"
            assert(ACCEPT == false)
            assert(CANCEL == 19)
            assert(rawequal(YES, SavedYes) and YES() == 'custom')
            assert(rawequal(NO, SavedNo))
            ACCEPT, CANCEL = nil, nil
        "#,
        )
        .unwrap();
        restore_missing_ui_strings(&mut lua).unwrap();
        lua.exec("assert(ACCEPT == 'Accept'); assert(CANCEL == 'Cancel')")
            .unwrap();
    }

    #[test]
    fn ui_string_replace_preserves_functions_only_on_forever() {
        let mut lua = rilua::Lua::new().unwrap();
        crate::lua_api::globals::security::create_secure_environment(&mut lua).unwrap();
        lua.exec(
            r#"
            ACCEPT = function() return 'custom' end
            SavedAccept = ACCEPT
            CANCEL, YES, NO = false, 19, {}
        "#,
        )
        .unwrap();
        register_all_ui_strings(&mut lua).unwrap();
        if cfg!(feature = "client-wowforever") {
            lua.exec("assert(rawequal(ACCEPT, SavedAccept)); assert(ACCEPT() == 'custom')")
                .unwrap();
        } else {
            lua.exec("assert(ACCEPT == 'Accept')").unwrap();
        }
        lua.exec("assert(CANCEL == 'Cancel'); assert(YES == 'Yes'); assert(NO == 'No')")
            .unwrap();
    }

    #[test]
    fn ui_string_registration_reads_raw_globals_without_index_callbacks() {
        let mut lua = rilua::Lua::new().unwrap();
        crate::lua_api::globals::security::create_secure_environment(&mut lua).unwrap();
        lua.exec(
            r#"
            IndexCalls = 0
            setmetatable(_G, { __index = function()
                IndexCalls = IndexCalls + 1
                return 'virtual value'
            end })
        "#,
        )
        .unwrap();
        restore_missing_ui_strings(&mut lua).unwrap();
        lua.exec("assert(IndexCalls == 0); assert(rawget(_G, 'ACCEPT') == 'Accept')")
            .unwrap();
        lua.exec("ACCEPT = nil").unwrap();
        register_all_ui_strings(&mut lua).unwrap();
        lua.exec("assert(IndexCalls == 0); assert(rawget(_G, 'ACCEPT') == 'Accept')")
            .unwrap();
    }

    // In every client table with flags, `OKAY` is a Game and Glue row,
    // `BACKPACK_TOOLTIP` Game only, `ACCOUNT_SAVE_CONFIRM_STRING` Glue only and
    // the criteria operator neither.
    #[cfg(not(feature = "client-wrath"))]
    fn assert_world_rows(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(OKAY == 'Okay' and BACKPACK_TOOLTIP == 'Backpack')
            assert(ACCOUNT_SAVE_CONFIRM_STRING == nil)
            assert(CRITERIA_TREE_OPERATOR_COMPLETE == nil)
        "#,
        )
        .unwrap();
    }

    #[cfg(not(feature = "client-wrath"))]
    fn assert_login_rows(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(OKAY == 'Okay' and ACCOUNT_SAVE_CONFIRM_STRING == 'LOCK ACCOUNT')
            assert(BACKPACK_TOOLTIP == nil)
            assert(CRITERIA_TREE_OPERATOR_COMPLETE == nil)
        "#,
        )
        .unwrap();
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn game_world_publishes_only_game_rows() {
        assert_world_rows(&WowLuaEnv::new().unwrap());
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn login_screen_publishes_only_glue_rows() {
        assert_login_rows(&WowLuaEnv::new_for_screen(ScreenKind::Login).unwrap());
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn crossing_between_world_and_login_republishes_rows() {
        let env = WowLuaEnv::new().unwrap();
        env.set_screen_mode(ScreenKind::Login);
        assert_login_rows(&env);
        env.set_screen_mode(ScreenKind::Game);
        assert_world_rows(&env);
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn crossing_keeps_forever_functions() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("BACKPACK_TOOLTIP = function() end; SavedTooltip = BACKPACK_TOOLTIP")
            .unwrap();
        env.set_screen_mode(ScreenKind::Login);
        env.exec("assert(rawequal(BACKPACK_TOOLTIP, SavedTooltip))")
            .unwrap();
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_game_glue_masks_filter_both_environments_and_republish_on_crossing() {
        let env = WowLuaEnv::new().unwrap();
        assert_game_mask(&env);
        env.exec("UnrelatedSentinel = 'keep-me'").unwrap();
        env.set_screen_mode(ScreenKind::Login);
        assert_glue_mask(&env);
        env.exec("ABILITY_INFO_BLOODELF1 = nil").unwrap();
        env.restore_post_cleanup_globals();
        assert_glue_mask(&env);
        env.exec("assert(UnrelatedSentinel == 'keep-me')").unwrap();
    }

    #[cfg(feature = "client-retail")]
    fn assert_game_mask(env: &WowLuaEnv) {
        env.exec(
            r#"
            for _, scope in ipairs({_G, __secureenv}) do
                assert(rawget(scope, 'BACKPACK_TOOLTIP') == 'Backpack')
                assert(rawget(scope, 'ABILITY_INFO_BLOODELF1') == nil)
                assert(rawget(scope, 'CRITERIA_TREE_OPERATOR_COMPLETE') == nil)
                assert(rawget(scope, 'RAID_TARGET_1') == 'Star')
                assert(rawget(scope, 'HOUSING_SETTINGS_LABEL') == 'Housing')
            end
        "#,
        )
        .unwrap();
    }

    #[cfg(feature = "client-retail")]
    fn assert_glue_mask(env: &WowLuaEnv) {
        env.exec(
            r#"
            for _, scope in ipairs({_G, __secureenv}) do
                assert(rawget(scope, 'BACKPACK_TOOLTIP') == nil)
                assert(rawget(scope, 'ABILITY_INFO_BLOODELF1') == '- Enchanting skill increased.')
                assert(rawget(scope, 'CRITERIA_TREE_OPERATOR_COMPLETE') == nil)
                assert(rawget(scope, 'RAID_TARGET_1') == 'Star')
                assert(rawget(scope, 'HOUSING_SETTINGS_LABEL') == nil)
            end
        "#,
        )
        .unwrap();
    }

    /// `new_for_screen(Login)` prepares Glue globals while `SimState`
    /// still starts at Game, so the first `set_screen_mode(Game)` must
    /// republish Game rows even though the stored kind never changed.
    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_first_game_mode_after_glue_bootstrap_republishes_game_rows() {
        let env = WowLuaEnv::new_for_screen(ScreenKind::Login).unwrap();
        assert_glue_mask(&env);
        env.set_screen_mode(ScreenKind::Game);
        assert_game_mask(&env);
    }
}
