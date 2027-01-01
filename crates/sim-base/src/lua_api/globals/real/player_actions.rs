/// `GetSheathState` values: 1 = weapons sheathed, 2 = melee weapons drawn.
pub const SHEATHED: u8 = 1;

#[derive(Debug)]
pub struct PlayerActionState {
    pub sheath_state: u8,
    #[cfg(not(feature = "client-wrath"))]
    pub self_highlight: bool,
    pub allow_low_level_raid: bool,
    pub out_of_bounds: bool,
    pub controlling_unit: bool,
    pub following: Option<String>,
}

impl Default for PlayerActionState {
    fn default() -> Self {
        Self {
            sheath_state: SHEATHED,
            // UNKNOWN for Mists, Era and Anniversary; the value of Retail.
            #[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
            self_highlight: false,
            // R88h228: the 70707 image byte is 1; the in-game startup value is INFERRED.
            #[cfg(feature = "client-wowforever")]
            self_highlight: true,
            allow_low_level_raid: false,
            out_of_bounds: false,
            controlling_unit: false,
            following: None,
        }
    }
}
