//! Unit snapshots and host observations used by target selection.

/// Server-provided interaction capabilities for a resolved world object.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnitInteraction {
    pub is_game_object: bool,
    pub has_loot: bool,
    pub interactable: bool,
    pub in_range: bool,
}

/// Information about the current target.
#[derive(Clone)]
pub struct TargetInfo {
    pub unit_id: String,
    pub name: String,
    pub class_index: i32,
    pub level: i32,
    pub health: i32,
    pub health_max: i32,
    pub power: i32,
    pub power_max: i32,
    pub power_type: i32,
    pub power_type_name: String,
    pub is_player: bool,
    pub is_enemy: bool,
    /// Explicit vehicle-UI fact for this unit snapshot, independent of hostility.
    pub has_vehicle_ui: bool,
    pub guid: String,
    /// "normal", "elite", "rare", "rareelite", "worldboss", "trivial", "minus".
    pub classification: String,
    /// "Humanoid", "Beast", "Demon", "Undead", "Elemental", "Dragonkin", etc.
    pub creature_type: String,
    /// The race of the unit: 0-based index into `RACE_DATA`. A creature has none unless supplied.
    pub race_index: Option<usize>,
    /// 1-8: 1=Hostile, 4=Neutral, 5=Friendly (relative to player).
    pub reaction: i32,
    pub interaction: UnitInteraction,
}

/// Host observation of a resolved world object for Retail nearest targeting.
pub struct NearestTargetUnit {
    pub unit: TargetInfo,
    pub position: [f32; 3],
    pub creature_type_flags: u32,
    /// Released-spirit observation, independent of the unit's supplied health.
    pub is_ghost: bool,
    pub feigning_death: bool,
    pub can_attack: bool,
    pub can_assist: bool,
}

/// Raw world coordinates and candidates in observed enumeration order.
pub struct NearestTargetWorld {
    pub origin: [f32; 3],
    pub candidates: Vec<NearestTargetUnit>,
}
