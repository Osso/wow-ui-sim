//! Glue customization projection from the pinned DB2 exports of the client.

use super::rules::{Character, Listing, Rules, is_new};
use super::{Category, Choice, Icon, OptionRecord, PublishedValue};
use crate::lua_api::SimState;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const UNDRESS_MODEL: u32 = 1;
const SUBCATEGORY: u32 = 2;
const CHECKBOX: u32 = 1;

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
    requirements: BTreeMap<u32, RequirementRow>,
}

/// A `ChrCustomizationReq` row. The generator leaves out fields without a condition.
#[derive(Deserialize)]
pub(super) struct RequirementRow {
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
    /// Option ID and the choices of it that satisfy the requirement.
    #[serde(default)]
    pub choices: Vec<(u32, Vec<u32>)>,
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
pub(super) struct OptionRow {
    category: u32,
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
pub(super) struct ChoiceRow {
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
pub(super) enum Novelty {
    Patch,
    Unlock,
}

pub(super) fn requirement(id: u32) -> Option<&'static RequirementRow> {
    CATALOG.requirements.get(&id)
}

pub(super) fn options_of(character: Character) -> &'static [OptionRow] {
    let wanted = (character.race, character.sex);
    let model = CATALOG.models.iter().find(|row| (row.0, row.1) == wanted);
    let options = model.and_then(|(_, _, model)| CATALOG.options.get(model));
    options.map_or(&[], Vec::as_slice)
}

/// The option of the character's model and its choice.
pub(super) fn find(
    character: Character,
    (option, choice): (u32, u32),
) -> Option<(&'static OptionRow, &'static ChoiceRow)> {
    let mut options = options_of(character).iter();
    let option = options.find(|row| row.id == option)?;
    let choice = option.choices.iter().find(|row| row.id == choice)?;
    Some((option, choice))
}

/// Whether the choice `saved` directly requires choices of the option of `new`, but not `new`.
pub(super) fn requires_other_choice(
    character: Character,
    saved: (u32, u32),
    new: (u32, u32),
) -> bool {
    let row = find(character, saved).and_then(|(_, choice)| requirement(choice.req));
    let mut required = row.into_iter().flat_map(|row| &row.choices);
    required.any(|(option, choices)| *option == new.0 && !choices.contains(&new.1))
}

/// The option and choice IDs of all models that count as new.
pub(super) fn new_choices(sim: &SimState) -> Vec<(i32, i32)> {
    let options = CATALOG.options.values().flatten();
    let choices = options.flat_map(|option| option.choices.iter().map(move |row| (option, row)));
    choices
        .filter(|(_, choice)| is_new(sim, choice))
        .map(|(option, choice)| (option.id as i32, choice.id as i32))
        .collect()
}

struct ListedChoice {
    row: &'static ChoiceRow,
    listing: Listing,
    is_new: bool,
}

struct ListedOption {
    row: &'static OptionRow,
    choices: Vec<ListedChoice>,
    current: Option<usize>,
}

pub(super) fn categories(rules: &Rules) -> Vec<Category> {
    let mut by_category = BTreeMap::<_, Vec<_>>::new();
    for option in options_of(rules.character) {
        if let Some(listed) = option.list(rules) {
            by_category.entry(option.category).or_default().push(listed);
        }
    }
    CATALOG
        .categories
        .iter()
        .filter_map(|row| Some(row.publish(by_category.remove(&row.id)?)))
        .collect()
}

impl CategoryRow {
    fn publish(&self, options: Vec<ListedOption>) -> Category {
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
    fn list(&'static self, rules: &Rules) -> Option<ListedOption> {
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
