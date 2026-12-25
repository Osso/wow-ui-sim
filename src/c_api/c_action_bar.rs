//! State-backed action cooldown and texture queries.

use super::action_slot::{self, ACTION_SLOT_COUNT, read_action_slot};
use super::cooldown_duration::{read_untainted_ignore_gcd, select_cooldown_duration_times};
use crate::c_api::action_macros::{MacroTarget, resolve_macro_action};
use crate::lua_api::globals::lua_duration_object::push_timed_duration_object;
use crate::lua_api::methods::{borrow_state, create_table_with_capacity, table_set};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// These pinned profiles return SpellCooldownInfo; earlier profiles retain the
// four-field ActionBarCooldownInfo payload. This does not date its introduction.
const HAS_ACTIVE_FIELD: bool = cfg!(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    classic_client_api
));
const ACTION_COOLDOWN_HASH_FIELDS: usize = 4 + HAS_ACTIVE_FIELD as usize;

const SPELL_RESTRICTION_FUNCTION: &str = "SpellMatchesActionSpellTypeRestriction";
const SPELL_RESTRICTION_USAGE: &str = "Usage: local actionMatchesSpellTypeRestriction = C_ActionBar.SpellMatchesActionSpellTypeRestriction(spellID, actionID)";

pub(crate) fn register_profile_methods(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if crate::client_profile::is_active_retail_12_1_5() {
        return register_interrupt_query(state);
    }
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    let namespace = crate::c_api::helpers::ensure_namespace(state, "C_ActionBar")?;
    // Forever ActionBarFrameDocumentation.lua:972 declares the same supplied capability.
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "ShouldShowKeyring",
        should_show_keyring,
    )?;
    register_extended_action_query(state, namespace)
}

fn register_extended_action_query(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    use crate::lua_bridge::table_set_rust_fn_static;
    if ACTIVE == ClientProfile::WowForever {
        // ActionBarFrameDocumentation.lua:814. INFERRED shared spell label model.
        table_set_rust_fn_static(state, namespace, "IsInterruptAction", is_interrupt_action)?;
        return table_set_rust_fn_static(
            state,
            namespace,
            SPELL_RESTRICTION_FUNCTION,
            spell_matches_action_spell_type_restriction,
        );
    }
    table_set_rust_fn_static(
        state,
        namespace,
        SPELL_RESTRICTION_FUNCTION,
        spell_matches_action_spell_type_restriction,
    )
}

fn should_show_keyring(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.action_bar_state.keyring_ui_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn unsigned_argument_error(index: i32, reason: &str) -> rilua::LuaError {
    rilua::runtime_error(format!(
        "bad argument #{index} to '{SPELL_RESTRICTION_FUNCTION}' ({reason})"
    ))
}

fn read_untainted_u32_argument(state: &LuaState, index: i32) -> LuaResult<u32> {
    let original = stack_val(state, index);
    if matches!(original, Val::Nil) {
        return Err(unsigned_argument_error(index, SPELL_RESTRICTION_USAGE));
    }
    let marked = rilua::table_security::is_secret_value(state, original);
    let value = rilua::table_security::unwrap_secret(state, original).map_err(|_| {
        unsigned_argument_error(
            index,
            &format!(
                "{SPELL_RESTRICTION_USAGE}. Secret values are only allowed during untainted execution for this argument."
            ),
        )
    })?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) if !marked => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| super::helpers::parse_numeric_string(string.data())),
        _ => None,
    };
    let number = number
        .filter(|number| (0.0..=f64::from(u32::MAX)).contains(number))
        .ok_or_else(|| {
            unsigned_argument_error(
                index,
                &format!("outside of expected range 0 to 4294967295 - {SPELL_RESTRICTION_USAGE}"),
            )
        })?;
    Ok(number.trunc() as u32)
}

/// R33: PTR WoW Hack slots that require a SpellLabel; other slots are unrestricted.
fn required_spell_label(action_id: u32) -> Option<i32> {
    match action_id {
        1..=12 | 157..=168 => Some(6590),
        61..=72 => Some(6595),
        145..=156 => Some(6609),
        _ => None,
    }
}

fn spell_matches_action_spell_type_restriction(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = super::helpers::read_untainted_signed32_argument(
        state,
        1,
        SPELL_RESTRICTION_FUNCTION,
        SPELL_RESTRICTION_USAGE,
    )?;
    let action_id = read_untainted_u32_argument(state, 2)?;
    if !(1..=ACTION_SLOT_COUNT).contains(&action_id) {
        return Ok(0);
    }
    let matches = {
        let sim = borrow_state(state)?;
        if !sim.game_rules.is_wowhack() {
            true
        } else if spell_id == 0 {
            false
        } else {
            match required_spell_label(action_id) {
                Some(label) => sim
                    .spell_labels
                    .get(&spell_id)
                    .is_some_and(|labels| labels.contains(&label)),
                None => true,
            }
        }
    };
    state.push(Val::Bool(matches));
    Ok(1)
}

pub(crate) fn unregister_action_ui_button(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = crate::lua_api::methods::extract_frame_id(state, stack_val(state, 1)) else {
        return Err(rilua::runtime_error(
            "UnregisterActionUIButton requires a frame",
        ));
    };
    crate::lua_api::methods::borrow_state_mut(state)?
        .action_ui_buttons
        .retain(|(button, _)| *button != id);
    Ok(0)
}

/// The texture of `GetActionTexture`. On the original clients a macro with the question
/// mark icon takes the icon of its result, with or without a directive.
pub(crate) fn action_texture_path(state: &mut LuaState, slot: u32) -> LuaResult<Option<String>> {
    let stored = stored_action_texture(&*borrow_state(state)?, slot);
    if !stored.as_deref().is_some_and(is_question_mark) {
        return Ok(stored);
    }
    let resolved = resolve_macro_action(state, slot)?;
    let Some(target) = resolved.and_then(|(_, resolved)| resolved.target()) else {
        return Ok(stored);
    };
    // An icon that the data does not have leaves the question mark.
    Ok(target_texture(&*borrow_state(state)?, target).or(stored))
}

fn is_question_mark(icon: &str) -> bool {
    let file = icon.rsplit(['/', '\\']).next().unwrap_or(icon);
    file == "134400" || file.eq_ignore_ascii_case("INV_Misc_QuestionMark")
}

fn target_texture(sim: &crate::lua_api::SimState, target: MacroTarget) -> Option<String> {
    use crate::lua_api::state_types::CollectionAction;
    let action = match target {
        MacroTarget::Spell(id) => return spell_texture(id),
        MacroTarget::Item(id) => CollectionAction::Item(id),
        MacroTarget::EquipmentSet(id) => CollectionAction::EquipmentSet(id),
    };
    collection_action_texture(sim, &action)
}

fn spell_texture(spell_id: u32) -> Option<String> {
    let spell = crate::spells::get_spell(spell_id)?;
    crate::manifest_interface_data::get_texture_path(spell.icon_file_data_id).map(str::to_string)
}

fn stored_action_texture(sim: &crate::lua_api::SimState, slot: u32) -> Option<String> {
    if let Some(macro_id) = sim.action_macros.get(&slot) {
        let index = macro_id.checked_sub(1)? as usize;
        return sim
            .macros
            .get(index)
            .map(|entry| &entry.icon)
            .filter(|icon| !icon.is_empty())
            .cloned();
    }
    if let Some(action) = sim.action_collections.get(&slot) {
        return collection_action_texture(sim, action);
    }
    let spell_id = sim.action_bars.get(&slot)?;
    #[cfg(feature = "client-wowforever")]
    if let Some(mount) = sim
        .world
        .mounts
        .iter()
        .find(|mount| mount.spell_id == *spell_id)
    {
        return crate::manifest_interface_data::get_texture_path(mount.icon).map(str::to_string);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some((_, _, icon)) = crate::lua_api::globals::spellbook_data::spell_metadata(*spell_id) {
        return crate::manifest_interface_data::get_texture_path(icon).map(str::to_string);
    }
    spell_texture(*spell_id)
}

fn collection_action_texture(
    sim: &crate::lua_api::SimState,
    action: &crate::lua_api::state_types::CollectionAction,
) -> Option<String> {
    use crate::lua_api::state_types::CollectionAction;
    let icon = match action {
        CollectionAction::EquipmentSet(id) => {
            return sim
                .equipment_manager
                .sets
                .iter()
                .find(|set| set.id == *id)
                .map(|set| set.icon.clone());
        }
        CollectionAction::Item(id) => sim.item_icon(*id)?,
        CollectionAction::Toy(id) => sim.world.toys.iter().find(|toy| toy.item_id == *id)?.icon,
        CollectionAction::Mount { mount_id, .. } => {
            sim.world
                .mounts
                .iter()
                .find(|mount| mount.mount_id == *mount_id)?
                .icon
        }
        CollectionAction::BattlePet(id) => {
            sim.world.pets.iter().find(|pet| pet.pet_id == *id)?.icon
        }
    };
    crate::manifest_interface_data::get_texture_path(icon).map(str::to_string)
}

pub(crate) fn get_action_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_action_slot(state, &action_slot::COOLDOWN)? else {
        return Ok(0);
    };
    let (start, duration) = read_action_cooldown(state, slot)?;
    let restricted = {
        let sim = borrow_state(state)?;
        super::charge_state::cooldowns_are_restricted(&sim)
    };
    let is_enabled = true;
    let info = create_table_with_capacity(state, ACTION_COOLDOWN_HASH_FIELDS);
    // Root the public result before wrappers or field keys allocate.
    state.push(info);
    for (name, number) in [
        ("startTime", start),
        ("duration", duration),
        ("modRate", 1.0),
    ] {
        let value = if restricted {
            rilua::table_security::wrap_host_secret_number(state, number)
        } else {
            Val::Num(number)
        };
        table_set(state, info, name, value);
    }
    table_set(state, info, "isEnabled", Val::Bool(is_enabled));
    if HAS_ACTIVE_FIELD {
        let is_active = is_enabled && start != 0.0 && duration != 0.0;
        table_set(state, info, "isActive", Val::Bool(is_active));
    }
    Ok(1)
}

fn read_action_cooldown(state: &LuaState, slot: u32) -> LuaResult<(f64, f64)> {
    if let Some(interval) = simple_macro_action_cooldown(state, slot)? {
        return Ok(interval);
    }
    use crate::client_profile::ACTIVE;
    let include_item_interval = ACTIVE.shares_retail_12_api();
    read_action_cooldown_with_gcd(state, slot, false, include_item_interval)
}

fn simple_macro_action_cooldown(state: &LuaState, slot: u32) -> LuaResult<Option<(f64, f64)>> {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.uses_retail_model() {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    let Some(entry) = super::action_macros::macro_at_action_slot(&sim, slot) else {
        return Ok(None);
    };
    let spell = super::action_macros::simple_explicit_macro_spell(state, &entry.body);
    let now = sim.clock_elapsed().as_secs_f64();
    Ok(spell.map(|id| select_cooldown_duration_times(&sim, id, now, false)))
}

fn read_action_cooldown_with_gcd(
    state: &LuaState,
    slot: u32,
    ignore_gcd: bool,
    include_item_interval: bool,
) -> LuaResult<(f64, f64)> {
    let sim = borrow_state(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    if include_item_interval {
        if let Some(pair) = item_action_cooldown(&sim, slot, now) {
            return Ok(pair);
        }
    }
    Ok(sim.action_bars.get(&slot).map_or((0.0, 0.0), |&spell_id| {
        select_cooldown_duration_times(&sim, spell_id, now, ignore_gcd)
    }))
}

fn item_action_cooldown(sim: &crate::lua_api::SimState, slot: u32, now: f64) -> Option<(f64, f64)> {
    use crate::lua_api::state_types::CollectionAction;
    let Some(CollectionAction::Item(id)) = sim.action_collections.get(&slot) else {
        return None;
    };
    // INFERRED (R88h209 Forever, R88h262 Retail): a placed item uses its
    // supplied item-ID interval. Native equality with bag timing is UNKNOWN.
    let (start, duration) = super::item_spell::helpers::item_cooldown_pair(sim, Some(*id));
    let active = duration > 0.0 && now < start + duration;
    Some(if active {
        (start, duration)
    } else {
        (0.0, 0.0)
    })
}

pub(crate) fn get_action_cooldown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let ignore_gcd = read_untainted_ignore_gcd(state, 2)?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    // Retail item duration-object parity remains UNKNOWN (R88h262).
    let include_item_interval = ACTIVE == ClientProfile::WowForever;
    let (start, seconds) = match stack_val(state, 1) {
        Val::Num(slot) if slot >= 0.0 => {
            read_action_cooldown_with_gcd(state, slot as u32, ignore_gcd, include_item_interval)?
        }
        _ => (0.0, 0.0),
    };
    push_timed_duration_object(state, start, seconds)
}

// Retail ActionBarFrameDocumentation.lua:794–808.
fn register_interrupt_query(state: &mut LuaState) -> LuaResult<()> {
    super::register_namespace_function_from_r88y(
        state,
        "C_ActionBar",
        "IsInterruptAction",
        is_interrupt_action,
    )
}

// Retail 70688 classifies the resolved ID using this spell label, not the slot.
const INTERRUPT_SPELL_LABEL: i32 = 5901;

// Direct spell resolution uses the live assignment; other action kinds are unclassified.
fn is_interrupt_action(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::inventory_verbs::action_cursor;
    use crate::lua_api::state_types::CursorInfo;
    use crate::lua_bridge::FromStack;
    let slot = u32::from_stack(state, 1)?;
    let matches = {
        let sim = borrow_state(state)?;
        match action_cursor(&sim, slot) {
            Some(CursorInfo::Action { spell_id, .. }) if spell_id != 0 => i32::try_from(spell_id)
                .ok()
                .and_then(|id| sim.spell_labels.get(&id))
                .is_some_and(|labels| labels.contains(&INTERRUPT_SPELL_LABEL)),
            _ => false,
        }
    };
    state.push(Val::Bool(matches));
    Ok(1)
}
