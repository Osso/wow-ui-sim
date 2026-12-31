//! Shared PTR/Forever SD/HD inputs and PTR-only 70493 consumer declarations.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    let (namespace, enums) = register_shared_game_rules(state)?;
    if ACTIVE == ClientProfile::Ptr {
        register_ptr_game_rules(state, namespace, enums)?;
    }
    Ok(())
}

fn register_shared_game_rules(state: &mut LuaState) -> LuaResult<(GcRef<Table>, Val)> {
    let namespace = super::helpers::ensure_namespace(state, "C_GameRules")?;
    let functions: &[(&str, rilua::RustFn)] = &[
        ("IsSDHDToggleEnabled", is_sd_hd_toggle_enabled),
        ("AccountHasSDEnabled", account_has_sd_enabled),
        ("SetSDHDToggleValue", set_sd_hd_toggle_value),
    ];
    for &(name, function) in functions {
        table_set_rust_fn(state, namespace, name, function)?;
    }
    let enums = super::helpers::ensure_enum_table(state);
    register_usage_locations(state, enums);
    Ok((namespace, enums))
}

fn register_ptr_game_rules(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    enums: Val,
) -> LuaResult<()> {
    #[cfg(feature = "client-ptr")]
    register_ptr_models(state)?;
    let store = super::helpers::ensure_namespace(state, "C_StorePublic")?;
    table_set_rust_fn(
        state,
        store,
        "IsRewardsShopEnabled",
        is_rewards_shop_enabled_store,
    )?;
    table_set_rust_fn(
        state,
        namespace,
        "IsRewardsShopEnabled",
        is_rewards_shop_enabled_rules,
    )?;
    table_set_rust_fn(state, namespace, "IsHardcoreActive", is_hardcore_active)?;
    table_set_rust_fn(
        state,
        namespace,
        "IsSelfFoundAllowed",
        is_self_found_allowed,
    )?;
    register_splash_queries(state, namespace)?;
    register_recent_allies_categories(state, enums);
    Ok(())
}

#[cfg(feature = "client-ptr")]
fn register_ptr_models(state: &mut LuaState) -> LuaResult<()> {
    super::ptr_store_override::register(state)?;
    super::ptr_functions::register(state)?;
    super::talebound::register(state)
}

/// Glue and game (VERIFIED, answer 465). They return what the server sent last.
fn register_splash_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 3] = [
        ("GetActiveGameModeForSplashScreen", splash_game_mode),
        (
            "GetActiveGameModeRecIdForSplashScreen",
            splash_game_mode_record,
        ),
        ("ShouldShowGameModeSplashScreen", show_game_mode_splash),
    ];
    for (name, function) in functions {
        table_set_rust_fn(state, namespace, name, function)?;
    }
    Ok(())
}

fn splash_game_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = borrow_state(state)?.game_rules.splash_game_mode;
    push_optional_number(state, mode)
}

fn splash_game_mode_record(state: &mut LuaState) -> LuaResult<u32> {
    let record = borrow_state(state)?.game_rules.splash_game_mode_record;
    push_optional_number(state, record)
}

fn push_optional_number(state: &mut LuaState, value: Option<i32>) -> LuaResult<u32> {
    state.push(value.map_or(Val::Nil, |number| Val::Num(f64::from(number))));
    Ok(1)
}

fn show_game_mode_splash(state: &mut LuaState) -> LuaResult<u32> {
    let show = borrow_state(state)?.game_rules.show_game_mode_splash;
    state.push(Val::Bool(show));
    Ok(1)
}

pub(super) fn rewards_shop_mirror(cvars: &crate::cvars::CVarStorage) -> LuaResult<bool> {
    cvars
        .get_server_mirrored_bool("rewardsShopEnabled")
        .ok_or_else(|| rilua::runtime_error("missing-input: PTR rewardsShopEnabled mirror"))
}

fn is_rewards_shop_enabled_store(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = rewards_shop_mirror(&borrow_state(state)?.cvars)?;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn is_rewards_shop_enabled_rules(state: &mut LuaState) -> LuaResult<u32> {
    let rule_key = super::c_game_rules::key_from_name(state, "RewardsShopFlags");
    let enabled = {
        let sim = borrow_state(state)?;
        let store_enabled = if ACTIVE == ClientProfile::Ptr {
            sim.cvars
                .get_server_mirrored_bool("bpayStoreEnable")
                .ok_or_else(|| {
                    rilua::runtime_error(
                        "missing-input: C_GameRules.IsRewardsShopEnabled has no bpayStoreEnable server value",
                    )
                })?
        } else {
            sim.cvars.get_bool("bpayStoreEnable")
        };
        rewards_shop_mirror(&sim.cvars)?
            && (store_enabled
                || sim
                    .cvars
                    .get_server_mirrored_bool("rewardsShopOverrideEnabled")
                    .ok_or_else(|| {
                        rilua::runtime_error("missing-input: PTR rewardsShopOverrideEnabled mirror")
                    })?)
            && sim.game_rules.rule_set_marker != 0
            && sim
                .game_rules
                .rules
                .get(&rule_key)
                .and_then(|rule| rule.integer_value)
                .is_some_and(|flags| flags & 1 != 0)
    };
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn is_hardcore_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = super::c_game_rules::read_numeric_rule_active(state, 10)?;
    state.push(Val::Bool(active));
    Ok(1)
}

fn is_self_found_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = super::c_game_rules::read_numeric_rule_active(state, 22)?;
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn is_sd_hd_toggle_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.game_rules.sd_hd_toggle_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn account_has_sd_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.game_rules.account_has_sd_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_sd_hd_toggle_value(state: &mut LuaState) -> LuaResult<u32> {
    let set_to_sd = bool::from_stack(state, 1)?;
    let usage_location = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.game_rules.account_has_sd_enabled = set_to_sd;
    sim.game_rules.sd_toggle_usage_location = Some(usage_location);
    Ok(0)
}

fn register_usage_locations(state: &mut LuaState, enums: Val) {
    // PTR 70493 GameRulesDocumentation.lua:467–477; Forever 70634:419–430.
    publish(
        state,
        enums,
        "SdToggleUsageLocationUI",
        &[
            ("BeforeLogin", 0),
            ("CharacterCreation", 1),
            ("BarberShop", 2),
            ("OptionsMenu", 3),
        ],
    );
    publish(
        state,
        enums,
        "SdToggleUsageLocationUIMeta",
        &[("MinValue", 0), ("MaxValue", 3), ("NumValues", 4)],
    );
}

fn register_recent_allies_categories(state: &mut LuaState, enums: Val) {
    // 70493 RecentAlliesConstantsDocumentation.lua:6–18.
    publish(
        state,
        enums,
        "RecentAlliesInteractionCategoryFilter",
        &[
            ("Professions", 0),
            ("PvP", 1),
            ("Raiding", 2),
            ("Dungeons", 3),
            ("Delves", 4),
            ("Questing", 5),
        ],
    );
    publish(
        state,
        enums,
        "RecentAlliesInteractionCategoryFilterMeta",
        &[("MinValue", 0), ("MaxValue", 5), ("NumValues", 6)],
    );
}

fn publish(state: &mut LuaState, enums: Val, name: &str, fields: &[(&str, i32)]) {
    let table = super::helpers::ensure_paired_table_field(state, enums, name)
        .expect("Enum group must have a secure registration peer");
    for &(field, value) in fields {
        super::helpers::set_namespace_member(state, table, field, Val::Num(f64::from(value)))
            .expect("Enum group must have a secure registration peer");
    }
}
