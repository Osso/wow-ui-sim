#[cfg(classic_client_api)]
use sim_base::class_spellbook::Catalog;
#[cfg(classic_client_api)]
pub(crate) use sim_base::class_spellbook::CatalogSpell;
#[cfg(classic_client_api)]
pub(crate) use sim_base::class_spellbook::PlayerFilter;
pub(crate) use sim_base::class_spellbook::book_order;
pub(crate) use sim_base::class_spellbook::book_tabs;
#[cfg(any(classic_client_api, test))]
use sim_base::class_spellbook::catalog;
#[cfg(feature = "client-mists")]
#[cfg(classic_client_api)]
pub(crate) use sim_base::class_spellbook::is_hidden;
#[cfg(classic_client_api)]
pub(crate) use sim_base::class_spellbook::player_filter;
#[cfg(any(feature = "client-mists", feature = "client-wowforever"))]
pub(crate) use sim_base::class_spellbook::spell;
/// The spells of all classes and races.
#[cfg(test)]
pub(crate) fn all_spells() -> impl Iterator<Item = u32> {
    catalog().spells.iter().map(|spell| spell.id)
}

/// The spells of a specialization of the class, by name.
pub(crate) fn specialization_spells(class_id: i32, spec_id: i32) -> Option<Vec<u32>> {
    let (_, _, spells) = book_tabs(class_id).find(|(tab, ..)| tab.spec_id == Some(spec_id))?;
    let mut ids: Vec<u32> = spells.map(|spell| spell.id).collect();
    ids.sort_by_key(|&id| book_order(id));
    Some(ids)
}

/// The names of the specializations of the class that have the spell.
#[cfg(feature = "client-mists")]
pub(crate) fn specializations_with(class_id: i32, spell_id: u32) -> Vec<&'static str> {
    book_tabs(class_id)
        .filter(|(tab, ..)| tab.spec_id.is_some())
        .filter_map(|(tab, _, mut spells)| {
            spells.any(|spell| spell.id == spell_id).then_some(tab.name)
        })
        .collect()
}

#[cfg(classic_client_api)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum BookPart {
    General,
    Class,
}

/// The spells in one part of the book that the player learns at `level`, in book order.
#[cfg(classic_client_api)]
pub(crate) fn spells_new_at(player: &PlayerFilter, level: i32, part: BookPart) -> Vec<u32> {
    let Catalog { tabs, spells, .. } = catalog();
    let in_part =
        |spell: &CatalogSpell| (tabs[spell.tab].class_id == 0) == (part == BookPart::General);
    let mut new_spells: Vec<_> = spells
        .iter()
        .filter(|spell| in_part(spell) && spell.is_new_at(level, tabs, player))
        .collect();
    #[cfg(feature = "client-mists")]
    new_spells.retain(|spell| !is_hidden(spell.id));
    new_spells.sort_by_key(|spell| (spell.tab, book_order(spell.id)));
    new_spells.iter().map(|spell| spell.id).collect()
}
