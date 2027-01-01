use std::collections::HashSet;

/// The add-ons that other characters disabled. INFERRED: an add-on without a choice is enabled.
#[derive(Debug, Default)]
pub struct OtherCharacterAddons {
    pub disabled: DisabledAddons,
    saved: DisabledAddons,
}

/// Pairs of a character and an add-on folder.
pub type DisabledAddons = HashSet<(String, String)>;

impl OtherCharacterAddons {
    pub fn save(&mut self) {
        self.saved = self.disabled.clone();
    }

    pub fn reset(&mut self) {
        self.disabled = self.saved.clone();
    }
}
