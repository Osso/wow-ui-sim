//! State-backed action cooldown and texture queries.

use super::action_slot::{self, ACTION_SLOT_COUNT, read_action_slot};
use super::cooldown_duration::{read_untainted_ignore_gcd, select_cooldown_duration_times};
use super::number_argument::{NumberKind, read_number};
use crate::c_api::action_macros::{MacroTarget, action_target, resolve_slot_macro};
use crate::c_api::item_spell::helpers::item_cooldown_pair;
use crate::c_api::mount_summon::RANDOM_FAVORITE_MOUNT;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::lua_duration_object::{
    hide_duration_timing, push_timed_duration_object,
};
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
    use crate::client_profile::ClientProfile;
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
    use crate::lua_bridge::table_set_rust_fn_static;
    // ActionBarFrameDocumentation.lua:814 (Forever). INFERRED shared spell label model.
    table_set_rust_fn_static(state, namespace, "IsInterruptAction", is_interrupt_action)?;
    #[cfg(feature = "client-ptr")]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSpellTypeRestrictionForAction",
        spell_type_restriction_for_action,
    )?;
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

/// The members of `Enum.ActionBarSpellTypeRestriction` with a spell label.
#[derive(Clone, Copy)]
enum SpellTypeRestriction {
    Offensive = 1,
    Defensive = 2,
    Ultimate = 3,
}

impl SpellTypeRestriction {
    /// R33: PTR WoW Hack slots that require a SpellLabel; other slots are unrestricted. The stock
    /// layout `EditModePresetLayouts.lua` names the bars of the slots 61 and 145.
    fn of_slot(action_id: u32) -> Option<Self> {
        match action_id {
            1..=12 | 157..=168 => Some(Self::Offensive),
            61..=72 => Some(Self::Defensive),
            145..=156 => Some(Self::Ultimate),
            _ => None,
        }
    }

    fn spell_label(self) -> i32 {
        match self {
            Self::Offensive => 6590,
            Self::Defensive => 6595,
            Self::Ultimate => 6609,
        }
    }
}

/// `C_ActionBar.GetSpellTypeRestrictionForAction(actionID)`, VERIFIED (answer 646): a slot above the bars
/// has the restriction 0. INFERRED: the text of the error.
#[cfg(feature = "client-ptr")]
fn spell_type_restriction_for_action(state: &mut LuaState) -> LuaResult<u32> {
    const NAME: &str = "GetSpellTypeRestrictionForAction";
    const USAGE: &str =
        "Usage: local restrictionType = C_ActionBar.GetSpellTypeRestrictionForAction(actionID)";
    let action_id = read_number(state, 1, NAME, NumberKind::Uint32, USAGE)?.trunc() as u32;
    if action_id == 0 {
        return Err(rilua::runtime_error(USAGE));
    }
    let restriction = SpellTypeRestriction::of_slot(action_id)
        .filter(|_| borrow_state(state).is_ok_and(|sim| sim.game_rules.is_wowhack()));
    let value = restriction.map_or(0, |restriction| restriction as i32);
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn spell_matches_action_spell_type_restriction(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = super::helpers::read_untainted_signed32_argument(
        state,
        1,
        SPELL_RESTRICTION_FUNCTION,
        SPELL_RESTRICTION_USAGE,
    )?;
    let action_id = read_number(
        state,
        2,
        SPELL_RESTRICTION_FUNCTION,
        NumberKind::Uint32,
        SPELL_RESTRICTION_USAGE,
    )?
    .trunc() as u32;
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
            match SpellTypeRestriction::of_slot(action_id) {
                Some(restriction) => sim
                    .spell_labels
                    .get(&spell_id)
                    .is_some_and(|labels| labels.contains(&restriction.spell_label())),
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

/// The texture of `GetActionTexture`. A macro with the question mark icon takes the icon of
/// its result, with or without a directive.
pub(crate) fn action_texture_path(state: &mut LuaState, slot: u32) -> LuaResult<Option<String>> {
    let stored = stored_action_texture(&*borrow_state(state)?, slot);
    if !stored.as_deref().is_some_and(is_question_mark) {
        return Ok(stored);
    }
    let resolved = resolve_slot_macro(state, slot)?;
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
        MacroTarget::Spell(id) => return action_spell_texture(sim, id),
        MacroTarget::Item(id) => CollectionAction::Item(id),
        MacroTarget::EquipmentSet(id) => CollectionAction::EquipmentSet(id),
    };
    collection_action_texture(sim, &action)
}

fn spell_texture(spell_id: u32) -> Option<String> {
    let icon = crate::spell_lookup::get_spell_icon(spell_id)?;
    crate::manifest_interface_data::get_texture_path(icon).map(str::to_string)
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
    action_spell_texture(sim, super::spell_overrides::slot_spell(sim, slot)?)
}

fn action_spell_texture(sim: &crate::lua_api::SimState, spell_id: u32) -> Option<String> {
    #[cfg(not(feature = "client-wowforever"))]
    let _ = sim;
    #[cfg(feature = "client-wowforever")]
    if let Some(mount) = sim
        .world
        .mounts
        .iter()
        .find(|mount| mount.spell_id == spell_id)
    {
        return crate::manifest_interface_data::get_texture_path(mount.icon).map(str::to_string);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some((_, _, icon)) = crate::lua_api::globals::spellbook_data::spell_metadata(spell_id) {
        return crate::manifest_interface_data::get_texture_path(icon).map(str::to_string);
    }
    spell_texture(spell_id)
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
        CollectionAction::Flyout(id) => sim.spell_flyouts.get(id)?.texture_id?,
        CollectionAction::Item(id) => sim.item_icon(*id)?,
        CollectionAction::Toy(id) => sim.world.toys.iter().find(|toy| toy.item_id == *id)?.icon,
        CollectionAction::Mount {
            mount_id: RANDOM_FAVORITE_MOUNT,
            spell_id,
        } => return spell_texture(*spell_id),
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
    let restricted = action_cooldown_is_secret(state, slot)?;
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

pub(crate) fn action_cooldown_is_secret(state: &mut LuaState, slot: u32) -> LuaResult<bool> {
    let spell_id = match action_target(state, slot)? {
        Some(MacroTarget::Spell(spell_id)) => Some(spell_id),
        _ => None,
    };
    Ok(super::charge_state::cooldown_is_secret(
        &*borrow_state(state)?,
        spell_id,
    ))
}

fn read_action_cooldown(state: &mut LuaState, slot: u32) -> LuaResult<(f64, f64)> {
    read_action_cooldown_with_gcd(state, slot, false, true)
}

fn read_action_cooldown_with_gcd(
    state: &mut LuaState,
    slot: u32,
    ignore_gcd: bool,
    include_item_interval: bool,
) -> LuaResult<(f64, f64)> {
    let target = action_target(state, slot)?;
    let sim = borrow_state(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    Ok(match target {
        Some(MacroTarget::Spell(spell)) => {
            select_cooldown_duration_times(&sim, spell, now, ignore_gcd)
        }
        Some(MacroTarget::Item(item)) if include_item_interval => {
            item_cooldown_pair(&sim, Some(item))
        }
        _ => (0.0, 0.0),
    })
}

pub(crate) fn get_action_cooldown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let ignore_gcd = read_untainted_ignore_gcd(state, 2)?;
    use crate::client_profile::ClientProfile;
    // Retail item duration-object parity remains UNKNOWN (R88h262).
    let include_item_interval = ACTIVE == ClientProfile::WowForever;
    let Val::Num(slot) = stack_val(state, 1) else {
        return push_timed_duration_object(state, 0.0, 0.0);
    };
    if slot < 0.0 {
        return push_timed_duration_object(state, 0.0, 0.0);
    }
    let slot = slot as u32;
    let (start, seconds) =
        read_action_cooldown_with_gcd(state, slot, ignore_gcd, include_item_interval)?;
    push_timed_duration_object(state, start, seconds)?;
    if action_cooldown_is_secret(state, slot)? {
        hide_duration_timing(state)?;
    }
    Ok(1)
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
