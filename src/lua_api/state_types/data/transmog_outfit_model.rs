//! Mutable outfit contents; catalog metadata stays in `OutfitCatalog`.

use std::collections::{BTreeMap, HashMap};

use super::transmog_outfit_viewed_slot::ViewedOutfitSlotInfo;

pub type SlotKey = (i32, i32, i32);
pub type SituationKey = (i32, i32, i32, i32);

#[derive(Debug, Clone)]
pub struct SituationCategory {
    pub trigger_id: i32,
    pub name: String,
    pub description: String,
    pub is_radio_button: bool,
    pub groups: Vec<SituationGroup>,
}

#[derive(Debug, Clone)]
pub struct SituationGroup {
    pub group_id: i32,
    pub secondary_id: i32,
    pub options: Vec<(String, SituationKey)>,
}

#[derive(Debug, Clone, Default)]
pub struct OutfitContents {
    pub slots: HashMap<SlotKey, ViewedOutfitSlotInfo>,
    pub situations: BTreeMap<SituationKey, bool>,
    pub secondary_slots: HashMap<i32, bool>,
}

#[derive(Debug)]
pub struct OutfitState {
    pub saved: HashMap<i64, OutfitContents>,
    pub pending_slots: BTreeMap<SlotKey, ViewedOutfitSlotInfo>,
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub(crate) sheathe_choices: HashMap<i64, Vec<SheatheChoice>>,
    pub pending_situations: BTreeMap<SituationKey, bool>,
    pub viewed_weapon_options: HashMap<i32, i32>,
    pub situation_categories: Vec<SituationCategory>,
    pub max_outfits_by_source: [u32; 3],
    pub unlocked_by_source: [u32; 3],
    pub next_outfit_cost: u64,
    pub slot_cost: u64,
    /// Host event/discount policy inputs, not inferred from outfit metadata.
    pub event_active: bool,
    pub in_event: bool,
    pub usable_discount_available: bool,
}

impl Default for OutfitState {
    fn default() -> Self {
        // INFERRED simulator policy: twenty purchased slots available, no
        // stamped/automatic grants, free creation/application until host prices
        // are supplied. These are not claimed as native caps or prices.
        Self {
            saved: HashMap::new(),
            pending_slots: BTreeMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            sheathe_choices: HashMap::new(),
            pending_situations: BTreeMap::new(),
            viewed_weapon_options: HashMap::new(),
            // INFERRED: no native category catalog is fabricated; host provides
            // trigger/group metadata, while selections read real outfit state.
            situation_categories: Vec::new(),
            max_outfits_by_source: [0, 0, 20],
            unlocked_by_source: [0, 0, 20],
            next_outfit_cost: 0,
            slot_cost: 0,
            // INFERRED: no event or discount without explicit host inputs.
            event_active: false,
            in_event: false,
            usable_discount_available: false,
        }
    }
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SheatheChoice {
    pub(crate) sheathe_category: i32,
    pub(crate) category_name: String,
}
