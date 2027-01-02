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

/// Whether a gem with the color mask `GemProperties.Type` matches the socket. INFERRED from the masks of the gem
/// tables: one bit for each type, without Prismatic, which takes red, yellow and blue.
pub(crate) fn matches_gem(name: &str, colors: u32) -> bool {
    const PRISMATIC: usize = 6;
    let mask = match NAMES.iter().position(|known| *known == name) {
        Some(PRISMATIC) => 0b1110,
        Some(place) if place > PRISMATIC => 1 << (place - 1),
        Some(place) => 1 << place,
        None => 0,
    };
    colors & mask != 0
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

/// The at most three sockets of the resolved item with the gem items of a link; the fourth gem number of a link is no gem
/// (VERIFIED on Retail and Forever, answer 692, D1 and D2). A gem without a socket in the row is in an added socket, which
/// is prismatic (answer 388), and so are `added` more without a gem, the sockets of the enchantment (answer 692, D4).
/// INFERRED: the link does not show an added socket that is empty.
pub(crate) fn socket_rows(
    item: &ItemInfo,
    gems: [u32; 4],
    mut added: u32,
) -> Vec<ItemSocketProjectionRow> {
    const PRISMATIC: u8 = 7;
    item.socket_types
        .into_iter()
        .zip(gems)
        .map(|(kind, gem)| {
            if kind != 0 || (gem == 0 && added == 0) {
                return (kind, gem);
            }
            added = added.saturating_sub(1);
            (PRISMATIC, gem)
        })
        .filter(|(kind, _)| *kind != 0)
        .map(|(kind, gem)| ItemSocketProjectionRow {
            socket_type: Some(socket_type_name(kind).to_string()),
            gem_icon: None,
            gem_item_id: (gem != 0).then_some(gem),
        })
        .collect()
}
