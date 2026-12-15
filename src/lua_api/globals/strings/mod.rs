//! UI string registration for the rilua global surface.

pub mod string_data;

use crate::client_profile::{ACTIVE_RETAIL_API_EPOCH, RetailApiEpoch};
use crate::loader::helpers::resolve_lua_escapes;
use crate::lua_api::methods::{create_string, registry_get, registry_set, table_get, table_set};
use rilua::LuaApiMut;
use rilua::Val;
use rilua::vm::state::LuaState;

#[derive(Clone, Copy)]
enum ExistingGlobalPolicy {
    Replace,
    Preserve,
}

const GAME_GLOBAL_STRING_MASK: u8 = 1;
#[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
const GLUE_GLOBAL_STRING_MASK: u8 = 2;
const APPLIED_GLOBAL_STRING_MASK_KEY: &str = "__wow_global_string_mask";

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
    if !retail_db2_masks_active() {
        return Ok(());
    }
    let state = lua.state_mut();
    let global = Val::Table(state.global);
    let secure_global = Some(Val::Table(
        crate::lua_api::globals::security::secure_env_table(state)?,
    ));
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

/// The mask last published into this Lua state, or `None` until DB2
/// publication runs. Bootstrap screen and `SimState.screen_kind` can
/// disagree after `new_for_screen`, so crossings compare against this.
pub fn applied_global_string_mask_is_glue(lua: &mut rilua::Lua) -> Option<bool> {
    let state = lua.state_mut();
    match registry_get(state, APPLIED_GLOBAL_STRING_MASK_KEY) {
        Val::Num(mask) => Some(mask_to_is_glue(mask as u8)),
        _ => None,
    }
}

fn record_applied_global_string_mask(state: &mut LuaState, screen_kind: crate::screen::ScreenKind) {
    registry_set(
        state,
        APPLIED_GLOBAL_STRING_MASK_KEY,
        Val::Num(f64::from(global_string_mask(screen_kind))),
    );
}

fn mask_to_is_glue(mask: u8) -> bool {
    #[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
    {
        mask == GLUE_GLOBAL_STRING_MASK
    }
    #[cfg(not(all(feature = "retail-12-1-5", not(feature = "client-ptr"))))]
    {
        let _ = mask;
        false
    }
}

fn register_ui_strings(
    lua: &mut rilua::Lua,
    existing_policy: ExistingGlobalPolicy,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    let state = lua.state_mut();
    let global = Val::Table(state.global);
    let secure_global =
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
            Some(Val::Table(
                crate::lua_api::globals::security::secure_env_table(state)?,
            ))
        } else {
            None
        };
    publish_db2_global_strings(state, global, secure_global, screen_kind, existing_policy);
    record_applied_global_string_mask(state, screen_kind);
    register_integer_constants(state, global, secure_global, existing_policy);
    register_float_constants(state, global, existing_policy);
    register_string_constants(state, global, existing_policy, screen_kind);
    Ok(())
}

fn current_screen_kind(state: &LuaState) -> crate::screen::ScreenKind {
    crate::lua_api::methods::borrow_state(state)
        .map(|sim| sim.screen_kind)
        .unwrap_or(crate::screen::ScreenKind::Game)
}

fn retail_db2_masks_active() -> bool {
    crate::client_profile::is_active_retail_12_1_5()
}

#[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
fn global_string_mask(screen_kind: crate::screen::ScreenKind) -> u8 {
    if screen_kind.is_glue() {
        GLUE_GLOBAL_STRING_MASK
    } else {
        GAME_GLOBAL_STRING_MASK
    }
}

#[cfg(not(all(feature = "retail-12-1-5", not(feature = "client-ptr"))))]
fn global_string_mask(screen_kind: crate::screen::ScreenKind) -> u8 {
    let _ = screen_kind;
    GAME_GLOBAL_STRING_MASK
}

fn db2_row_visible(name: &str, screen_kind: crate::screen::ScreenKind) -> bool {
    if !retail_db2_masks_active() {
        return true;
    }
    #[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
    {
        let flags = sim_data_profile::global_string_flags_retail::get_global_string_flags(name)
            .expect("Retail GlobalStrings flags must cover every DB2 row");
        flags & global_string_mask(screen_kind) != 0
    }
    #[cfg(not(all(feature = "retail-12-1-5", not(feature = "client-ptr"))))]
    {
        let _ = (name, screen_kind);
        true
    }
}

/// Under the active Retail masks, string constants that duplicate DB2 rows
/// must not bypass the screen mask: DB2 publication owns those names.
fn string_constant_excluded_by_db2_mask(name: &str) -> bool {
    if !retail_db2_masks_active() {
        return false;
    }
    #[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
    {
        crate::global_strings::GLOBAL_STRINGS.contains_key(name)
    }
    #[cfg(not(all(feature = "retail-12-1-5", not(feature = "client-ptr"))))]
    {
        let _ = name;
        false
    }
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
        ExistingGlobalPolicy::Replace => {
            cfg!(feature = "client-wowforever")
                && matches!(table_get(state, global, name), Val::Function(_))
        }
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

fn clear_db2_global_strings(state: &mut LuaState, global: Val, secure_global: Option<Val>) {
    for (name, _) in crate::global_strings::GLOBAL_STRINGS.entries() {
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
    screen_kind: crate::screen::ScreenKind,
) {
    for defs in STRING_DEFS {
        for &(name, value) in defs.iter() {
            if string_constant_excluded_by_db2_mask(name) {
                continue;
            }
            if should_set_global(state, global, name, existing_policy) {
                let resolved = resolve_lua_escapes(value);
                let lua_value = create_string(state, &resolved);
                table_set(state, global, name, lua_value);
            }
        }
    }
    let _ = screen_kind;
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
    string_data::GAME_ERROR_STRINGS,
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
    use crate::lua_api::WowLuaEnv;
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

    /// VERIFIED (Retail 12.1.5): Game bootstrap publishes Game-masked DB2
    /// rows to both environments; a real screen-mode crossing to Login
    /// republishes Glue rows only. Ordinary LOGINEXPLORATIONTEXT (Flags
    /// includes 2) stays; Game-only HOUSING_SETTINGS_LABEL (Flags 1, also a
    /// string constant) must stay absent after Glue restore, not leak back
    /// through register_string_constants.
    #[test]
    fn retail_game_glue_masks_filter_both_environments_and_republish_on_crossing() {
        if !crate::client_profile::is_active_retail_12_1_5() {
            return;
        }
        let env = WowLuaEnv::new_for_screen(ScreenKind::Game).unwrap();
        assert_game_mask(&env);
        env.exec("UnrelatedSentinel = 'keep-me'").unwrap();
        env.set_screen_mode(ScreenKind::Login);
        assert_glue_mask_after_crossing(&env);
        delete_glue_visible_rows(&env);
        env.restore_post_cleanup_globals();
        assert_glue_restore_does_not_leak_game_only_rows(&env);
    }

    fn assert_game_mask(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(rawget(_G, 'BACKPACK_TOOLTIP') == 'Backpack')
            assert(rawget(__secureenv, 'BACKPACK_TOOLTIP') == 'Backpack')
            assert(rawget(_G, 'ABILITY_INFO_BLOODELF1') == nil)
            assert(rawget(__secureenv, 'ABILITY_INFO_BLOODELF1') == nil)
            assert(rawget(_G, 'CRITERIA_TREE_OPERATOR_COMPLETE') == nil)
            assert(rawget(_G, 'ACCEPT') == 'Accept')
            assert(rawget(_G, 'RAID_TARGET_1') == 'Star')
            assert(rawget(__secureenv, 'RAID_TARGET_1') == 'Star')
            assert(rawget(_G, 'CHARACTER_CREATE_ACCEPT') == nil)
            assert(rawget(_G, 'HOUSING_SETTINGS_LABEL') == 'Housing')
            assert(rawget(_G, 'LOGINEXPLORATIONTEXT') ~= nil)
        "#,
        )
        .unwrap();
    }

    fn assert_glue_mask_after_crossing(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(rawget(_G, 'BACKPACK_TOOLTIP') == nil)
            assert(rawget(__secureenv, 'BACKPACK_TOOLTIP') == nil)
            assert(rawget(_G, 'ABILITY_INFO_BLOODELF1') == '- Enchanting skill increased.')
            assert(rawget(_G, 'ACCEPT') == 'Accept')
            assert(rawget(_G, 'RAID_TARGET_1') == 'Star')
            assert(rawget(__secureenv, 'RAID_TARGET_1') == 'Star')
            assert(rawget(_G, 'CHARACTER_CREATE_ACCEPT') == 'Accept')
            assert(rawget(_G, 'CRITERIA_TREE_OPERATOR_COMPLETE') == nil)
            assert(rawget(_G, 'HOUSING_SETTINGS_LABEL') == nil)
            assert(rawget(_G, 'LOGINEXPLORATIONTEXT') ~= nil)
            assert(rawget(_G, 'UnrelatedSentinel') == 'keep-me')
        "#,
        )
        .unwrap();
    }

    fn delete_glue_visible_rows(env: &WowLuaEnv) {
        env.exec(
            "BACKPACK_TOOLTIP = nil; ABILITY_INFO_BLOODELF1 = nil; ".to_owned()
                + "HOUSING_SETTINGS_LABEL = nil; LOGINEXPLORATIONTEXT = nil",
        )
        .unwrap();
    }

    fn assert_glue_restore_does_not_leak_game_only_rows(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(rawget(_G, 'BACKPACK_TOOLTIP') == nil)
            assert(rawget(_G, 'ABILITY_INFO_BLOODELF1') == '- Enchanting skill increased.')
            assert(rawget(_G, 'HOUSING_SETTINGS_LABEL') == nil)
            assert(rawget(_G, 'LOGINEXPLORATIONTEXT') ~= nil)
        "#,
        )
        .unwrap();
    }

    /// `new_for_screen(Login)` prepares Glue globals while `SimState`
    /// still starts at Game, so the first `set_screen_mode(Game)` must
    /// republish Game rows even though the stored kind never changed.
    #[test]
    fn retail_first_game_mode_after_glue_bootstrap_republishes_game_rows() {
        if !crate::client_profile::is_active_retail_12_1_5() {
            return;
        }
        let env = WowLuaEnv::new_for_screen(ScreenKind::Login).unwrap();
        assert_glue_bootstrap_mask(&env);
        env.set_screen_mode(ScreenKind::Game);
        assert_game_mask(&env);
    }

    fn assert_glue_bootstrap_mask(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(rawget(_G, 'BACKPACK_TOOLTIP') == nil)
            assert(rawget(_G, 'ABILITY_INFO_BLOODELF1') == '- Enchanting skill increased.')
            assert(rawget(_G, 'HOUSING_SETTINGS_LABEL') == nil)
            assert(rawget(_G, 'LOGINEXPLORATIONTEXT') ~= nil)
        "#,
        )
        .unwrap();
    }
}
