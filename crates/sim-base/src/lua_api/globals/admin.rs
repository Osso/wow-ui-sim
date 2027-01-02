use crate::lua_api::globals::unit_api::tokens_of_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::root_dispatch_values;
use crate::lua_api::state::FormChange;
use crate::lua_api::state::SimState;
use crate::spell_auto_place::Placement;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::collections::{BTreeSet, HashMap};

/// What a change of the player did to the bars.
pub struct BarChanges {
    /// The action slots whose content changed.
    pub slots: Vec<u32>,
    /// Changed slots of the worn items.
    worn: Vec<i32>,
    /// Whether the list of the stance bar changed.
    forms: bool,
    /// A changed list can also change the active form.
    pub form: FormChange,
}

/// Apply `change` and return its result and its effect on the bars.
pub fn change_and_compare_bars<T>(
    state: &mut LuaState,
    change: impl FnOnce(&mut SimState) -> T,
) -> LuaResult<(T, BarChanges)> {
    let mut sim = borrow_state_mut(state)?;
    let spells_before = sim.action_bars.clone();
    let others_before = sim.action_collections.clone();
    let forms_before: Vec<u32> = sim.form_spells().collect();
    let form_before = sim.form_state();
    let worn_before = sim.player.seeded_outfit.clone();
    let result = change(&mut sim);
    let worn = changed_keys(&worn_before, &sim.player.seeded_outfit)
        .into_iter()
        .collect();
    let mut slots = changed_keys(&spells_before, &sim.action_bars);
    slots.extend(changed_keys(&others_before, &sim.action_collections));
    let slots = slots.into_iter().collect();
    let forms = !sim.form_spells().eq(forms_before);
    let form = sim.form_change_since(form_before);
    #[cfg(not(modern_retail_api))]
    {
        drop(sim);
        crate::c_api::classic_tracking::forget_unknown(state)?;
    }
    Ok((
        result,
        BarChanges {
            slots,
            worn,
            forms,
            form,
        },
    ))
}

/// The slots with another content, in order.
fn changed_keys<K: Copy + Ord + std::hash::Hash, V: PartialEq>(
    before: &HashMap<K, V>,
    after: &HashMap<K, V>,
) -> BTreeSet<K> {
    let keys = before.keys().chain(after.keys());
    let changed = keys.filter(|&key| before.get(key) != after.get(key));
    changed.copied().collect()
}

/// INFERRED: the events of a change of worn items, one for each slot.
pub fn publish_worn_changes(state: &mut LuaState, bars: &BarChanges) -> LuaResult<()> {
    for &slot in &bars.worn {
        let is_empty = !borrow_state(state)?
            .player
            .equipped_items
            .contains_key(&slot);
        super::state_backed_queries::dispatch_event_now(
            state,
            "PLAYER_EQUIPMENT_CHANGED",
            &[Val::Num(f64::from(slot)), Val::Bool(is_empty)],
        )?;
    }
    if !bars.worn.is_empty() {
        let unit = Val::Str(state.gc.intern_string(b"player"));
        super::state_backed_queries::dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])?;
    }
    Ok(())
}

/// Action buttons read a slot again only for its `ACTIONBAR_SLOT_CHANGED`.
pub fn publish_slot_changes(state: &mut LuaState, slots: &[u32]) -> LuaResult<()> {
    for &slot in slots {
        super::state_backed_queries::dispatch_event_now(
            state,
            "ACTIONBAR_SLOT_CHANGED",
            &[Val::Num(f64::from(slot))],
        )?;
    }
    Ok(())
}

/// Change the specialization, from the game or the host. The known spells and the
/// seeded bar follow, as for a class change. INFERRED: the action slot events and then
/// `SPELLS_CHANGED` come before the specialization events.
pub fn change_specialization(state: &mut LuaState, spec_index: i32) -> LuaResult<()> {
    let ((), bars) = change_and_compare_bars(state, |sim| {
        sim.player.active_spec_index = spec_index;
        sim.refresh_class_kit();
    })?;
    publish_worn_changes(state, &bars)?;
    publish_slot_changes(state, &bars.slots)?;
    super::state_backed_queries::dispatch_event_now(state, "SPELLS_CHANGED", &[])?;
    publish_form_changes(state, &bars)
}

/// INFERRED for all clients: after `SPELLS_CHANGED`, as the client queues it when a login or
/// a new spell changes the list. A list that stays the same sends no event.
fn publish_form_changes(state: &mut LuaState, bars: &BarChanges) -> LuaResult<()> {
    if bars.forms {
        super::state_backed_queries::dispatch_event_now(state, "UPDATE_SHAPESHIFT_FORMS", &[])?;
    }
    publish_active_form(state, bars)
}

pub fn publish_active_form(state: &mut LuaState, bars: &BarChanges) -> LuaResult<()> {
    use super::real::shapeshift::{publish_auras, publish_form_change};
    let auras = publish_form_change(state, &bars.form);
    publish_auras(state, &auras)
}

/// INFERRED: a host change of class, race, level or known spells refreshes an open Classic
/// or Forever spellbook.
pub fn notify_classic_spells_changed(state: &mut LuaState, bars: &BarChanges) -> LuaResult<()> {
    if crate::client_profile::LEARNS_FROM_CLASS_DATA {
        super::state_backed_queries::dispatch_event_now(state, "SPELLS_CHANGED", &[])?;
    }
    publish_form_changes(state, bars)
}

/// The notifications of a learned spell, for a trainer and `A_Admin.LearnSpell`. INFERRED
/// order: the learned event, the changed action slots, the slots where the client puts the
/// spell, `SPELLS_CHANGED`.
pub fn publish_learned_spell(
    state: &mut LuaState,
    id: u32,
    bars: &BarChanges,
    placed: &Placement,
) -> LuaResult<()> {
    announce_learned_spell(state, id)?;
    publish_placement(state, id, bars, placed)?;
    notify_classic_spells_changed(state, bars)
}

/// The changed action slots and the slots where the client puts the spell.
pub fn publish_placement(
    state: &mut LuaState,
    id: u32,
    bars: &BarChanges,
    placed: &Placement,
) -> LuaResult<()> {
    publish_slot_changes(state, &bars.slots)?;
    let on_bar = placed
        .slots
        .iter()
        .map(|&slot| ("SPELL_PUSHED_TO_ACTIONBAR", slot));
    let on_flyout = placed.flyout_slot.into_iter();
    let on_flyout = on_flyout.map(|slot| ("SPELL_PUSHED_TO_FLYOUT_ON_ACTIONBAR", slot));
    for (event, slot) in on_bar.chain(on_flyout) {
        let position = crate::spell_auto_place::position_on_page(slot);
        super::state_backed_queries::dispatch_event_now(
            state,
            event,
            &[id, slot, position].map(|number| Val::Num(f64::from(number))),
        )?;
    }
    Ok(())
}

/// The learned event of the spellbook, sent before `SPELLS_CHANGED` as for a bought spell
/// (INFERRED order). Wrath's `FrameXML/SpellBookFrame.lua:36,62` reads
/// `LEARNED_SPELL_IN_TAB(tab)`. `SpellBookDocumentation.lua` of the other clients has
/// `LEARNED_SPELL_IN_SKILL_LINE(spellID, skillLineIndex, isGuildPerkSpell)`. No vendor file
/// names an event for an unlearned spell.
fn announce_learned_spell(state: &mut LuaState, id: u32) -> LuaResult<()> {
    let Some(tab) = learned_book_tab(&*borrow_state(state)?, id) else {
        return Ok(());
    };
    let tab = Val::Num(tab as f64);
    let (event, payload) = if cfg!(feature = "client-wrath") {
        ("LEARNED_SPELL_IN_TAB", vec![tab])
    } else {
        let spell = Val::Num(f64::from(id));
        let payload = vec![spell, tab, Val::Bool(false)];
        ("LEARNED_SPELL_IN_SKILL_LINE", payload)
    };
    super::state_backed_queries::dispatch_event_now(state, event, &payload)
}

/// The one-based tab of the player's book that holds the spell. `None` on Retail and PTR,
/// whose book does not follow `known_spells`.
fn learned_book_tab(sim: &SimState, id: u32) -> Option<usize> {
    #[cfg(feature = "client-wrath")]
    return super::real::wrath_spellbook::tab_of_known_spell(sim, id);
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    return super::real::classic_spellbook::tab_of_known_spell(sim, id);
    #[cfg(any(feature = "client-mists", feature = "client-wowforever"))]
    return super::spellbook_data::held_skill_line(sim, id);
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )))]
    {
        let _ = (sim, id);
        None
    }
}

pub fn dispatch_health_events(
    state: &mut LuaState,
    unit: &str,
    max_changed: bool,
) -> LuaResult<()> {
    crate::lua_api::frame::methods::widgets::update_health_bars(state, unit)?;
    let events = &["UNIT_HEALTH", "UNIT_MAXHEALTH"][..1 + usize::from(max_changed)];
    let tokens = tokens_of_unit(&*borrow_state(state)?, unit);
    tokens.iter().try_for_each(|token| {
        let unit = crate::lua_api::methods::create_string(state, token);
        dispatch_events_with(state, events, &[unit])
    })
}

/// Send the events with the same arguments. A listener can collect garbage: the Lua stack
/// keeps the arguments for the next event.
pub fn dispatch_events_with(state: &mut LuaState, events: &[&str], args: &[Val]) -> LuaResult<()> {
    use super::state_backed_queries::dispatch_event_now;
    let saved_top = root_dispatch_values(state, &[], args);
    let result = events
        .iter()
        .try_for_each(|event| dispatch_event_now(state, event, args));
    state.top = saved_top;
    result
}

/// Build a MailMessage for admin inbox functions.
pub fn build_mail(
    id: u64,
    sender: String,
    subject: String,
    body: String,
    money: u64,
    items: Vec<crate::lua_api::state_types::MailAttachment>,
) -> crate::lua_api::state_types::MailMessage {
    crate::lua_api::state_types::MailMessage {
        id,
        sender,
        subject,
        body,
        money,
        cod_amount: 0,
        items,
        buyer_invoice: None,
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        crafting_order: None,
        days_left: 30.0,
        was_read: false,
        was_returned: false,
        text_copy_eligible: false,
        text_copied: false,
        can_reply: true,
        stationery: crate::lua_api::state_types::letter_stationery::DEFAULT_STATIONERY,
    }
}

/// Extract a string from the stack, returning a default if nil or absent.
pub fn opt_string_stack(state: &LuaState, index: i32, default: &str) -> String {
    match crate::lua_bridge::stack_val(state, index) {
        Val::Str(s) => state
            .gc
            .string_arena
            .get(s)
            .map(|ls| String::from_utf8_lossy(ls.data()).into_owned())
            .unwrap_or_else(|| default.to_string()),
        _ => default.to_string(),
    }
}
