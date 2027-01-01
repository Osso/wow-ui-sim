use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct UnitObservations {
    pub units: BTreeMap<String, UnitReading>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct UnitReading {
    pub trivial: bool,
    pub power_bar_timers: u32,
    #[cfg(modern_retail_api)]
    pub allied_race: bool,
    #[cfg(modern_retail_api)]
    pub heritage_armor_unlocked: bool,
    pub show_name: Option<bool>,
    pub widget_set: Option<u32>,
    pub widgets_only: bool,
    pub pvp_classification: Option<u32>,
    #[cfg(modern_retail_api)]
    pub mercenary: bool,
    pub pvp_sanctuary: bool,
    #[cfg(modern_retail_api)]
    pub chromie_time_id: u32,
    #[cfg(modern_retail_api)]
    pub in_party_shard: bool,
    #[cfg(feature = "retail-12-1-5")]
    pub quest_trivial_range: Option<u32>,
    #[cfg(feature = "retail-12-1-5")]
    pub scaling_quest_trivial_range: Option<u32>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
impl UnitObservations {
    pub fn player_chromie_time_id(&self) -> u32 {
        self.units
            .get("player")
            .map_or(0, |row| row.chromie_time_id)
    }
}
