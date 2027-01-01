/// Host-supplied data for the normal starting-zone choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartingZoneChoiceInput {
    pub zone_name: String,
    pub zone_image_atlas: Option<String>,
}

/// Host inputs for GetStartingZoneChoices. Defaults represent no supplied data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartingZoneChoicesInput {
    /// None means no matching normal-zone record was supplied.
    pub normal_choice: Option<StartingZoneChoiceInput>,
    /// Applied only when a normal-zone record exists; None means no signal.
    pub restricted_to_npe: Option<bool>,
}

/// Supplied candidate data and 32-bit draws for a character creation reset.
#[derive(Clone, Debug, Default)]
pub struct CreationResetInput {
    pub races: Vec<u8>,
    pub race_draw: u32,
    pub classes_by_race: std::collections::HashMap<u8, CreationResetClasses>,
    pub class_draw: u32,
}

/// The accepted default candidate, or the qualifying alternatives, for one race.
#[derive(Clone, Debug, Default)]
pub struct CreationResetClasses {
    pub accepted_default: Option<u8>,
    pub candidates: Vec<u8>,
}

pub const HUMAN_RACE_ID: u8 = 1;
pub const WARRIOR_CLASS_ID: u8 = 1;

impl CreationResetInput {
    pub(crate) fn offline_fixture() -> Self {
        Self {
            races: vec![HUMAN_RACE_ID],
            classes_by_race: std::collections::HashMap::from([(
                HUMAN_RACE_ID,
                CreationResetClasses {
                    accepted_default: Some(WARRIOR_CLASS_ID),
                    candidates: Vec::new(),
                },
            )]),
            ..Default::default()
        }
    }
}
pub mod classic_glue;

/// One racial ability row and its signed DB2 comparison key.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct CreationRacialAbility {
    pub order: i32,
    #[serde(flatten)]
    pub ability: crate::lua_api::state::AlliedRaceRacialAbility,
}

/// Host-supplied replacement for a race's base rows, split into primary and extra lists.
#[derive(Clone, Debug, Default)]
pub struct CreationRacialAbilities {
    pub primary: Vec<CreationRacialAbility>,
    pub extra: Vec<CreationRacialAbility>,
}

/// Host-supplied fields read by the Retail class eligibility tooltip.
#[derive(Clone, Debug)]
pub struct ClassRaceInput {
    pub race_id: i64,
    pub name: String,
    pub faction: String,
    pub is_allied: bool,
    pub is_neutral: bool,
}
