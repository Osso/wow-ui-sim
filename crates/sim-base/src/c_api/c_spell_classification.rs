use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default)]
pub struct SpellClassification {
    pub consumable: bool,
    pub crowd_control: bool,
    pub external_defensive: bool,
}

pub type SpellClassifications = HashMap<u32, SpellClassification>;
