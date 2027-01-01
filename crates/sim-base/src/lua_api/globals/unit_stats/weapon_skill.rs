use crate::lua_api::state::SimState;
pub const UNARMED: &str = "Unarmed";

/// Skill line of the item in `slot`; `empty` is the line of an empty slot.
/// `None`: no skill line, as for a shield.
pub fn slot_line(sim: &SimState, slot: i32, empty: Option<&'static str>) -> Option<&'static str> {
    const WEAPON_CLASS: u8 = 2;
    let Some(equipped) = sim.player.equipped_items.get(&slot) else {
        return empty;
    };
    sim.item_kind(equipped.item_id)
        .filter(|kind| kind.class == WEAPON_CLASS)
        .and_then(|kind| weapon_line_name(kind.subclass))
}

/// Skill line of a weapon subclass. INFERRED: Fist Weapons reads Unarmed, as an
/// empty hand does.
fn weapon_line_name(subclass: u8) -> Option<&'static str> {
    match subclass {
        0 => Some("Axes"),
        1 => Some("Two-Handed Axes"),
        2 => Some("Bows"),
        3 => Some("Guns"),
        4 => Some("Maces"),
        5 => Some("Two-Handed Maces"),
        6 => Some("Polearms"),
        7 => Some("Swords"),
        8 => Some("Two-Handed Swords"),
        10 => Some("Staves"),
        13 => Some(UNARMED),
        15 => Some("Daggers"),
        16 => Some("Thrown"),
        18 => Some("Crossbows"),
        19 => Some("Wands"),
        20 => Some("Fishing"),
        _ => None,
    }
}
