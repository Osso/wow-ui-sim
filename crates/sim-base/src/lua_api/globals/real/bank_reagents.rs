//! PTR and Forever bank-reagent permission query.

/// UNKNOWN universal character default. EMULATED game scenario: a present
/// player object with its permission bit clear and no active restriction rule.
/// Fixtures supply this state; no bank-open, location, ownership or server
/// inference is made.
pub(crate) fn unknown_character_default() -> Option<bool> {
    Some(false)
}

/// True while the rule `CraftFromBankRestricted` is not active, and with it when the player has the
/// permission (VERIFIED, clean room 403).
pub fn are_allowed(sim: &crate::lua_api::SimState, restricted: bool) -> bool {
    sim.bank_reagent_object
        .is_some_and(|permission| !restricted || permission)
}
