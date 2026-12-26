//! The known spell that the text of a macro names on Retail, PTR and Forever (clean room
//! answer 243 sections 4 and 5).

use crate::c_api::c_spell::{effective_player_spell, has_passive_attribute};
use crate::client_profile::LEARNS_FROM_CLASS_DATA;
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::{
    player_catalogue, player_knows_spell, spell_metadata,
};
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use std::cmp::Reverse;

struct KnownSpell<'a> {
    id: u32,
    name: &'a str,
    /// The `SPELL_PASSIVE` text for a passive spell.
    subtext: &'a str,
    is_pet: bool,
}

/// The known spell of `Name`, `Name()` or `Name(subtext)`, in any case, after one leading
/// `!`. The whole text is a name first. A space before `(` stays in the name.
pub(crate) fn find_known_spell(state: &LuaState, text: &str) -> Option<u32> {
    let passive_text = crate::global_strings::get_global_string("SPELL_PASSIVE")?;
    let sim = borrow_state(state).ok()?;
    let spells = known_spells(&sim, passive_text);
    let text = text.strip_prefix('!').unwrap_or(text);
    find_by_name(&sim, &spells, text).or_else(|| {
        let (name, rest) = text.split_once('(')?;
        let (subtext, _) = rest.rsplit_once(')')?;
        if subtext.is_empty() {
            find_by_name(&sim, &spells, name)
        } else {
            find_by_subtext(&spells, name, subtext)
        }
    })
}

/// Higher sort number first, pet spells last; equal spells keep the order of arrival.
fn known_spells<'a>(sim: &'a SimState, passive_text: &'a str) -> Vec<KnownSpell<'a>> {
    let mut spells = player_spells(sim, passive_text);
    spells.extend(sim.pet.spells.iter().map(|spell| {
        let is_passive = spell.passive || has_passive_attribute(sim, spell.spell_id);
        KnownSpell {
            id: spell.spell_id,
            name: &spell.name,
            subtext: if is_passive {
                passive_text
            } else {
                &spell.subtext
            },
            is_pet: true,
        }
    }));
    spells.sort_by_key(|spell| (spell.is_pet, Reverse(sort_number(spell.subtext))));
    spells
}

/// The spells of the player's book in catalogue order. Retail and PTR then add the other
/// known spells by ID.
fn player_spells<'a>(sim: &SimState, passive_text: &'a str) -> Vec<KnownSpell<'a>> {
    let mut entries = book_entries(sim);
    if !LEARNS_FROM_CLASS_DATA {
        let mut others: Vec<u32> = sim.known_spells.iter().copied().collect();
        others.retain(|id| entries.iter().all(|(own, _)| own != id));
        others.sort_unstable();
        entries.extend(others.into_iter().map(|id| (id, false)));
    }
    entries
        .into_iter()
        .filter_map(|(id, is_passive_entry)| {
            let (name, subtext, _) = spell_metadata(id)?;
            let is_passive = is_passive_entry || has_passive_attribute(sim, id);
            let subtext = if is_passive { passive_text } else { subtext };
            Some(KnownSpell {
                id,
                name,
                subtext,
                is_pet: false,
            })
        })
        .collect()
}

/// ID and passive flag of each known spell of the catalogue. A `FUTURESPELL` is not known.
/// Forever knows the spells of its book lines that are not of another specialization.
fn book_entries(sim: &SimState) -> Vec<(u32, bool)> {
    let lines = player_catalogue(sim).iter();
    lines
        .flat_map(|line| line.spells.iter().map(move |entry| (line, entry)))
        .filter(|(line, entry)| {
            !entry.is_future()
                && if LEARNS_FROM_CLASS_DATA {
                    line.off_spec_id.is_none()
                } else {
                    player_knows_spell(sim, entry.spell_id)
                }
        })
        .map(|(_, entry)| (entry.spell_id, entry.is_passive))
        .collect()
}

/// The first number in the subtext. The client's value for a subtext without a number is
/// not modeled.
fn sort_number(subtext: &str) -> u32 {
    let digits: String = subtext
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().unwrap_or(0)
}

/// The first spell of the name without a subtext, else the first spell of the name. PTR and
/// Forever first look for a spell that passes [`has_known_override`] (VERIFIED code).
fn find_by_name(sim: &SimState, spells: &[KnownSpell], name: &str) -> Option<u32> {
    let name = name.to_lowercase();
    let mut named = spells
        .iter()
        .filter(|spell| spell.name.to_lowercase() == name);
    let first = named.clone().next();
    named
        .clone()
        .find(|spell| spell.subtext.is_empty())
        .or_else(|| {
            cfg!(ptr_forever_api)
                .then(|| named.find(|spell| has_known_override(sim, spell.id)))
                .flatten()
        })
        .or(first)
        .map(|spell| spell.id)
}

/// True without an active override. INFERRED: the set in which the client looks for the
/// override is the known-spell set.
fn has_known_override(sim: &SimState, spell_id: u32) -> bool {
    let effective = effective_player_spell(sim, spell_id);
    effective == spell_id || player_knows_spell(sim, effective)
}

fn find_by_subtext(spells: &[KnownSpell], name: &str, subtext: &str) -> Option<u32> {
    let name = name.to_lowercase();
    let subtext = subtext.to_lowercase();
    spells
        .iter()
        .find(|spell| spell.name.to_lowercase() == name && spell.subtext.to_lowercase() == subtext)
        .map(|spell| spell.id)
}
