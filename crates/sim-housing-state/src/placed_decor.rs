//! The decor pieces that stand in the house, and which one is selected or hovered.

use serde_json::Value;

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlacedDecor {
    #[serde(rename = "decorGUID")]
    pub guid: String,
    #[serde(rename = "decorID")]
    pub id: i32,
    pub name: String,
    pub is_locked: bool,
    pub can_be_customized: bool,
    pub can_be_removed: bool,
    pub is_allowed_outdoors: bool,
    pub is_allowed_indoors: bool,
    pub is_refundable: bool,
    pub dye_slots: Vec<Value>,
    #[serde(rename = "dataTagsByID")]
    pub data_tags: serde_json::Map<String, Value>,
    pub size: i32,
    /// A piece that the player tries before he buys it. It is no part of the instance info.
    #[serde(default, skip_serializing)]
    pub is_preview: bool,
}

/// The color ID that stands for a slot without a dye.
pub const NO_DYE: u32 = 0;

impl PlacedDecor {
    /// Puts a color into a dye slot. A slot that does not exist is left out.
    pub fn save_dye(&mut self, slot_id: u32, color_id: u32) {
        let slot = self
            .dye_slots
            .iter_mut()
            .filter_map(Value::as_object_mut)
            .find(|slot| slot.get("ID").and_then(Value::as_u64) == Some(slot_id.into()));
        let Some(slot) = slot else {
            return;
        };
        slot.remove("dyeColorName");
        if color_id == NO_DYE {
            slot.remove("dyeColorID");
        } else {
            slot.insert("dyeColorID".into(), color_id.into());
        }
    }
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlacedDecorState {
    pub records: Vec<PlacedDecor>,
    pub selected: Option<String>,
    pub hovered: Option<String>,
}

impl PlacedDecorState {
    /// Reads a supplied house: each GUID is unique, and a target is one of the records.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let placed: Self = serde_json::from_str(json).map_err(|error| error.to_string())?;
        let mut guids = std::collections::HashSet::new();
        for record in &placed.records {
            if record.guid.is_empty() || !guids.insert(record.guid.as_str()) {
                return Err(format!("empty or repeated decorGUID {:?}", record.guid));
            }
        }
        for target in [&placed.selected, &placed.hovered].into_iter().flatten() {
            if !guids.contains(target.as_str()) {
                return Err(format!("no record has the decorGUID {target:?}"));
            }
        }
        Ok(placed)
    }

    /// The pieces that belong to the house, without the previews.
    pub fn owned(&self) -> impl Iterator<Item = &PlacedDecor> {
        self.records.iter().filter(|record| !record.is_preview)
    }

    pub fn find_mut(&mut self, guid: &str) -> Option<&mut PlacedDecor> {
        self.records.iter_mut().find(|record| record.guid == guid)
    }

    pub fn find(&self, guid: &str) -> Option<&PlacedDecor> {
        self.records.iter().find(|record| record.guid == guid)
    }
}

#[cfg(test)]
mod tests {
    use super::PlacedDecorState;

    fn house(guids: &[&str], selected: &str) -> String {
        let records: Vec<_> = guids
            .iter()
            .map(|guid| {
                serde_json::json!({
                    "decorGUID": guid, "decorID": 5, "name": "Chair", "isLocked": false,
                    "canBeCustomized": true, "canBeRemoved": true, "isAllowedOutdoors": true,
                    "isAllowedIndoors": true, "isRefundable": false, "dyeSlots": [],
                    "dataTagsByID": {}, "size": 66,
                })
            })
            .collect();
        serde_json::json!({ "records": records, "selected": selected }).to_string()
    }

    #[test]
    fn a_supplied_house_names_its_targets() {
        let placed = PlacedDecorState::from_json(&house(&["A", "B"], "B")).unwrap();
        assert_eq!(placed.find("B").unwrap().id, 5);
        assert_eq!(placed.selected.as_deref(), Some("B"));
        assert!(
            PlacedDecorState::from_json("{}")
                .unwrap()
                .records
                .is_empty()
        );
    }

    #[test]
    fn a_saved_dye_replaces_the_color_of_its_slot() {
        let mut decor = PlacedDecorState::from_json(&house(&["A"], "A"))
            .unwrap()
            .records
            .remove(0);
        decor
            .dye_slots
            .push(serde_json::json!({ "ID": 7, "dyeColorName": "Red", "dyeColorID": 3 }));
        decor.save_dye(8, 5);
        decor.save_dye(7, 5);
        assert_eq!(
            decor.dye_slots[0],
            serde_json::json!({ "ID": 7, "dyeColorID": 5 })
        );
        decor.save_dye(7, super::NO_DYE);
        assert_eq!(decor.dye_slots[0], serde_json::json!({ "ID": 7 }));
    }

    #[test]
    fn a_wrong_house_is_rejected() {
        for (guids, selected) in [(&["A", "A"][..], "A"), (&[""][..], ""), (&["A"][..], "B")] {
            assert!(PlacedDecorState::from_json(&house(guids, selected)).is_err());
        }
    }
}
