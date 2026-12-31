//! The place of a newly learned spell on the action bars.
//! Data: `tools/gen_auto_place.py`. See `docs/specs/spell-auto-place.md`.

use crate::c_api::action_macros::{clear_slot, macro_at_action_slot};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;
use std::collections::HashMap;
use std::sync::OnceLock;

const SLOTS_PER_PAGE: u32 = 12;
/// Slots 61-72, for a spell that no page of its mask took.
const OVERFLOW_PAGE: u32 = 6;
const LAST_PAGE: u32 = 11;
const QUEUE_LENGTH: usize = 24;
/// The slot of a spell for which the gamepad UI selects the slot.
const NO_SLOT: u32 = 0;

/// `PLACEABLE`: one bit for each spell ID, set for a spell that the client may place.
/// `PAGE_MASKS`: spell ID and page mask; bit 0 is page 1.
macro_rules! client_data {
    ($client:literal) => {
        static PLACEABLE: &[u8] = include_bytes!(concat!("../data/auto_place/", $client, ".bin"));
        const PAGE_MASKS: &str = include_str!(concat!("../data/auto_place/", $client, ".tsv"));
    };
    () => {
        static PLACEABLE: &[u8] = &[];
        const PAGE_MASKS: &str = "";
    };
}
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
client_data!("era");
#[cfg(feature = "client-mists")]
client_data!("mists");
#[cfg(feature = "client-ptr")]
client_data!("ptr");
#[cfg(feature = "client-retail")]
client_data!("retail");
#[cfg(feature = "client-wowforever")]
client_data!("wowforever");
/// INFERRED: Wrath places no spell. Its stock UI has no intro animation and no event for one.
#[cfg(feature = "client-wrath")]
client_data!();

/// A spell that waits for `SetBarSlotFromIntro`.
#[derive(Clone, Copy, Debug)]
pub struct QueuedSpell {
    spell: u32,
    slot: u32,
}

/// Put a new spell on each page of its mask, or else on the overflow page. Returns the slots,
/// each for one `SPELL_PUSHED_TO_ACTIONBAR`.
pub(crate) fn place(sim: &mut SimState, spell: u32) -> Vec<u32> {
    if !may_place(sim, spell) {
        return Vec::new();
    }
    if has_gamepad_bars(sim) {
        return enqueue(sim, spell, NO_SLOT).into_iter().collect();
    }
    let shown = shown_page(sim);
    let mask = page_mask(spell);
    let mut slots: Vec<u32> = (1..=LAST_PAGE)
        .filter(|page| mask & (1 << (page - 1)) != 0)
        .filter_map(|page| place_on_page(sim, spell, page, shown == Some(page)))
        .collect();
    if slots.is_empty() {
        slots.extend(place_on_page(sim, spell, OVERFLOW_PAGE, true));
    }
    slots
}

/// The position of a slot on its page, from 1. The client gives 4 for no slot (INFERRED).
pub(crate) fn position_on_page(slot: u32) -> u32 {
    slot.wrapping_sub(1) % SLOTS_PER_PAGE + 1
}

/// Write the queued spell of `slot`. Returns false for a slot that is not queued.
pub(crate) fn take_from_queue(sim: &mut SimState, slot: u32) -> bool {
    let queue = &mut sim.spell_intro_queue;
    let Some(index) = queue.iter().position(|queued| queued.slot == slot) else {
        return false;
    };
    let spell = queue.remove(index).spell;
    write_slot(sim, slot, spell);
    true
}

/// Write the first queued entry of `spell` to the slot that the stock UI gives.
#[cfg(ptr_forever_api)]
pub(crate) fn take_spell_from_queue(sim: &mut SimState, spell: u32, slot: u32) -> bool {
    let was_queued = drop_from_queue(sim, spell);
    if was_queued {
        write_slot(sim, slot, spell);
    }
    was_queued
}

#[cfg(ptr_forever_api)]
pub(crate) fn drop_from_queue(sim: &mut SimState, spell: u32) -> bool {
    let queue = &mut sim.spell_intro_queue;
    let index = queue.iter().position(|queued| queued.spell == spell);
    index.map(|index| queue.remove(index)).is_some()
}

fn has_gamepad_bars(sim: &SimState) -> bool {
    cfg!(ptr_forever_api) && sim.input_interface_style == sim_input::InputInterfaceStyle::Gamepad
}

/// PTR and Forever look at the slots of the active interface only.
fn is_on_the_bars(sim: &SimState, spell: u32) -> bool {
    const LAST_NORMAL_SLOT: u32 = 180;
    let gamepad = has_gamepad_bars(sim);
    let is_searched = |slot| !cfg!(ptr_forever_api) || (slot > LAST_NORMAL_SLOT) == gamepad;
    let mut slots = sim.action_bars.iter();
    slots.any(|(&slot, &placed)| placed == spell && is_searched(slot))
}

fn may_place(sim: &SimState, spell: u32) -> bool {
    crate::spell_lookup::has_bit(PLACEABLE, spell)
        && sim.cvars.get("AutoPushSpellToActionBar").as_deref() != Some("0")
        && !is_on_the_bars(sim, spell)
}

/// No row and an empty mask are page 1.
fn page_mask(spell: u32) -> u32 {
    static MASKS: OnceLock<HashMap<u32, u32>> = OnceLock::new();
    let masks = MASKS.get_or_init(|| {
        let rows = PAGE_MASKS.lines().filter_map(|line| line.split_once('\t'));
        rows.filter_map(|(id, mask)| Some((id.parse().ok()?, mask.parse().ok()?)))
            .collect()
    });
    masks
        .get(&spell)
        .copied()
        .filter(|&mask| mask != 0)
        .unwrap_or(1)
}

#[cfg(any(
    feature = "client-mists",
    feature = "retail-12-1-5",
    feature = "client-wowforever"
))]
pub(crate) fn has_page(spell: u32, page: u32) -> bool {
    page_mask(spell) & (1 << (page - 1)) != 0
}

/// The page of the main bar. `None` when the player turned to another page.
fn shown_page(sim: &SimState) -> Option<u32> {
    if sim.action_bar_page != 1 {
        return None;
    }
    match u32::try_from(sim.bonus_bar_index) {
        Ok(page) if sim.has_bonus_action_bar && page > 0 => Some(page),
        _ => Some(1),
    }
}

/// The stock intro animation writes a queued slot at its end. A slot on a page that is not
/// shown is written at once; that path does not look at the queue.
fn place_on_page(sim: &mut SimState, spell: u32, page: u32, queued: bool) -> Option<u32> {
    let first = (page - 1) * SLOTS_PER_PAGE + 1;
    let slot = (first..first + SLOTS_PER_PAGE)
        .find(|&slot| is_empty(sim, slot) && !(queued && is_queued(sim, slot)))?;
    if queued {
        return enqueue(sim, spell, slot);
    }
    write_slot(sim, slot, spell);
    Some(slot)
}

/// Returns the slot, or `None` if the queue refuses the spell. Only Mists queues a spell twice.
fn enqueue(sim: &mut SimState, spell: u32, slot: u32) -> Option<u32> {
    let queue = &mut sim.spell_intro_queue;
    let repeated = ACTIVE != ClientProfile::Mists && queue.iter().any(|entry| entry.spell == spell);
    if repeated || queue.len() >= QUEUE_LENGTH {
        return None;
    }
    queue.push(QueuedSpell { spell, slot });
    Some(slot)
}

fn is_queued(sim: &SimState, slot: u32) -> bool {
    sim.spell_intro_queue.iter().any(|entry| entry.slot == slot)
}

pub(crate) fn page_is_empty(sim: &SimState, page: u32) -> bool {
    let first = (page - 1) * SLOTS_PER_PAGE + 1;
    (first..first + SLOTS_PER_PAGE).all(|slot| is_empty(sim, slot))
}

/// INFERRED: the slot of a deleted macro is empty too.
fn is_empty(sim: &SimState, slot: u32) -> bool {
    !(sim.action_bars.contains_key(&slot)
        || sim.action_outfits.contains_key(&slot)
        || sim.action_collections.contains_key(&slot)
        || sim.action_flyout_ids.contains_key(&slot)
        || macro_at_action_slot(sim, slot).is_some())
}

/// The seeded copy too, so that a seeded bar stays one.
fn write_slot(sim: &mut SimState, slot: u32, spell: u32) {
    clear_slot(sim, slot);
    sim.action_bars.insert(slot, spell);
    sim.player.seeded_action_bars.insert(slot, spell);
}
