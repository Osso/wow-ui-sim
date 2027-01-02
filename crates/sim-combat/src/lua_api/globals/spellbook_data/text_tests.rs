//! The descriptions of the spells of the books. See `docs/specs/tooltip-item-use-line.md`.

use super::*;
use crate::lua_api::SimState;
use crate::spell_description_resolver::resolve_spell_description;
use std::collections::HashSet;

const PROVENANCE: &str = include_str!("../../../../../../data/blizzard/item_effect_texts/provenance.json");

fn generator_client() -> &'static str {
    if cfg!(feature = "client-retail") {
        "retail"
    } else if cfg!(feature = "client-ptr") {
        "ptr"
    } else if cfg!(feature = "client-wowforever") {
        "wowforever"
    } else if cfg!(feature = "client-mists") {
        "mists"
    } else if cfg!(feature = "client-wrath") {
        "wrath"
    } else {
        "era"
    }
}

#[cfg(feature = "retail-12-1-5")]
fn class_spells() -> impl Iterator<Item = u32> {
    let books = (1..=13).flat_map(|class| (1..=4).map(move |spec| (class, spec)));
    let lines = books.filter_map(|(class, spec)| retail::class_catalogue(class, spec));
    let entries = lines.flatten().flat_map(|line| line.spells);
    entries.map(|entry| entry.spell_id)
}

/// The spells of the books of all classes and races.
fn all_book_spells() -> HashSet<u32> {
    #[cfg(feature = "retail-12-1-5")]
    let spells = class_spells();
    #[cfg(not(feature = "retail-12-1-5"))]
    let spells = {
        let entries = class_book::PROFESSION_LINES
            .iter()
            .flat_map(|line| line.spells);
        let professions = entries.map(|entry| entry.spell_id);
        professions.chain(crate::class_spellbook::all_spells())
    };
    spells.collect()
}

/// The spells whose text the generator left out: the client has none, or an amount of it is not known.
fn left_out_spells() -> HashSet<u32> {
    let provenance: serde_json::Value = serde_json::from_str(PROVENANCE).expect("JSON");
    let reasons = &provenance[generator_client()]["book spells left out"];
    let spells = reasons.as_object().expect("spells with reasons").keys();
    spells.map(|id| id.parse().expect("spell ID")).collect()
}

#[test]
fn each_spell_of_a_book_has_a_text_or_a_reason() {
    let left_out = left_out_spells();
    let book = all_book_spells();
    assert!(book.len() > 300, "{}", book.len());
    let mut missing: Vec<u32> = book
        .into_iter()
        .filter(|&id| crate::spell_descriptions::get_spell_description(id).is_none())
        .filter(|id| !left_out.contains(id))
        .collect();
    missing.sort_unstable();
    assert_eq!(missing, [0; 0]);
}

/// A smaller number is progress: write it here. `provenance.json` has the reasons.
#[test]
fn the_number_of_the_left_out_spells_does_not_grow() {
    let expected = match generator_client() {
        "retail" | "ptr" => 8,
        "mists" => 6,
        "wowforever" => 50,
        "wrath" => 75,
        _ => 62,
    };
    let left_out = left_out_spells();
    assert_eq!(left_out.len(), expected, "{left_out:?}");
}

#[test]
fn spells_of_other_classes_show_the_text_of_the_client() {
    let shown = |id| resolve_spell_description(&SimState::default(), id);
    if cfg!(feature = "retail-12-1-5") {
        let eye = "Summons an Eye of Kilrogg and binds your vision to it.";
        assert!(shown(126).starts_with(eye), "{}", shown(126));
        return;
    }
    let block = "Gives a chance to block enemy melee and ranged attacks.";
    assert_eq!(shown(107), block);
    // Rank 1 grows to level 5: 39 to 47 with 0.8 for each level.
    if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        assert_eq!(shown(635), "Heals a friendly target for 42 to 51.");
    }
}
