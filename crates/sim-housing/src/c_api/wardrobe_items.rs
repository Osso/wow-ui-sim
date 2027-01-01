use crate::lua_api::SimState;
use crate::lua_api::state_types::TransmogAppearance;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub(crate) use sim_base::c_api::wardrobe_items::source_info;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
use sim_data_profile::wardrobe::{SOURCES, WardrobeSource};

/// Name and quality of the item behind a source. The wardrobe rows come from the
/// client's own item table; the shared catalog holds Retail rows.
pub(crate) fn identity(
    sim: &SimState,
    appearance: &TransmogAppearance,
) -> Option<(&'static str, i32)> {
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    if let Some(row) = source(appearance) {
        return Some((row.name, row.quality));
    }
    let item = sim.item_info(appearance.item_id as u32)?;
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

#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub(crate) fn source(appearance: &TransmogAppearance) -> Option<&'static WardrobeSource> {
    let index = SOURCES
        .binary_search_by_key(&appearance.source_id, |row| row.id)
        .ok()?;
    Some(&SOURCES[index]).filter(|row| row.item == appearance.item_id)
}
