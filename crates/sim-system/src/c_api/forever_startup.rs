use crate::c_api::helpers::ensure_namespace;
#[cfg(modern_retail_api)]
use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_api::methods::{borrow_state_mut, table_get, val_to_string};
#[cfg(modern_retail_api)]
use crate::lua_api::methods::{create_string, create_table_with_fields};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub use sim_base::c_api::forever_startup::BankTabData;
pub use sim_base::c_api::forever_startup::ExternalEvent;
#[cfg(modern_retail_api)]
pub use sim_base::c_api::forever_startup::PurchasableBankTab;
use sim_base::c_api::forever_startup::read_bank_type;
pub(crate) use sim_base::c_api::forever_startup::read_current_cvar;

pub fn register_common_startup(state: &mut LuaState) -> LuaResult<()> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        let ping = ensure_namespace(state, "C_Ping")?;
        table_set_rust_fn_static(state, ping, "IsPingSystemEnabled", ping_enabled)?;
    }
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        // Both pins declare PaperDollInfoDocumentation.lua:11–18 (no-argument bool).
        let paper_doll = ensure_namespace(state, "C_PaperDollInfo")?;
        table_set_rust_fn_static(
            state,
            paper_doll,
            "AmmoNeeded",
            super::ammo_slot::ammo_needed,
        )?;
        let spell = ensure_namespace(state, "C_Spell")?;
        table_set_rust_fn_static(state, spell, "GetTargetSpellID", target_spell_id)?;
    }
    Ok(())
}

pub fn register_ptr_startup(state: &mut LuaState) -> LuaResult<()> {
    // User-decided scenario defaults, not native game-type policy.
    // PTR BattleNetDocumentation.lua:272 and RecentAlliesDocumentation.lua:69.
    let battle_net = ensure_namespace(state, "C_BattleNet")?;
    table_set_rust_fn_static(
        state,
        battle_net,
        "IsFriendTagSupportedForCurrentGameType",
        ptr_social_supported,
    )?;
    let recent_allies = ensure_namespace(state, "C_RecentAllies")?;
    table_set_rust_fn_static(
        state,
        recent_allies,
        "IsInteractionCategoryFilterSupportedForCurrentGameType",
        ptr_social_supported,
    )?;
    Ok(())
}

pub fn register_forever_startup(state: &mut LuaState) -> LuaResult<()> {
    register_external_event(state)?;
    register_friend_tag_policy(state)?;
    register_character_queries(state)?;
    // Retail and PTR read the scoreboard: `c_pvp::is_match_complete`.
    let pvp = ensure_namespace(state, "C_PvP")?;
    table_set_rust_fn_static(state, pvp, "IsMatchComplete", match_complete)?;
    register_services(state)?;
    // The Forever consumer expects parallel arrays; native defaults are unknown.
    let account = ensure_namespace(state, "C_AccountServices")?;
    table_set_rust_fn_static(
        state,
        account,
        "GetPreferredDatacenterLocalities",
        preferred_datacenter_localities,
    )?;
    let cvar = ensure_namespace(state, "C_CVar")?;
    // Forever 70532 CVarDocumentation.lua:171 and :114; both return no values.
    table_set_rust_fn_static(state, cvar, "SetTempCVar", set_temporary_cvar)?;
    table_set_rust_fn_static(state, cvar, "RemoveTempCVar", remove_temporary_cvar)
}

// Forever BattleNetDocumentation.lua:272–285. VERIFIED R88h217: this
// game-type selector is independent of account capability; only Delves is excluded.
fn register_friend_tag_policy(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_BattleNet")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsFriendTagSupportedForCurrentGameType",
        friend_tag_supported,
    )?;
    let recent_allies = ensure_namespace(state, "C_RecentAllies")?;
    table_set_rust_fn_static(
        state,
        recent_allies,
        "IsInteractionCategoryFilterSupportedForCurrentGameType",
        interaction_filter_supported,
    )
}

/// INFERRED: Forever does not support the recent allies, so it offers no filter for them.
fn interaction_filter_supported(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn friend_tag_supported(state: &mut LuaState) -> LuaResult<u32> {
    let tag = i32::from_stack(state, 1)?;
    // 70707 BattleNetFriendTag enum (0–9), Delves=4.
    state.push(Val::Bool((0..=9).contains(&tag) && tag != 4));
    Ok(1)
}

fn set_temporary_cvar(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let value = match crate::lua_bridge::stack_val(state, 2) {
        Val::Nil => {
            return Err(rilua::runtime_error(
                "SetTempCVar: unmodelled nil-value case; native semantics are unknown",
            ));
        }
        // Original Gamepad/Core.lua supplies numbers to the cstring argument.
        Val::Num(number) => number.to_string(),
        _ => String::from_stack(state, 2)?,
    };
    borrow_state(state)?.cvars.set_temporary(&name, &value);
    Ok(0)
}

fn remove_temporary_cvar(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    borrow_state(state)?.cvars.remove_temporary(&name);
    Ok(0)
}

fn register_services(state: &mut LuaState) -> LuaResult<()> {
    let housing = ensure_namespace(state, "C_Housing")?;
    // C_TTSSettings is owned by the persisted c_tts_settings model, which
    // init_lua_state registers after these globals (docs/specs/c-factory-cf2-tts.md).
    table_set_rust_fn_static(state, housing, "IsInsideHouseOrPlot", inside_house_or_plot)
}

fn ping_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.forever_startup.ping_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn inside_house_or_plot(state: &mut LuaState) -> LuaResult<u32> {
    let inside = borrow_state(state)?.housing.current_housing_area.is_some();
    state.push(Val::Bool(inside));
    Ok(1)
}

fn register_character_queries(state: &mut LuaState) -> LuaResult<()> {
    LuaApiMut::register_function(state, "IsCursorVisible", cursor_visible)?;
    let bank = ensure_namespace(state, "C_Bank")?;
    table_set_rust_fn_static(
        state,
        bank,
        "ShouldUsePlayerBagsInBank",
        should_use_player_bags_in_bank,
    )
}

#[cfg(modern_retail_api)]
pub fn register_modern_shared_startup(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::WowForever {
        return Ok(());
    }
    register_character_queries(state)?;
    let account = ensure_namespace(state, "C_AccountServices")?;
    table_set_rust_fn_static(
        state,
        account,
        "GetPreferredDatacenterLocalities",
        preferred_datacenter_localities,
    )?;
    let cvar = ensure_namespace(state, "C_CVar")?;
    table_set_rust_fn_static(state, cvar, "SetTempCVar", set_temporary_cvar)?;
    table_set_rust_fn_static(state, cvar, "RemoveTempCVar", remove_temporary_cvar)
}

fn preferred_datacenter_localities(state: &mut LuaState) -> LuaResult<u32> {
    let ids = create_table(state);
    let names = create_table(state);
    state.push(ids);
    state.push(names);
    Ok(2)
}

fn cursor_visible(state: &mut LuaState) -> LuaResult<u32> {
    let visible = !borrow_state(state)?.forever_startup.cursor_hidden;
    state.push(Val::Bool(visible));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub fn can_purchase_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = i32::from_stack(state, 1)?;
    let allowed = borrow_state(state)?
        .forever_startup
        .purchasable_bank_types
        .contains(&bank_type);
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn should_use_player_bags_in_bank(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .forever_startup
        .should_use_player_bags_in_bank;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub fn set_should_use_player_bags_in_bank(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(enabled) = stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "A_Admin.SetShouldUsePlayerBagsInBank expects a boolean",
        ));
    };
    borrow_state_mut(state)?
        .forever_startup
        .should_use_player_bags_in_bank = enabled;
    Ok(0)
}

#[cfg(modern_retail_api)]
pub fn are_any_bank_types_viewable(state: &mut LuaState) -> LuaResult<u32> {
    let viewable = !borrow_state(state)?
        .forever_startup
        .viewable_bank_types
        .is_empty();
    state.push(Val::Bool(viewable));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub fn can_view_bank(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = read_bank_type(stack_val(state, 1))?;
    let viewable = borrow_state(state)?
        .forever_startup
        .viewable_bank_types
        .contains(&bank_type);
    state.push(Val::Bool(viewable));
    Ok(1)
}

pub fn set_bank_viewable_types(state: &mut LuaState) -> LuaResult<u32> {
    let types = read_bank_type_ids(state, stack_val(state, 1))?;
    borrow_state_mut(state)?.forever_startup.viewable_bank_types = types;
    Ok(0)
}

#[cfg(modern_retail_api)]
pub fn fetch_purchased_bank_tab_data(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = read_bank_type(stack_val(state, 1))?;
    let tabs = borrow_state(state)?
        .forever_startup
        .purchased_bank_tabs
        .get(&bank_type)
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    for (index, tab) in tabs.iter().enumerate() {
        let row = create_bank_tab_data(state, bank_type, tab);
        set_table_array(state, result, (index + 1) as i64, row);
    }
    state.push(result);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn create_bank_tab_data(state: &mut LuaState, bank_type: i32, tab: &BankTabData) -> Val {
    let name = create_string(state, &tab.name);
    let cleanup = create_string(state, &tab.tab_cleanup_confirmation);
    let header = create_string(state, &tab.tab_name_edit_box_header);
    create_table_with_fields(
        state,
        &[
            ("ID", Val::Num(f64::from(tab.id))),
            ("bankType", Val::Num(f64::from(bank_type))),
            ("name", name),
            ("icon", Val::Num(f64::from(tab.icon))),
            ("depositFlags", Val::Num(f64::from(tab.deposit_flags))),
            ("tabCleanupConfirmation", cleanup),
            ("tabNameEditBoxHeader", header),
        ],
    )
}

pub fn set_purchased_bank_tab_data(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = read_bank_type(stack_val(state, 1))?;
    let tabs = parse_bank_tab_data(state, stack_val(state, 2))?;
    borrow_state_mut(state)?
        .forever_startup
        .purchased_bank_tabs
        .insert(bank_type, tabs);
    Ok(0)
}

fn parse_bank_tab_data(state: &mut LuaState, value: Val) -> LuaResult<Vec<BankTabData>> {
    let Val::Table(array) = value else {
        return Err(rilua::runtime_error(
            "A_Admin.SetPurchasedBankTabData expects an array",
        ));
    };
    let length = state
        .gc
        .tables
        .get(array)
        .ok_or_else(|| rilua::runtime_error("invalid bank tab array"))?
        .array_len();
    (1..=length)
        .map(|index| {
            let row = state
                .gc
                .tables
                .get(array)
                .map(|table| table.get_int(index as i64))
                .unwrap_or(Val::Nil);
            parse_bank_tab(state, row, index)
        })
        .collect()
}

fn parse_bank_tab(state: &mut LuaState, row: Val, index: usize) -> LuaResult<BankTabData> {
    if !matches!(row, Val::Table(_)) {
        return Err(rilua::runtime_error(format!(
            "bank tabs[{index}] must be a record table"
        )));
    }
    Ok(BankTabData {
        id: read_bank_tab_number(state, row, "ID", index)?,
        name: read_bank_tab_text(state, row, "name", index)?,
        icon: read_bank_tab_number(state, row, "icon", index)?,
        deposit_flags: read_bank_tab_number(state, row, "depositFlags", index)?,
        tab_cleanup_confirmation: read_bank_tab_text(state, row, "tabCleanupConfirmation", index)?,
        tab_name_edit_box_header: read_bank_tab_text(state, row, "tabNameEditBoxHeader", index)?,
    })
}

fn read_bank_tab_number(
    state: &mut LuaState,
    row: Val,
    field: &str,
    index: usize,
) -> LuaResult<u32> {
    match table_get(state, row, field) {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&value) =>
        {
            Ok(value as u32)
        }
        _ => Err(rilua::runtime_error(format!(
            "bank tabs[{index}].{field} must be an unsigned integer"
        ))),
    }
}

fn read_bank_tab_text(
    state: &mut LuaState,
    row: Val,
    field: &str,
    index: usize,
) -> LuaResult<String> {
    let value = table_get(state, row, field);
    val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error(format!("bank tabs[{index}].{field} must be a string")))
}

fn read_bank_type_ids(state: &LuaState, value: Val) -> LuaResult<Vec<i32>> {
    let Val::Table(array) = value else {
        return Err(rilua::runtime_error(
            "A_Admin.SetBankViewableTypes expects an array",
        ));
    };
    let table = state
        .gc
        .tables
        .get(array)
        .ok_or_else(|| rilua::runtime_error("invalid bank type array"))?;
    table
        .array_slice()
        .iter()
        .map(|value| read_bank_type(*value))
        .collect()
}

#[cfg(modern_retail_api)]
pub fn next_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = i32::from_stack(state, 1)?;
    let host = borrow_state(state)?;
    let offer = host.forever_startup.next_bank_tabs.get(&bank_type).cloned();
    let money = host.player.money;
    drop(host);
    let value = offer.as_ref().map_or(Val::Nil, |offer| {
        create_bank_offer_table(state, offer, bank_offer_affordable(offer, money))
    });
    state.push(value);
    Ok(1)
}

/// R88h267 VERIFIED (70688): an existing offer's canAfford is exactly
/// character money >= offered tab cost; equality is sufficient and no
/// max-tab or ownership test is folded in.
#[cfg(modern_retail_api)]
fn bank_offer_affordable(offer: &PurchasableBankTab, money: i64) -> bool {
    money >= 0 && (money as u64) >= offer.tab_cost
}

#[cfg(modern_retail_api)]
fn create_bank_offer_table(
    state: &mut LuaState,
    offer: &PurchasableBankTab,
    can_afford: bool,
) -> Val {
    let title = create_string(state, &offer.purchase_prompt_title);
    let body = create_string(state, &offer.purchase_prompt_body);
    let confirmation = create_string(state, &offer.purchase_prompt_confirmation);
    create_table_with_fields(
        state,
        &[
            ("tabCost", Val::Num(offer.tab_cost as f64)),
            ("canAfford", Val::Bool(can_afford)),
            ("purchasePromptTitle", title),
            ("purchasePromptBody", body),
            ("purchasePromptConfirmation", confirmation),
        ],
    )
}

#[cfg(modern_retail_api)]
pub fn has_max_bank_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = i32::from_stack(state, 1)?;
    let has_max = borrow_state(state)?
        .forever_startup
        .max_bank_tab_types
        .contains(&bank_type);
    state.push(Val::Bool(has_max));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub fn bank_locked_reason(state: &mut LuaState) -> LuaResult<u32> {
    let bank_type = i32::from_stack(state, 1)?;
    let reason = borrow_state(state)?
        .forever_startup
        .bank_locked_reasons
        .get(&bank_type)
        .copied();
    state.push(reason.map_or(Val::Nil, |reason| Val::Num(f64::from(reason))));
    Ok(1)
}

fn match_complete(state: &mut LuaState) -> LuaResult<u32> {
    let complete = borrow_state(state)?.forever_startup.match_complete;
    state.push(Val::Bool(complete));
    Ok(1)
}

fn target_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.forever_startup.target_spell_id;
    // The no-target native value is unknown; nil is the simulator scenario default.
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn register_external_event(state: &mut LuaState) -> LuaResult<()> {
    let external = ensure_namespace(state, "C_ExternalEventURL")?;
    table_set_rust_fn_static(state, external, "CanShow", external_can_show)?;
    table_set_rust_fn_static(state, external, "HasURL", external_has_url)?;
    table_set_rust_fn_static(state, external, "IsNew", external_is_new)?;
    table_set_rust_fn_static(state, external, "LaunchURL", external_launch_url)
}

// INFERRED: the host records the launch request; it never opens a browser.
fn external_launch_url(state: &mut LuaState) -> LuaResult<u32> {
    let url = borrow_state(state)?
        .forever_startup
        .external_event
        .as_ref()
        .map(|event| event.url.clone())
        .filter(|url| !url.is_empty());
    let launched = url.is_some();
    if let Some(url) = url {
        borrow_state_mut(state)?.last_launched_url = Some(url);
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "EXTERNAL_EVENT_LAUNCH_URL_RESULT",
        &[Val::Bool(launched)],
    )?;
    Ok(0)
}

fn external_can_show(state: &mut LuaState) -> LuaResult<u32> {
    push_external_flag(state, |event| event.can_show)
}

fn external_has_url(state: &mut LuaState) -> LuaResult<u32> {
    push_external_flag(state, |event| !event.url.is_empty())
}

fn external_is_new(state: &mut LuaState) -> LuaResult<u32> {
    push_external_flag(state, |event| event.is_new)
}

fn push_external_flag(state: &mut LuaState, query: fn(&ExternalEvent) -> bool) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .forever_startup
        .external_event
        .as_ref()
        .is_some_and(query);
    state.push(Val::Bool(value));
    Ok(1)
}

fn ptr_social_supported(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}
