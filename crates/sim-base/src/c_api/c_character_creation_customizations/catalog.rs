//! Glue customization projection from the pinned DB2 exports of the client.

use super::rules::{Character, Listing, Rules, is_new};
use super::{Category, Choice, Icon, OptionRecord, PublishedValue};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const UNDRESS_MODEL: u32 = 1;
const SUBCATEGORY: u32 = 2;
const CHECKBOX: u32 = 1;

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
const CATALOG_JSON: &str = include_str!(
    "../../../../../data/blizzard/db2/retail-12.1.5.70688/character-creation-catalog.json"
);
#[cfg(feature = "client-ptr")]
const CATALOG_JSON: &str = include_str!(
    "../../../../../data/blizzard/db2/ptr-12.1.7.70493/character-creation-catalog.json"
);
#[cfg(feature = "client-wowforever")]
const CATALOG_JSON: &str = include_str!(
    "../../../../../data/blizzard/db2/wowforever-1.60.1.71619/character-creation-catalog.json"
);

pub static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(CATALOG_JSON).expect("invalid character creation DB2 projection")
});

#[derive(Deserialize)]
pub struct Catalog {
    models: Vec<(i64, i64, u32)>,
    pub categories: Vec<CategoryRow>,
    pub options: BTreeMap<u32, Vec<OptionRow>>,
    requirements: BTreeMap<u32, RequirementRow>,
    pub forms: Vec<FormRow>,
    /// Every `ChrModel` of the client.
    pub model_ids: Vec<u32>,
}

/// A `ConditionalChrModel` row of an ordinary barber chair: a form of a druid or a demon of a
/// warlock. The generator leaves out fields without a condition.
#[derive(Deserialize)]
pub struct FormRow {
    pub model: u32,
    pub category: u32,
    #[serde(default)]
    pub req: u32,
    /// The player must know this spell.
    #[serde(default)]
    pub spell: u32,
    #[serde(default)]
    pub level: i32,
}

/// A `ChrCustomizationReq` row. The generator leaves out fields without a condition.
#[derive(Deserialize)]
pub struct RequirementRow {
    #[serde(rename = "type")]
    pub kind: u32,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub classes: u32,
    #[serde(default)]
    pub races: Vec<i64>,
    pub archive: Option<i32>,
    #[serde(default)]
    pub achievement: i32,
    #[serde(default)]
    pub quest: i32,
    /// `ItemModifiedAppearance` that the player must have collected.
    #[serde(default)]
    pub appearance: i32,
    /// Option ID and the choices of it that satisfy the requirement.
    #[serde(default)]
    pub choices: Vec<(u32, Vec<u32>)>,
}

#[derive(Deserialize)]
pub struct CategoryRow {
    pub id: u32,
    name: String,
    icon_id: u32,
    icon: Option<String>,
    selected_icon_id: u32,
    selected_icon: Option<String>,
    order: i64,
    zoom: i32,
    distance: f64,
    flags: u32,
    pub form_id: u32,
}

#[derive(Deserialize)]
pub struct OptionRow {
    pub category: u32,
    pub id: u32,
    name: String,
    order: i64,
    option_type: u32,
    pub choices: Vec<ChoiceRow>,
    #[serde(default)]
    pub req: u32,
    #[serde(default)]
    pub flags: u32,
}

#[derive(Deserialize)]
pub struct ChoiceRow {
    pub id: u32,
    name: String,
    sound_kit: u32,
    #[serde(default)]
    pub req: u32,
    #[serde(default)]
    pub flags: u32,
    pub new: Option<Novelty>,
}

/// Why a choice can be new: this client patch added it, or the player unlocked it.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Novelty {
    Patch,
    Unlock,
}

pub fn requirement(id: u32) -> Option<&'static RequirementRow> {
    CATALOG.requirements.get(&id)
}

pub fn options_of(character: Character) -> &'static [OptionRow] {
    let model = character.model.or_else(|| race_model(character));
    let options = model.and_then(|model| CATALOG.options.get(&model));
    options.map_or(&[], Vec::as_slice)
}

fn race_model(character: Character) -> Option<u32> {
    let wanted = (character.race, character.sex);
    let model = CATALOG.models.iter().find(|row| (row.0, row.1) == wanted);
    model.map(|(_, _, model)| *model)
}

struct ListedChoice {
    row: &'static ChoiceRow,
    listing: Listing,
    is_new: bool,
}

pub struct ListedOption {
    row: &'static OptionRow,
    choices: Vec<ListedChoice>,
    current: Option<usize>,
}

impl CategoryRow {
    pub fn publish(&self, options: Vec<ListedOption>) -> Category {
        let mut category = Category::new(self.zoom);
        category.stored_order_key = self.order;
        category.icon = icon(self.icon_id, self.icon.as_deref());
        category.selected_icon = icon(self.selected_icon_id, self.selected_icon.as_deref());
        category.camera_distance_offset = Some(self.distance);
        category.options = options.iter().map(ListedOption::publish).collect();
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
            (
                "hasNewChoices".into(),
                PublishedValue::Boolean(options.iter().any(ListedOption::has_new_choices)),
            ),
            (
                "needsNativeFormCategory".into(),
                PublishedValue::Boolean(false),
            ),
        ];
        category
    }
}

impl OptionRow {
    pub(super) fn is_checkbox(&self) -> bool {
        self.option_type == CHECKBOX
    }

    /// An option with fewer than two listed choices is not offered.
    pub fn list(&'static self, rules: &Rules) -> Option<ListedOption> {
        if !rules.shows_option(self) {
            return None;
        }
        let choices: Vec<_> = self
            .choices
            .iter()
            .filter_map(|row| {
                Some(ListedChoice {
                    row,
                    listing: rules.listing(self, row)?,
                    is_new: is_new(rules.sim, row),
                })
            })
            .collect();
        let selected = rules.selection.get(&self.id);
        let current = choices
            .iter()
            .position(|choice| Some(&choice.row.id) == selected);
        (choices.len() >= 2).then_some(ListedOption {
            row: self,
            choices,
            current,
        })
    }
}

impl ListedOption {
    fn has_new_choices(&self) -> bool {
        self.choices.iter().any(|choice| choice.is_new)
    }

    fn publish(&self) -> OptionRecord {
        let current = self.current.map_or(PublishedValue::Nil, |index| {
            PublishedValue::Number((index + 1) as f64)
        });
        let is_sound = self.choices.iter().any(|choice| choice.row.sound_kit != 0);
        OptionRecord {
            stored_order_key: self.row.order,
            fields: vec![
                ("id".into(), number(self.row.id)),
                ("name".into(), text(&self.row.name)),
                ("optionType".into(), number(self.row.option_type)),
                ("currentChoiceIndex".into(), current),
                (
                    "hasNewChoices".into(),
                    PublishedValue::Boolean(self.has_new_choices()),
                ),
                ("isSound".into(), PublishedValue::Boolean(is_sound)),
            ],
            choices: self.choices.iter().map(ListedChoice::publish).collect(),
        }
    }
}

impl ListedChoice {
    fn publish(&self) -> Choice {
        let locked_text = match self.listing {
            Listing::Locked(source) => text(source),
            Listing::Open | Listing::Ineligible => PublishedValue::Nil,
        };
        let is_locked = matches!(self.listing, Listing::Locked(_));
        Choice {
            fields: vec![
                ("id".into(), number(self.row.id)),
                ("name".into(), text(&self.row.name)),
                ("soundKit".into(), optional_id(self.row.sound_kit)),
                (
                    "ineligibleChoice".into(),
                    PublishedValue::Boolean(self.listing != Listing::Open),
                ),
                ("isNew".into(), PublishedValue::Boolean(self.is_new)),
                ("isLocked".into(), PublishedValue::Boolean(is_locked)),
                ("lockedText".into(), locked_text),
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
