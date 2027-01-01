use super::ItemIdentity;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::find_identity_slot;
use crate::lua_api::state::SimState;

pub fn owned_comparison_level(sim: &SimState, identity: &ItemIdentity) -> Option<u16> {
    #[cfg(feature = "retail-12-1-5")]
    {
        let id = match identity {
            ItemIdentity::Owned(id) => Some(*id),
            ItemIdentity::Guid { bag, slot, .. } => {
                sim.bag_items.get(&(*bag, *slot))?.owned_identity
            }
            ItemIdentity::Hyperlink(_) => None,
        };
        crate::c_api::item_upgrade_preview::owned_level_by_identity(sim, id)
            .and_then(|level| u16::try_from(level).ok())
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    {
        let _ = (sim, identity);
        None
    }
}

/// The slots of worn armor and accessories. The hands have their own rules: see `worn`.
pub fn supported_slots(inventory_type: u8) -> &'static [i32] {
    match inventory_type {
        1 => &[1],       // head
        2 => &[2],       // neck
        3 => &[3],       // shoulders
        4 => &[4],       // shirt
        5 | 20 => &[5],  // chest/robe
        6 => &[6],       // waist
        7 => &[7],       // legs
        8 => &[8],       // feet
        9 => &[9],       // wrist
        10 => &[10],     // hands
        11 => &[11, 12], // rings
        12 => &[13, 14], // trinkets
        16 => &[15],     // back
        19 => &[19],     // tabard
        _ => &[],
    }
}
