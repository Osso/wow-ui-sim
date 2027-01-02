/// The state of one model index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuxSlot {
    Free,
    Used,
    /// The client frees the index later, not inside the call.
    Destroyed,
}

#[cfg(feature = "client-retail")]
static DISPLAYS: &[u8] =
    include_bytes!("../../../../../data/blizzard/creature_displays/retail.bin");
#[cfg(feature = "client-ptr")]
static DISPLAYS: &[u8] = include_bytes!("../../../../../data/blizzard/creature_displays/ptr.bin");
#[cfg(feature = "client-wowforever")]
static DISPLAYS: &[u8] =
    include_bytes!("../../../../../data/blizzard/creature_displays/wowforever.bin");

/// Whether the client has the creature display. Data: `tools/gen_creature_displays.py`.
#[cfg(modern_retail_api)]
pub fn is_creature_display(id: i32) -> bool {
    u32::try_from(id).is_ok_and(|id| crate::spell_lookup::has_bit(DISPLAYS, id))
}
