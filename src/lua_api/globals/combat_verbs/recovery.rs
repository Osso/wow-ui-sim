//! The cooldowns that a cast starts. See `docs/specs/spell-recovery.md`.

use crate::c_api::c_action_bar_counts::refresh_item_slots;
use crate::c_api::charge_state::{spend_charge, store_recovered_charges};
use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_cast::CastTimes;
use crate::c_api::item_spell::item_charges::{UsedItem, spend_item_charge};
use crate::c_api::new_items::publish_bag_updates;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::game_data::{CastItem, CastRequest, SpellCooldownState};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::spell_recovery::{
    category_spells, cooldown_categories, hasted_global_cooldown_ms, use_spell_waits_for_global,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;

/// The changes that one drain of the event queue publishes: each event once, however many casts and
/// recoveries caused it. VERIFIED for `ACTIONBAR_UPDATE_COOLDOWN` on Retail and Mists (clean room
/// answer 156, item 6). INFERRED: one start of a cast and one tick are one drain.
#[derive(Default)]
pub(crate) struct CooldownNotice {
    charges: bool,
    /// The spells whose cooldown started; nothing for a change without a spell.
    sources: Vec<Option<u32>>,
    bag_cooldown: bool,
    /// The used item and its change.
    used_item: Option<(u32, UsedItem)>,
}

impl CooldownNotice {
    /// VERIFIED on Retail and Mists (item 5): the notice of a restored charge names no spell.
    /// INFERRED for a global cooldown that a cancelled cast gives back.
    pub(crate) fn without_spell() -> Self {
        Self {
            sources: vec![None],
            ..Self::default()
        }
    }

    pub(crate) fn start_global_cooldown(&mut self, sim: &mut SimState, request: &CastRequest) {
        let spell_id = request.spell_id;
        if request.item.is_some() && !use_spell_waits_for_global(spell_id) {
            return;
        }
        let haste = sim.player.stats.haste_pct();
        if let Some(millis) = hasted_global_cooldown_ms(spell_id, haste).filter(|time| *time > 0.0)
        {
            let now = sim.clock_elapsed().as_secs_f64();
            sim.gcd = Some((now, millis / 1000.0));
            self.add_source(Some(spell_id));
        }
    }

    /// Start the cooldowns of a successful cast, the recovery of its charge, and take its item.
    ///
    /// VERIFIED on Retail and Mists (clean room answer 306, C and D): the cooldown of an item starts
    /// now and not at the press, and its own cooldown belongs to the item and not to the use spell.
    pub(crate) fn finish_cast(
        &mut self,
        sim: &mut SimState,
        spell_id: u32,
        item: Option<&CastItem>,
    ) {
        if spend_charge(sim, spell_id) {
            self.charges = true;
            self.add_source(Some(spell_id));
        }
        let times = item.map_or_else(
            || CastTimes::of_spell(spell_id),
            |item| CastTimes::of_item(item.item_id, spell_id),
        );
        self.start_own_cooldown(sim, spell_id, item, times.own_ms);
        self.start_category_cooldown(sim, spell_id, item, &times);
        self.used_item = item.and_then(|item| Some((item.item_id, spend_item_charge(sim, item)?)));
    }

    fn start_own_cooldown(
        &mut self,
        sim: &mut SimState,
        spell_id: u32,
        item: Option<&CastItem>,
        time_ms: u32,
    ) {
        let now = sim.clock_elapsed().as_secs_f64();
        if time_ms > 0 {
            match item {
                Some(item) => start_cooldown(&mut sim.item_cooldowns, item.item_id, now, time_ms),
                None => start_cooldown(&mut sim.spell_cooldowns, spell_id, now, time_ms),
            }
            self.add_stored_cooldown(spell_id, item);
        }
    }

    fn start_category_cooldown(
        &mut self,
        sim: &mut SimState,
        spell_id: u32,
        item: Option<&CastItem>,
        times: &CastTimes,
    ) {
        let now = sim.clock_elapsed().as_secs_f64();
        if times.category > 0 && times.category_ms > 0 {
            start_cooldown(
                &mut sim.category_cooldowns,
                times.category,
                now,
                times.category_ms,
            );
            for member in category_spells(times.category) {
                start_cooldown(&mut sim.spell_cooldowns, member, now, times.category_ms);
            }
            self.add_stored_cooldown(spell_id, item);
        }
    }

    /// VERIFIED (clean room answer 306, C): the cooldown of a normal spell also updates the bags on
    /// Retail, and not on Mists. INFERRED: PTR and Forever as Retail, the others as Mists.
    fn add_stored_cooldown(&mut self, spell_id: u32, item: Option<&CastItem>) {
        self.add_source(Some(spell_id));
        self.bag_cooldown |= item.is_some() || ACTIVE.shares_retail_12_api();
    }

    /// Store the charges that came back until now.
    pub(crate) fn recover_charges(&mut self, sim: &mut SimState) {
        if store_recovered_charges(sim) {
            self.charges = true;
            self.add_source(None);
        }
    }

    fn add_source(&mut self, source: Option<u32>) {
        if !self.sources.contains(&source) {
            self.sources.push(source);
        }
    }

    /// Send the events. VERIFIED on Retail and Mists (item 5, answer 306, C, and answers 308, E and
    /// 309, D): this order, with the action slots and `BAG_UPDATE` before the others. A used charge
    /// has no `BAG_UPDATE`. INFERRED: PTR and Forever send `ITEM_COUNT_CHANGED` as Retail.
    /// UNKNOWN: if `SPELL_UPDATE_USABLE` follows a change of the charges; the simulator does not
    /// send it.
    pub(crate) fn publish(self, state: &mut LuaState) {
        if let Some((item_id, change)) = &self.used_item
            && let Err(error) = publish_used_item(state, *item_id, change)
        {
            tracing::error!(%error, item_id, "failed to publish the change of a used item");
        }
        let change = self.used_item.as_ref().map(|(_, change)| change);
        if !self.sources.is_empty() || change.is_some() {
            fire_named_event_state(state, "ACTIONBAR_UPDATE_COOLDOWN", &[]);
        }
        if self.bag_cooldown || change == Some(&UsedItem::Charge) {
            fire_named_event_state(state, "BAG_UPDATE_COOLDOWN", &[]);
        }
        if matches!(change, Some(UsedItem::Piece(ItemSlot::Bag(..)))) {
            fire_named_event_state(state, "BAG_UPDATE_DELAYED", &[]);
        }
        if let Some((item_id, UsedItem::Piece(_))) = self.used_item
            && ACTIVE.shares_retail_12_api()
        {
            let item_id = Val::Num(f64::from(item_id));
            fire_named_event_state(state, "ITEM_COUNT_CHANGED", &[item_id]);
        }
        if self.charges {
            fire_named_event_state(state, "SPELL_UPDATE_CHARGES", &[]);
        }
        for source in self.sources {
            fire_named_event_state(state, "SPELL_UPDATE_COOLDOWN", &cooldown_event_args(source));
        }
    }
}

/// The changes that are sent at once. The events of a worn item that is used up are those of any
/// item that leaves its slot (INFERRED).
fn publish_used_item(state: &mut LuaState, item_id: u32, change: &UsedItem) -> LuaResult<()> {
    refresh_item_slots(state, item_id)?;
    match *change {
        UsedItem::Charge => Ok(()),
        UsedItem::Piece(ItemSlot::Bag(bag, _)) => publish_bag_updates(state, [bag]),
        UsedItem::Piece(slot) => cursor_hold::publish_source(state, Some(slot)),
    }
}

/// `spellID, baseSpellID, category, startRecoveryCategory` of `SPELL_UPDATE_COOLDOWN`, and a fifth
/// value of the Retail clients. An absent value is nil. VERIFIED on Retail and Mists (item 5); the
/// other clients follow their documentation. The simulator names no base spell.
fn cooldown_event_args(source: Option<u32>) -> Vec<Val> {
    let count = match ACTIVE {
        ClientProfile::Wrath => return Vec::new(),
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => 4,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => 5,
    };
    let mut args = vec![Val::Nil; count];
    if let Some(spell_id) = source {
        let (category, start_recovery_category) = cooldown_categories(spell_id);
        args[0] = Val::Num(f64::from(spell_id));
        args[2] = Val::Num(f64::from(category));
        args[3] = Val::Num(f64::from(start_recovery_category));
    }
    args
}

/// A running cooldown that ends later stays.
fn start_cooldown(
    cooldowns: &mut HashMap<u32, SpellCooldownState>,
    key: u32,
    start: f64,
    millis: u32,
) {
    let duration = f64::from(millis) / 1000.0;
    let ends_later = cooldowns
        .get(&key)
        .is_some_and(|running| running.start + running.duration > start + duration);
    if !ends_later {
        cooldowns.insert(key, SpellCooldownState { start, duration });
    }
}
