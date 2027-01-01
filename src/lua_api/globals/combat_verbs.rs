use crate::c_api::action_usability::may_cast_from_slot;
use crate::c_api::mount_summon;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) use sim_base::lua_api::globals::combat_verbs::reserve_cast_id;
use sim_base::lua_api::globals::combat_verbs::send_cast;
use sim_combat::lua_api::globals::combat_verbs::BUTTON_STATE_NORMAL;
use sim_combat::lua_api::globals::combat_verbs::BUTTON_STATE_PUSHED;
use sim_combat::lua_api::globals::combat_verbs::action_button_up;
use sim_combat::lua_api::globals::combat_verbs::button_state_is;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::cancel_or_cast_spell;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::cast_item_spell;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) use sim_combat::lua_api::globals::combat_verbs::cast_recipe;
use sim_combat::lua_api::globals::combat_verbs::cast_spell;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::cast_spell_by_id;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::cast_spell_by_name;
#[cfg(modern_retail_api)]
pub(crate) use sim_combat::lua_api::globals::combat_verbs::execute_spell_on_held_item;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::execute_spell_on_unit;
use sim_combat::lua_api::globals::combat_verbs::fail_cast;
use sim_combat::lua_api::globals::combat_verbs::has_mainline_combat_commands;
use sim_combat::lua_api::globals::combat_verbs::multi_action_button_up;
use sim_combat::lua_api::globals::combat_verbs::multi_bar_button_from_stack;
use sim_combat::lua_api::globals::combat_verbs::named_recipient;
use sim_combat::lua_api::globals::combat_verbs::read_action_slot;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::read_unit_argument;
use sim_combat::lua_api::globals::combat_verbs::receive_sent_cast;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) use sim_combat::lua_api::globals::combat_verbs::refuse_recipe_during_cast;
use sim_combat::lua_api::globals::combat_verbs::register_attack_commands;
use sim_combat::lua_api::globals::combat_verbs::release_button_if_pushed;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::run_queued_cast;
use sim_combat::lua_api::globals::combat_verbs::set_button_state;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::combat_verbs::spell_cancel_queued_spell;
use sim_combat::lua_api::globals::combat_verbs::spell_stop_casting;
use sim_combat::lua_api::globals::combat_verbs::stack_u32;
pub(crate) use sim_combat::lua_api::globals::combat_verbs::start_spell_channel;
pub(crate) mod recovery;
mod refusal;
pub(crate) mod targeting_cursor;

fn dispatch_action_for_button(state: &mut LuaState, button: Val) -> LuaResult<bool> {
    let Some(slot) = read_action_slot(state, button) else {
        return Ok(false);
    };
    dispatch_action_slot(state, slot, None, None)
}

fn dispatch_action_slot(
    state: &mut LuaState,
    slot: u32,
    unit: Option<&str>,
    mouse_button: Option<String>,
) -> LuaResult<bool> {
    if dispatch_placed_macro(state, slot, mouse_button)? {
        return Ok(true);
    }
    dispatch_nonmacro_action_slot(state, slot, unit)
}

// INFERRED (R88h234 on Retail, all clients): use the existing macro-body executor. The tooltip is independent.
fn dispatch_placed_macro(
    state: &mut LuaState,
    slot: u32,
    mouse_button: Option<String>,
) -> LuaResult<bool> {
    let (body, macro_id) = {
        let sim = borrow_state(state)?;
        let entry = crate::c_api::action_macros::macro_at_action_slot(&sim, slot);
        let Some(entry) = entry else {
            return Ok(false);
        };
        (entry.body.clone(), sim.action_macros.get(&slot).copied())
    };
    super::spell_macro_verbs::execute_macro_text(state, &body, macro_id, mouse_button)?;
    Ok(true)
}

fn dispatch_nonmacro_action_slot(
    state: &mut LuaState,
    slot: u32,
    unit: Option<&str>,
) -> LuaResult<bool> {
    use crate::lua_api::state_types::CollectionAction;
    let (collection, spell_id) = {
        let sim = borrow_state(state)?;
        (
            sim.action_collections.get(&slot).cloned(),
            crate::c_api::spell_overrides::slot_spell(&sim, slot),
        )
    };
    match collection {
        #[cfg(feature = "retail-12-1-5")]
        Some(CollectionAction::BattlePet(guid)) => {
            return crate::c_api::c_pet_journal::activate_owned_pet(state, guid);
        }
        Some(CollectionAction::EquipmentSet(id)) => {
            return crate::c_api::item_spell::use_equipment_set_by_id(state, id);
        }
        // VERIFIED on Retail (clean room answer 307, C), INFERRED on PTR and Forever: the function
        // of `SummonByID`. The other clients have no mount action, only the spell of the mount.
        Some(CollectionAction::Mount { mount_id, .. }) => {
            mount_summon::summon_by_id(state, mount_id)?;
            return Ok(true);
        }
        // INFERRED: an action button uses the item as its name does.
        Some(CollectionAction::Item(item_id)) => {
            crate::c_api::item_spell::use_item_by_id(state, item_id, unit)?;
            return Ok(true);
        }
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        Some(CollectionAction::Toy(item_id)) => {
            crate::lua_api::globals::font_strings_collection::toy_box::use_owned_toy(
                state, item_id,
            )?;
            return Ok(true);
        }
        _ => {}
    }
    let Some(spell_id) = spell_id else {
        return Ok(false);
    };
    if may_cast_from_slot(&*borrow_state(state)?, spell_id) {
        cancel_or_cast_spell(state, spell_id, unit)?;
    }
    Ok(true)
}

fn use_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_u32(state, 1) else {
        crate::logging::eprintln_elapsed("[spellcast] UseAction ignored reason=missing_slot");
        return Ok(0);
    };
    let unit = super::real::macro_mutations::stack_string(state, 2);
    let mouse_button = super::real::macro_mutations::stack_string(state, 3);
    dispatch_action_slot(state, slot, unit.as_deref(), mouse_button)?;
    Ok(0)
}

/// `TryUseActionButton(button, checkingFromDown)` — fire the bound action when
/// `checkingFromDown` is truthy. Returns true if the slot resolved to a known
/// spell and the cast pipeline was invoked.
fn try_use_action_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = stack_val(state, 1);
    let checking_from_down = matches!(stack_val(state, 2), Val::Bool(true));
    let used = if checking_from_down {
        dispatch_action_for_button(state, button)?
    } else {
        false
    };
    state.push(Val::Bool(used));
    Ok(1)
}

fn press_button_and_fire(state: &mut LuaState, button: Val) -> LuaResult<()> {
    if matches!(button, Val::Nil) {
        return Ok(());
    }
    if button_state_is(state, button, BUTTON_STATE_NORMAL)? {
        set_button_state(state, button, BUTTON_STATE_PUSHED)?;
    }
    let _ = dispatch_action_for_button(state, button)?;
    Ok(())
}

fn action_button_down(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let button = LuaApiMut::get_global_val(state, &format!("ActionButton{id}"));
    press_button_and_fire(state, button)?;
    Ok(0)
}

fn multi_action_button_down(state: &mut LuaState) -> LuaResult<u32> {
    let Some(button) = multi_bar_button_from_stack(state)? else {
        return Ok(0);
    };
    press_button_and_fire(state, button)?;
    Ok(0)
}

fn extra_action_button_key(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let is_down = matches!(stack_val(state, 2), Val::Bool(true));
    let button = LuaApiMut::get_global_val(state, &format!("ExtraActionButton{id}"));
    if is_down {
        press_button_and_fire(state, button)?;
    } else {
        release_button_if_pushed(state, button)?;
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_attack_commands(lua)?;
    LuaApiMut::register_function(lua, "CastSpell", cast_spell)?;
    LuaApiMut::register_function(lua, "CastSpellByID", cast_spell_by_id)?;
    LuaApiMut::register_function(lua, "CastSpellByName", cast_spell_by_name)?;
    LuaApiMut::register_function(lua, "UseAction", use_action)?;
    #[cfg(modern_retail_api)]
    crate::lua_api::channeling::release::register(lua)?;
    LuaApiMut::register_function(lua, "ActionButtonDown", action_button_down)?;
    LuaApiMut::register_function(lua, "ActionButtonUp", action_button_up)?;
    LuaApiMut::register_function(lua, "MultiActionButtonDown", multi_action_button_down)?;
    LuaApiMut::register_function(lua, "MultiActionButtonUp", multi_action_button_up)?;
    LuaApiMut::register_function(lua, "ExtraActionButtonKey", extra_action_button_key)?;
    LuaApiMut::register_function(lua, "TryUseActionButton", try_use_action_button)?;
    LuaApiMut::register_function(
        lua,
        "SpellCanTargetItem",
        targeting_cursor::spell_can_target_item,
    )?;
    register_spell_target_queries(lua)?;
    LuaApiMut::register_function(
        lua,
        "SpellCanTargetItemID",
        targeting_cursor::spell_can_target_item_id,
    )?;
    LuaApiMut::register_function(lua, "SpellTargetItem", targeting_cursor::spell_target_item)?;
    LuaApiMut::register_function(lua, "SpellStopCasting", spell_stop_casting)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "SpellCancelQueuedSpell", spell_cancel_queued_spell)?;
    Ok(())
}

fn register_spell_target_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    use targeting_cursor as cursor;
    LuaApiMut::register_function(lua, "SpellTargetUnit", cursor::spell_target_unit)?;
    LuaApiMut::register_function(lua, "SpellIsTargeting", cursor::spell_is_targeting)?;
    LuaApiMut::register_function(lua, "SpellStopTargeting", cursor::spell_stop_targeting)?;
    // The wowless data (`data/products/*/apis.yaml`, commit 31323819d8) have the name for the six
    // clients; Wrath has no data and no vendor caller.
    if cursor::HAS_CURSOR {
        LuaApiMut::register_function(lua, "SpellCanTargetUnit", cursor::spell_can_target_unit)?;
    }
    if has_mainline_combat_commands() {
        super::real::quest_spell_target::register(lua)?;
    }
    Ok(())
}
