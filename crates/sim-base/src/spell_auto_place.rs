//! The place of a newly learned spell on the action bars.
//! Data: `tools/gen_auto_place.py`. See `docs/specs/spell-auto-place.md`.

use crate::c_api::action_macros::{clear_slot, is_pushed_mount, macro_at_action_slot};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::CollectionAction;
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
/// `PAGE_MASKS`: spell ID and page mask, bit 0 is page 1; a third column marks a spell that is
/// placed as its flyout.
macro_rules! client_data {
    ($client:literal) => {
        static PLACEABLE: &[u8] = include_bytes!(concat!(
            "../../../data/blizzard/auto_place/",
            $client,
            ".bin"
        ));
        const PAGE_MASKS: &str = include_str!(concat!(
            "../../../data/blizzard/auto_place/",
            $client,
            ".tsv"
        ));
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
// INFERRED: Wrath places no spell. Its stock UI has no intro animation and no event for one.
#[cfg(feature = "client-wrath")]
client_data!();

/// A spell that waits for `SetBarSlotFromIntro`.
#[derive(Clone, Copy, Debug)]
pub struct QueuedSpell {
    pub spell: u32,
    pub slot: u32,
}

/// What the client did with a new spell.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Placement {
    /// The slots that got the spell, each for one `SPELL_PUSHED_TO_ACTIONBAR`.
    pub slots: Vec<u32>,
    /// The slot that has the flyout of the spell already, for
    /// `SPELL_PUSHED_TO_FLYOUT_ON_ACTIONBAR`.
    pub flyout_slot: Option<u32>,
}

pub fn place(sim: &mut SimState, spell: u32) -> Placement {
    if !may_place(sim, spell) {
        return Placement::default();
    }
    let flyout_slot = slot_of_its_flyout(sim, spell);
    let slots = if flyout_slot.is_none() && asks_for_a_slot(sim, spell) {
        select_slots(sim, spell)
    } else {
        Vec::new()
    };
    Placement { slots, flyout_slot }
}

/// Put the spell on each page of its mask, or else on the overflow page.
fn select_slots(sim: &mut SimState, spell: u32) -> Vec<u32> {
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

fn has_gamepad_bars(sim: &SimState) -> bool {
    cfg!(ptr_forever_api) && sim.input_interface_style == sim_input::InputInterfaceStyle::Gamepad
}

/// PTR and Forever look at the slots of the active interface only.
fn is_searched(sim: &SimState, slot: u32) -> bool {
    const LAST_NORMAL_SLOT: u32 = 180;
    !cfg!(ptr_forever_api) || (slot > LAST_NORMAL_SLOT) == has_gamepad_bars(sim)
}

fn is_on_the_bars(sim: &SimState, spell: u32) -> bool {
    let mut slots = sim.action_bars.iter();
    let mut others = sim.action_collections.iter();
    slots.any(|(&slot, &placed)| placed == spell && is_searched(sim, slot))
        || others.any(|(&slot, action)| {
            matches!(action, CollectionAction::Mount { spell_id, .. } if *spell_id == spell)
                && is_searched(sim, slot)
        })
}

/// The flyout that stands on a bar for this spell. INFERRED: the known flyout of the catalog.
fn flyout_of(sim: &SimState, spell: u32) -> Option<u32> {
    if !placement_rows().get(&spell)?.as_flyout {
        return None;
    }
    let mut flyouts = sim.spell_flyout_order.iter().copied();
    flyouts.find(|id| {
        sim.spell_flyouts.get(id).is_some_and(|flyout| {
            flyout.is_known && flyout.slots.iter().any(|slot| slot.spell_id == spell)
        })
    })
}

/// VERIFIED (clean-room 710): the first slot of the scan.
fn slot_of_its_flyout(sim: &SimState, spell: u32) -> Option<u32> {
    let flyout = CollectionAction::Flyout(flyout_of(sim, spell)?);
    let slots = sim.action_collections.iter();
    slots
        .filter(|&(&slot, action)| *action == flyout && is_searched(sim, slot))
        .map(|(&slot, _)| slot)
        .min()
}

/// VERIFIED (clean-room 276 and 710): a talent that replaces a spell of the bars is not placed.
#[cfg(modern_retail_api)]
fn replaced_spell_is_on_the_bars(sim: &SimState, spell: u32) -> bool {
    let mut definitions = crate::traits::TRAIT_DEFINITION_DB.values();
    definitions.any(|definition| {
        definition.spell_id == spell
            && definition.overrides_spell_id != 0
            && is_on_the_bars(sim, definition.overrides_spell_id)
    })
}

#[cfg(not(modern_retail_api))]
fn replaced_spell_is_on_the_bars(_sim: &SimState, _spell: u32) -> bool {
    false
}

fn may_place(sim: &SimState, spell: u32) -> bool {
    (crate::spell_lookup::has_bit(PLACEABLE, spell) || is_pushed_mount(spell))
        && !is_on_the_bars(sim, spell)
        && !replaced_spell_is_on_the_bars(sim, spell)
}

/// VERIFIED (clean-room 717): the setting stops neither these mounts nor the event of a flyout.
fn asks_for_a_slot(sim: &SimState, spell: u32) -> bool {
    is_pushed_mount(spell) || sim.cvars.get("AutoPushSpellToActionBar").as_deref() != Some("0")
}

struct PlacementRow {
    mask: u32,
    as_flyout: bool,
}

fn placement_rows() -> &'static HashMap<u32, PlacementRow> {
    static ROWS: OnceLock<HashMap<u32, PlacementRow>> = OnceLock::new();
    ROWS.get_or_init(|| PAGE_MASKS.lines().filter_map(read_row).collect())
}

fn read_row(line: &str) -> Option<(u32, PlacementRow)> {
    let mut fields = line.split('\t');
    let spell = fields.next()?.parse().ok()?;
    let mask = fields.next()?.parse().ok()?;
    let as_flyout = fields.next().is_some();
    Some((spell, PlacementRow { mask, as_flyout }))
}

/// No row and an empty mask are page 1.
fn page_mask(spell: u32) -> u32 {
    let row = placement_rows().get(&spell);
    row.map(|row| row.mask)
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
        || macro_at_action_slot(sim, slot).is_some())
}

/// The seeded copy too, so that a seeded bar stays one.
pub fn write_slot(sim: &mut SimState, slot: u32, spell: u32) {
    clear_slot(sim, slot);
    if let Some(flyout) = flyout_of(sim, spell) {
        let action = CollectionAction::Flyout(flyout);
        sim.action_collections.insert(slot, action);
        return;
    }
    sim.action_bars.insert(slot, spell);
    sim.player.seeded_action_bars.insert(slot, spell);
}
