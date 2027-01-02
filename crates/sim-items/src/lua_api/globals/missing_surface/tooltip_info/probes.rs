use super::super::{
    LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_COMPANION_PET, TOOLTIP_TYPE_ITEM, TOOLTIP_TYPE_SPELL,
};
use super::builders::empty_tooltip;
use super::builders::push_plain_line;
use super::builders::push_tooltip_line;
use super::builders::stamp_data_instance;
use super::sources::tooltip_for_currency;
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
use super::sources::trade_skill_item_id;
use super::unit::tooltip_for_unit;
use crate::c_api::tooltip_getter_args::optional_signed;
use crate::c_api::tooltip_getter_args::signed;
use crate::c_api::tooltip_getter_args::slot_number;
use crate::lua_api::globals::currency_data;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The usage text of a getter, as its documentation gives the arguments.
macro_rules! usage {
    ($call:literal) => {
        concat!("Usage: local data = C_TooltipInfo.", $call)
    };
}

pub fn equipment_set_action_tooltip_enabled() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub fn c_tooltip_get_currency_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = signed(state, 1, usage!("GetCurrencyByID(currencyID [, amount])"))?;
    let amount = optional_signed(state, 2, usage!("GetCurrencyByID(currencyID [, amount])"))?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE == ClientProfile::WowForever && !currency_data::forever_has_currency_type(currency_id)
    {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    }
    if ACTIVE.shares_retail_12_api() {
        let amount = currency_tooltip_amount(amount);
        let Some(tooltip) = crate::c_api::c_tooltip_info_currency::build_currency_tooltip(
            state,
            currency_id,
            amount,
        )?
        else {
            return crate::c_api::tooltip_data::unknown_getter_failure();
        };
        state.push(tooltip);
        return Ok(1);
    }
    #[cfg(feature = "client-mists")]
    let tooltip = super::mists_currency::build(state, currency_id, amount)?;
    #[cfg(not(feature = "client-mists"))]
    let tooltip = currency_data::get_currency_by_id(currency_id)
        .map(|currency| tooltip_for_currency(state, currency, amount));
    let tooltip = tooltip.unwrap_or_else(|| {
        use super::super::TOOLTIP_TYPE_CURRENCY;
        empty_tooltip(state, TOOLTIP_TYPE_CURRENCY)
    });
    state.push(tooltip);
    Ok(1)
}

fn currency_tooltip_amount(amount: Option<i32>) -> Option<i32> {
    // VERIFIED R88h222 supplement: absent display amount has a clear presence flag.
    // UNKNOWN native omitted public quantity; INFERRED preserve absence for Forever.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        amount
    } else {
        Some(amount.unwrap_or(0))
    }
}

pub fn c_tooltip_get_currency_token(state: &mut LuaState) -> LuaResult<u32> {
    let index = slot_number(state, 1, usage!("GetCurrencyToken(tokenIndex)"))?;
    let entry = crate::c_api::item_spell::read_currency_list_entry(state, index)?;
    push_currency_entry_tooltip(state, entry.as_ref().filter(|row| !row.is_header))
}

pub fn c_tooltip_get_backpack_token(state: &mut LuaState) -> LuaResult<u32> {
    let index = slot_number(state, 1, usage!("GetBackpackToken(index)"))?;
    let entry = crate::c_api::item_spell::read_backpack_currency_entry(state, index)?;
    push_currency_entry_tooltip(state, entry)
}

fn push_currency_entry_tooltip(
    state: &mut LuaState,
    entry: Option<&currency_data::CurrencyEntry>,
) -> LuaResult<u32> {
    use super::super::TOOLTIP_TYPE_CURRENCY;
    let tooltip = match entry {
        Some(entry) if cfg!(feature = "retail-12-1-5") => {
            let amount = live_currency_quantity(state, entry.currency_id)?;
            crate::c_api::c_tooltip_info_currency::build_currency_tooltip(
                state,
                entry.currency_id,
                amount,
            )?
            .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_CURRENCY))
        }
        Some(entry) if cfg!(feature = "client-wowforever") => {
            let amount = live_currency_quantity(state, entry.currency_id)?;
            tooltip_for_currency(state, entry, amount)
        }
        #[cfg(feature = "client-mists")]
        Some(entry) => super::mists_currency::build(state, entry.currency_id, None)?
            .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_CURRENCY)),
        #[cfg(not(feature = "client-mists"))]
        Some(entry) => tooltip_for_currency(state, entry, None),
        None => empty_tooltip(state, TOOLTIP_TYPE_CURRENCY),
    };
    state.push(tooltip);
    Ok(1)
}

fn live_currency_quantity(state: &LuaState, currency_id: i32) -> LuaResult<Option<i32>> {
    Ok(borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .map(|info| info.quantity))
}

/// Vanilla, TBC and Wrath pass a TradeSkillFrame row, not a recipe ID.
pub fn trade_skill_tooltip_item(
    state: &LuaState,
    index: i32,
    reagent: Option<i32>,
) -> LuaResult<Option<u32>> {
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    return crate::lua_api::globals::real::classic_trade_skill::tooltip_item(state, index, reagent);
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )))]
    {
        let _ = state;
        Ok(trade_skill_item_id(index, reagent))
    }
}

pub fn c_tooltip_get_companion_pet(state: &mut LuaState) -> LuaResult<u32> {
    let pet_id = Option::<String>::from_stack(state, 1)?;
    let tooltip = pet_id
        .as_deref()
        .and_then(|pet_id| tooltip_for_companion_pet(state, pet_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_COMPANION_PET));
    state.push(tooltip);
    Ok(1)
}

pub fn tooltip_for_companion_pet(state: &mut LuaState, pet_id: &str) -> Option<Val> {
    let pet = {
        let sim = borrow_state(state).ok()?;
        sim.world
            .pets
            .iter()
            .find(|pet| pet.pet_id == pet_id)
            .cloned()
    }?;

    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_COMPANION_PET);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_plain_line(state, lines, 1, &pet.name);
    push_plain_line(
        state,
        lines,
        2,
        &format!("Level {} Battle Pet", pet.level.max(1)),
    );
    let pet_id = create_string(state, &pet.pet_id);
    table_set(state, tooltip, "id", pet_id);
    table_set(state, tooltip, "speciesID", Val::Num(pet.species_id as f64));
    state.top = saved_top;
    Some(tooltip)
}

// INFERRED: use the localized socket-type label for a supplied empty socket.
// Retail and Forever TooltipInfoDocumentation.lua:287 declares this getter.
pub fn tooltip_for_empty_socket(state: &mut LuaState, index: i32) -> Val {
    use crate::lua_api::globals::missing_surface::item_socket_info;
    use crate::lua_api::methods::val_to_string;
    if !cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    }
    let Some(kind) = item_socket_info::socket_type_name(state, index) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    let key = format!("EMPTY_SOCKET_{}", kind.to_ascii_uppercase());
    let value = table_get(state, Val::Table(state.global), &key);
    let label = val_to_string(state, value);
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    if let Some(text) = label {
        let saved_top = state.top;
        state.push(tooltip);
        stamp_data_instance(state, tooltip);
        let lines = table_get(state, tooltip, "lines");
        push_plain_line(state, lines, 1, &text);
        state.top = saved_top;
    }
    tooltip
}

pub fn c_tooltip_get_minimap_mouseover(state: &mut LuaState) -> LuaResult<u32> {
    use super::super::TOOLTIP_TYPE_MINIMAP_MOUSEOVER;
    let (zone, subzone) = {
        let sim = borrow_state(state)?;
        (sim.world.zone_name.clone(), sim.world.sub_zone_name.clone())
    };
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_MINIMAP_MOUSEOVER);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    for (offset, text) in [zone, subzone]
        .iter()
        .filter(|text| !text.is_empty())
        .enumerate()
    {
        push_tooltip_line(
            state,
            lines,
            offset as i64 + 1,
            LINE_TYPE_SPELL_NAME,
            text,
            None,
            false,
        );
    }
    Ok(1)
}

pub fn c_tooltip_get_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let Some(tooltip) = tooltip_for_unit(state, &unit)? else {
        return Ok(0);
    };
    state.push(tooltip);
    Ok(1)
}

fn achievement_payload_enabled() -> bool {
    // VERIFIED (tooltip-326): Retail, PTR and Forever declare this
    // getter identically (number argument). On Forever/PTR this is
    // accessor-level (TooltipDataHandler) with no selected opener:
    // Forever loads Classic PetCollection (no SetAchievementByID
    // caller), and the Shared opener is not selected by this fixture
    // on PTR. INFERRED: the Mists `SetAchievementByID` method shows
    // the same rows. Other profiles keep the prior placeholder.
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
    )
}

pub fn c_tooltip_get_achievement_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = signed(state, 1, usage!("GetAchievementByID(achievementID)"))?;
    // VERIFIED (tooltip-326): declaring profiles share the type-12 payload.
    if achievement_payload_enabled() {
        let tooltip = crate::c_api::c_tooltip_info_hyperlink::catalog::tooltip_for_achievement_id(
            state,
            achievement_id,
        )?;
        state.push(tooltip.unwrap_or(Val::Nil));
        return Ok(1);
    }
    let name = borrow_state(state)?
        .achievements
        .get(&achievement_id)
        .map(|a| a.name.clone());
    let Some(name) = name else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_SPELL);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_plain_line(state, lines, 1, &name);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) use crate::c_api::c_tooltip_info_instance_lock::get_encounters as c_tooltip_get_instance_lock_encounters_complete;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub fn c_tooltip_get_instance_lock_encounters_complete(state: &mut LuaState) -> LuaResult<u32> {
    let _difficulty_id = Option::<i32>::from_stack(state, 1)?;
    let _lock_id = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

pub fn c_tooltip_get_quest_currency(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return crate::c_api::c_tooltip_info_currency::get_quest_currency(state);
    }
    let _quest_type = Option::<String>::from_stack(state, 1)?;
    let _currency_index = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

pub fn c_tooltip_get_quest_log_currency(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        // PTR and Forever declare the same arguments; payload semantics follow Retail by inference.
        return crate::c_api::c_tooltip_info_currency::get_quest_log_currency(state);
    }
    let _currency_type = Option::<i32>::from_stack(state, 1)?;
    let _index = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}
