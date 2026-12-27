//! Glue customization projection from the pinned DB2 exports of the client.

use super::{Category, Choice, Icon, OptionRecord, PublishedValue};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const UNDRESS_MODEL: u32 = 1;
const SUBCATEGORY: u32 = 2;

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
const CATALOG_JSON: &str =
    include_str!("../../../data/db2/retail-12.1.5.70688/character-creation-catalog.json");
#[cfg(feature = "client-ptr")]
const CATALOG_JSON: &str =
    include_str!("../../../data/db2/ptr-12.1.7.70493/character-creation-catalog.json");
#[cfg(feature = "client-wowforever")]
const CATALOG_JSON: &str =
    include_str!("../../../data/db2/wowforever-1.60.1.70707/character-creation-catalog.json");

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(CATALOG_JSON).expect("invalid character creation DB2 projection")
});

#[derive(Deserialize)]
struct Catalog {
    models: Vec<(i64, i64, u32)>,
    categories: Vec<CategoryRow>,
    options: BTreeMap<u32, Vec<OptionRow>>,
}

#[derive(Deserialize)]
struct CategoryRow {
    id: u32,
    name: String,
    icon_id: u32,
    icon: Option<String>,
    selected_icon_id: u32,
    selected_icon: Option<String>,
    order: i64,
    zoom: i32,
    distance: f64,
    flags: u32,
    form_id: u32,
}

#[derive(Deserialize)]
struct OptionRow {
    category: u32,
    id: u32,
    name: String,
    order: i64,
    option_type: u32,
    choices: Vec<ChoiceRow>,
}

#[derive(Deserialize)]
struct ChoiceRow {
    id: u32,
    name: String,
    sound_kit: u32,
}

pub(super) fn categories_for_model(race: i64, sex: i64) -> Vec<Category> {
    let Some((_, _, model)) = CATALOG
        .models
        .iter()
        .find(|row| (row.0, row.1) == (race, sex))
    else {
        return Vec::new();
    };
    let Some(options) = CATALOG.options.get(model) else {
        return Vec::new();
    };
    let mut by_category = BTreeMap::<_, Vec<_>>::new();
    for option in options {
        by_category.entry(option.category).or_default().push(option);
    }
    CATALOG
        .categories
        .iter()
        .filter_map(|row| {
            let options = by_category.remove(&row.id)?;
            Some(row.publish(options))
        })
        .collect()
}

impl CategoryRow {
    fn publish(&self, options: Vec<&OptionRow>) -> Category {
        let mut category = Category::new(self.zoom);
        category.stored_order_key = self.order;
        category.icon = icon(self.icon_id, self.icon.as_deref());
        category.selected_icon = icon(self.selected_icon_id, self.selected_icon.as_deref());
        category.camera_distance_offset = Some(self.distance);
        category.options = options.into_iter().map(OptionRow::publish).collect();
        category.fields = vec![
            ("id".into(), number(self.id)),
            ("name".into(), text(&self.name)),
            (
                "undressModel".into(),
                PublishedValue::Boolean(self.flags & UNDRESS_MODEL != 0),
            ),
            (
                "subcategory".into(),
                PublishedValue::Boolean(self.flags & SUBCATEGORY != 0),
            ),
            ("spellShapeshiftFormID".into(), optional_id(self.form_id)),
            ("hasNewChoices".into(), PublishedValue::Boolean(false)),
            (
                "needsNativeFormCategory".into(),
                PublishedValue::Boolean(false),
            ),
        ];
        category
    }
}

impl OptionRow {
    fn publish(&self) -> OptionRecord {
        OptionRecord {
            stored_order_key: self.order,
            fields: vec![
                ("id".into(), number(self.id)),
                ("name".into(), text(&self.name)),
                ("optionType".into(), number(self.option_type)),
                ("currentChoiceIndex".into(), number(1)),
                ("hasNewChoices".into(), PublishedValue::Boolean(false)),
                (
                    "isSound".into(),
                    PublishedValue::Boolean(self.choices.iter().any(|row| row.sound_kit != 0)),
                ),
            ],
            choices: self.choices.iter().map(ChoiceRow::publish).collect(),
        }
    }
}

impl ChoiceRow {
    fn publish(&self) -> Choice {
        Choice {
            fields: vec![
                ("id".into(), number(self.id)),
                ("name".into(), text(&self.name)),
                ("soundKit".into(), optional_id(self.sound_kit)),
                ("ineligibleChoice".into(), PublishedValue::Boolean(false)),
                ("isNew".into(), PublishedValue::Boolean(false)),
                ("isLocked".into(), PublishedValue::Boolean(false)),
            ],
        }
    }
}

fn icon(id: u32, name: Option<&str>) -> Icon {
    Icon {
        id,
        resolved: name.map(|name| name.as_bytes().to_vec()),
    }
}

fn number(value: u32) -> PublishedValue {
    PublishedValue::Number(f64::from(value))
}

fn optional_id(value: u32) -> PublishedValue {
    if value == 0 {
        PublishedValue::Nil
    } else {
        number(value)
    }
}

fn text(value: &str) -> PublishedValue {
    PublishedValue::Text(value.as_bytes().to_vec())
}
