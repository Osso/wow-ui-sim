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
    fn a_wrong_house_is_rejected() {
        for (guids, selected) in [(&["A", "A"][..], "A"), (&[""][..], ""), (&["A"][..], "B")] {
            assert!(PlacedDecorState::from_json(&house(guids, selected)).is_err());
        }
    }
}
