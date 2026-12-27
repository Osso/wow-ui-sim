//! The socket types of an item and the gems in them, for the item tooltip and the socket panel.

use crate::items::ItemInfo;
use sim_inventory::ItemSocketProjectionRow;

/// `Enum.ItemGemColor` 1 to 30 (VERIFIED, clean room answer 388).
const NAMES: [&str; 30] = [
    "Meta",
    "Red",
    "Yellow",
    "Blue",
    "Hydraulic",
    "Cogwheel",
    "Prismatic",
    "Iron",
    "Blood",
    "Shadow",
    "Fel",
    "Arcane",
    "Frost",
    "Fire",
    "Water",
    "Life",
    "Wind",
    "Holy",
    "PunchcardRed",
    "PunchcardYellow",
    "PunchcardBlue",
    "Domination",
    "Cypher",
    "Tinker",
    "Primordial",
    "Fragrance",
    "SingingThunder",
    "SingingSea",
    "SingingWind",
    "Fiber",
];

pub(crate) fn socket_type_name(kind: u8) -> &'static str {
    usize::from(kind)
        .checked_sub(1)
        .and_then(|place| NAMES.get(place))
        .copied()
        .unwrap_or("Unknown")
}

/// The type in the `socketType` field of an empty socket, which selects the picture of the stock UI.
pub(crate) fn picture_type(name: &str) -> &str {
    match name {
        "Cypher" | "Primordial" => "Meta",
        "Tinker" => "PunchcardRed",
        "SingingThunder" => "Yellow",
        "SingingSea" => "Blue",
        "SingingWind" => "Red",
        "Fiber" => "Hydraulic",
        name => name,
    }
}

/// The sockets of the item row with the gem items of a link.
pub(crate) fn socket_rows(item: &ItemInfo, gems: [u32; 3]) -> Vec<ItemSocketProjectionRow> {
    item.socket_types
        .into_iter()
        .zip(gems)
        .filter(|(kind, _)| *kind != 0)
        .map(|(kind, gem)| ItemSocketProjectionRow {
            socket_type: Some(socket_type_name(kind).to_string()),
            gem_icon: None,
            gem_item_id: (gem != 0).then_some(gem),
        })
        .collect()
}
