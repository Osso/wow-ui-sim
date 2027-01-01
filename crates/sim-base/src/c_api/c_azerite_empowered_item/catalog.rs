use crate::c_api::tooltip_power_catalog_data::AZERITE_POWER_SPELLS;
use std::collections::HashMap;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Catalog {
    pub items: HashMap<i32, HashMap<i32, Vec<Tier>>>,
    pub powers: HashMap<i32, Power>,
    pub heart_power_level: i32,
    pub heart_equipped: bool,
}

impl Catalog {
    pub fn spell_for_power(&self, power_id: i32) -> Option<u32> {
        let key = u32::try_from(power_id).ok()?;
        if let Some(power) = self.powers.get(&power_id) {
            return u32::try_from(power.spell_id).ok();
        }
        let index = AZERITE_POWER_SPELLS
            .binary_search_by_key(&key, |&(id, _)| id)
            .ok()?;
        Some(AZERITE_POWER_SPELLS[index].1)
    }
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tier {
    #[serde(rename = "azeritePowerIDs")]
    pub azerite_power_ids: Vec<i32>,
    pub unlock_level: i32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Power {
    #[serde(rename = "spellID")]
    pub spell_id: i32,
    pub specs: Vec<Spec>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spec {
    #[serde(rename = "classID")]
    pub class_id: i32,
    #[serde(rename = "specID")]
    pub spec_id: i32,
}
