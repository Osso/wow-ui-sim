//! Item facts of wardrobe sources: name, quality and the class that shows them.

use crate::lua_api::SimState;
use crate::lua_api::state_types::TransmogAppearance;

/// Name and quality of the item behind a source.
#[cfg(not(feature = "client-mists"))]
pub(crate) fn identity(appearance: &TransmogAppearance) -> Option<(&'static str, i32)> {
    catalog_identity(appearance)
}

/// Mists names come from its own item table; the shared catalog holds Retail rows.
#[cfg(feature = "client-mists")]
pub(crate) fn identity(appearance: &TransmogAppearance) -> Option<(&'static str, i32)> {
    source(appearance)
        .map(|row| (row.name, row.quality))
        .or_else(|| catalog_identity(appearance))
}

fn catalog_identity(appearance: &TransmogAppearance) -> Option<(&'static str, i32)> {
    let item = crate::items::get_item(appearance.item_id as u32)?;
    Some((item.name, i32::from(item.quality)))
}

#[cfg(not(feature = "client-mists"))]
pub(crate) fn suits_player(_sim: &SimState, _appearance: &TransmogAppearance) -> bool {
    true
}

/// INFERRED: the Mists wardrobe has no class menu, so each armor slot lists the
/// armor type of the player's class. Cloaks, shirts and tabards suit every class.
#[cfg(feature = "client-mists")]
pub(crate) fn suits_player(sim: &SimState, appearance: &TransmogAppearance) -> bool {
    const ARMOR_CATEGORIES: [i32; 8] = [1, 2, 4, 7, 8, 9, 10, 11];
    source(appearance).is_none_or(|row| {
        row.subclass == 0
            || !ARMOR_CATEGORIES.contains(&row.category)
            || row.subclass == armor_subclass(sim.player.class_index)
    })
}

/// Armor item subclass of a class: 1 cloth, 2 leather, 3 mail, 4 plate.
#[cfg(feature = "client-mists")]
fn armor_subclass(class: i32) -> i32 {
    match class {
        5 | 8 | 9 => 1,
        4 | 10 | 11 => 2,
        3 | 7 => 3,
        _ => 4,
    }
}

#[cfg(feature = "client-mists")]
fn source(
    appearance: &TransmogAppearance,
) -> Option<&'static sim_data_profile::wardrobe_mists::WardrobeSource> {
    let rows = sim_data_profile::wardrobe_mists::SOURCES;
    let index = rows
        .binary_search_by_key(&appearance.source_id, |row| row.id)
        .ok()?;
    Some(&rows[index]).filter(|row| row.item == appearance.item_id)
}
