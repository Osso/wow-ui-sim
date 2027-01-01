//! PTR and Forever bank-reagent permission query.

/// UNKNOWN universal character default. EMULATED game scenario: a present
/// player object with its permission bit clear and no active restriction rule.
/// Fixtures supply this state; no bank-open, location, ownership or server
/// inference is made.
pub(crate) fn unknown_character_default() -> Option<bool> {
    Some(false)
}
