//! The decor pieces that stand in the house, and which one is selected or hovered.

use serde_json::{Value, json};

// HousingCatalogConstantsDocumentation.lua:26–39.
const SMALL: i32 = 66;

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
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
    pub data_tags: Value,
    pub size: i32,
}

#[derive(Clone, Debug)]
pub struct PlacedDecorState {
    pub records: Vec<PlacedDecor>,
    pub selected: Option<String>,
    pub hovered: Option<String>,
}

impl Default for PlacedDecorState {
    fn default() -> Self {
        // Preserve the existing simulator scenario; these are not native catalog records.
        Self {
            records: vec![
                fixture(1001, "Sunspire Chair"),
                fixture(2001, "Azure Reading Lamp"),
            ],
            selected: Some("Decor-Selection-2001".into()),
            hovered: None,
        }
    }
}

fn fixture(id: i32, name: &str) -> PlacedDecor {
    PlacedDecor {
        guid: format!("Decor-Selection-{id}"),
        id,
        name: name.into(),
        is_locked: false,
        can_be_customized: true,
        can_be_removed: true,
        is_allowed_outdoors: true,
        is_allowed_indoors: true,
        is_refundable: false,
        dye_slots: Vec::new(),
        data_tags: json!({}),
        size: SMALL,
    }
}

impl PlacedDecorState {
    pub fn find(&self, guid: &str) -> Option<&PlacedDecor> {
        self.records.iter().find(|record| record.guid == guid)
    }
}
