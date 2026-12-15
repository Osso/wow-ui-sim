//! Race text and ordered racial abilities for the Glue creation catalog.

use std::collections::HashMap;
use std::sync::OnceLock;

use rilua::{LuaResult, Val, vm::state::LuaState};
use serde::Deserialize;

use crate::c_api::c_allied_races::build_sequence;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_fields, table_set_num,
};
use crate::lua_bridge::FromStack;

use super::{CreationRacialAbilities, CreationRacialAbility, is_female_creation_sex};

#[derive(Deserialize)]
struct RaceCatalog {
    races: HashMap<i64, RaceText>,
    abilities: HashMap<i64, Vec<CreationRacialAbility>>,
}

#[derive(Deserialize)]
struct RaceInputs {
    rows: Vec<RaceInputRow>,
    faction_groups: Vec<FactionGroupRow>,
}

#[derive(Deserialize)]
struct RaceInputRow {
    id: i64,
    ui_display_order: i64,
    faction_mask: Option<i64>,
}

#[derive(Deserialize)]
struct FactionGroupRow {
    mask_id: i64,
    internal_name: String,
    name: String,
}

#[derive(Deserialize, Default)]
struct RaceText {
    name: String,
    female_name: String,
    file_name: String,
    lore_description: String,
}

fn catalog() -> &'static RaceCatalog {
    static CATALOG: OnceLock<RaceCatalog> = OnceLock::new();
    #[cfg(feature = "client-retail")]
    const DATA: &str =
        include_str!("../../../data/character-creation/retail-12.1.5.70688-races.json");
    #[cfg(feature = "client-wowforever")]
    const DATA: &str =
        include_str!("../../../data/character-creation/wowforever-1.60.1.70707-races.json");
    CATALOG
        .get_or_init(|| serde_json::from_str(DATA).expect("valid character creation race catalog"))
}

fn race_inputs() -> &'static RaceInputs {
    static INPUTS: OnceLock<RaceInputs> = OnceLock::new();
    #[cfg(feature = "client-retail")]
    const DATA: &str =
        include_str!("../../../data/character-creation/retail-12.1.5.70688-race-inputs.json");
    #[cfg(feature = "client-wowforever")]
    const DATA: &str =
        include_str!("../../../data/character-creation/wowforever-1.60.1.70707-race-inputs.json");
    INPUTS.get_or_init(|| serde_json::from_str(DATA).expect("valid character creation race inputs"))
}

// VERIFIED (Q13a, pinned ChrRaces UiDisplayOrder column): publish the
// column when non-zero, else int8(raceID) sign-extended.
fn ui_display_order(race_id: i64) -> Option<f64> {
    let row = race_inputs().rows.iter().find(|row| row.id == race_id)?;
    let value = if row.ui_display_order != 0 {
        row.ui_display_order
    } else {
        i64::from(race_id as i8)
    };
    Some(value as f64)
}

fn race_input_row(race_id: i64) -> Option<&'static RaceInputRow> {
    race_inputs().rows.iter().find(|row| row.id == race_id)
}

// VERIFIED mechanism (Q14, Retail helper): MaskID is a bit index; a
// FactionGroup row matches when (1<<MaskID)&mask != 0. The Player row
// (MaskID 0) is skipped on the general path and matches only when
// mask == 1 exactly, returning ("", "Player"). INFERRED column roles:
// ChrRaces.FactionID keys FactionTemplate, whose FactionGroup column
// is the mask; the return pair is (FactionGroup.Name,
// FactionGroup.InternalName). Under the pinned CSVs at most one
// non-Player row matches each mask, so order cannot flip the result.
fn faction_pair(race_id: i64) -> Option<(&'static str, &'static str)> {
    let mask = race_input_row(race_id)?.faction_mask?;
    let groups = &race_inputs().faction_groups;
    if mask == 1 {
        let player = groups.iter().find(|group| group.mask_id == 0)?;
        return Some((player.name.as_str(), player.internal_name.as_str()));
    }
    let matched = groups
        .iter()
        .find(|group| group.mask_id != 0 && (1i64 << group.mask_id) & mask != 0)?;
    Some((matched.name.as_str(), matched.internal_name.as_str()))
}

pub(super) fn publish_race_text(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    let female = is_female_creation_sex(borrow_state(state)?.character_create_selected_sex);
    let Some(row) = catalog().races.get(&race_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let name = create_string(state, display_name(row, female));
    let file_name = create_string(state, &row.file_name);
    let lore = create_string(state, &row.lore_description);
    state.push(name);
    state.push(file_name);
    state.push(lore);
    Ok(3)
}

fn display_name(row: &RaceText, female: bool) -> &str {
    if female && !row.female_name.is_empty() {
        &row.female_name
    } else {
        &row.name
    }
}

pub(super) fn publish_racial_traits(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    let abilities = abilities_for(state, race_id)?;
    let rows = build_sequence(state, &abilities, publish_racial_trait);
    state.push(rows);
    Ok(1)
}

fn abilities_for(
    state: &mut LuaState,
    race_id: i64,
) -> LuaResult<Vec<crate::lua_api::state::AlliedRaceRacialAbility>> {
    let supplied = borrow_state(state)?
        .character_create_racial_abilities
        .get(&race_id)
        .cloned();
    let lists = supplied.unwrap_or_else(|| CreationRacialAbilities {
        primary: catalog()
            .abilities
            .get(&race_id)
            .cloned()
            .unwrap_or_default(),
        extra: Vec::new(),
    });
    let abilities = merge_abilities(lists);
    if abilities.iter().any(|row| i32::try_from(row.icon).is_err()) {
        return Err(rilua::runtime_error(
            "character creation racial trait icon must be a signed 32-bit number",
        ));
    }
    Ok(abilities)
}

/// Offline roster fields preserved from the former temporary Lua rows
/// (INFERRED simulator scenario, not a native availability claim).
/// Name, file name, lore and abilities come from the profile JSON catalog.
struct RaceRosterRow {
    race_id: i64,
    neutral: bool,
    allied: bool,
    atlas: &'static str,
}

const ROSTER: &[RaceRosterRow] = &[
    RaceRosterRow {
        race_id: 1,
        neutral: false,
        allied: false,
        atlas: "charactercreate-humans",
    },
    RaceRosterRow {
        race_id: 2,
        neutral: false,
        allied: false,
        atlas: "charactercreate-orcs",
    },
    RaceRosterRow {
        race_id: 3,
        neutral: false,
        allied: false,
        atlas: "charactercreate-dwarves",
    },
    RaceRosterRow {
        race_id: 4,
        neutral: false,
        allied: false,
        atlas: "charactercreate-nightelves",
    },
    RaceRosterRow {
        race_id: 5,
        neutral: false,
        allied: false,
        atlas: "charactercreate-undead",
    },
    RaceRosterRow {
        race_id: 6,
        neutral: false,
        allied: false,
        atlas: "charactercreate-tauren",
    },
    RaceRosterRow {
        race_id: 7,
        neutral: false,
        allied: false,
        atlas: "charactercreate-gnomes",
    },
    RaceRosterRow {
        race_id: 8,
        neutral: false,
        allied: false,
        atlas: "charactercreate-trolls",
    },
    RaceRosterRow {
        race_id: 9,
        neutral: false,
        allied: false,
        atlas: "charactercreate-goblins",
    },
    RaceRosterRow {
        race_id: 10,
        neutral: false,
        allied: false,
        atlas: "charactercreate-bloodelf",
    },
    RaceRosterRow {
        race_id: 11,
        neutral: false,
        allied: false,
        atlas: "charactercreate-draenei",
    },
    RaceRosterRow {
        race_id: 22,
        neutral: false,
        allied: false,
        atlas: "charactercreate-worgen",
    },
    RaceRosterRow {
        race_id: 24,
        neutral: true,
        allied: false,
        atlas: "charactercreate-pandaren",
    },
    RaceRosterRow {
        race_id: 27,
        neutral: false,
        allied: true,
        atlas: "charactercreate-nightborne",
    },
    RaceRosterRow {
        race_id: 28,
        neutral: false,
        allied: true,
        atlas: "charactercreate-highmountain",
    },
    RaceRosterRow {
        race_id: 29,
        neutral: false,
        allied: true,
        atlas: "charactercreate-voidelf",
    },
    RaceRosterRow {
        race_id: 30,
        neutral: false,
        allied: true,
        atlas: "charactercreate-lightforged",
    },
    RaceRosterRow {
        race_id: 31,
        neutral: false,
        allied: true,
        atlas: "charactercreate-zandalari",
    },
    RaceRosterRow {
        race_id: 32,
        neutral: false,
        allied: true,
        atlas: "charactercreate-kultiran",
    },
    RaceRosterRow {
        race_id: 34,
        neutral: false,
        allied: true,
        atlas: "charactercreate-darkirondwarf",
    },
    RaceRosterRow {
        race_id: 35,
        neutral: false,
        allied: true,
        atlas: "charactercreate-vulpera",
    },
    RaceRosterRow {
        race_id: 36,
        neutral: false,
        allied: true,
        atlas: "charactercreate-maghar",
    },
    RaceRosterRow {
        race_id: 37,
        neutral: false,
        allied: true,
        atlas: "charactercreate-mechagnome",
    },
    RaceRosterRow {
        race_id: 52,
        neutral: true,
        allied: false,
        atlas: "charactercreate-dracthyr",
    },
];

fn roster_row(race_id: i64) -> Option<&'static RaceRosterRow> {
    ROSTER.iter().find(|row| row.race_id == race_id)
}

fn selected_female(state: &mut LuaState) -> LuaResult<bool> {
    Ok(is_female_creation_sex(
        borrow_state(state)?.character_create_selected_sex,
    ))
}

fn disabled_reason_default() -> f64 {
    // VERIFIED (70688/70707): computed default before creation gates;
    // meanings UNKNOWN. Our offline roster runs no gates.
    #[cfg(feature = "client-wowforever")]
    return 9.0;
    #[cfg(not(feature = "client-wowforever"))]
    8.0
}

fn race_text_fields(
    state: &mut LuaState,
    roster: &RaceRosterRow,
    female: bool,
) -> Vec<(&'static str, Val)> {
    let empty = RaceText::default();
    let text = catalog().races.get(&roster.race_id).unwrap_or(&empty);
    vec![
        ("raceID", Val::Num(roster.race_id as f64)),
        ("name", create_string(state, display_name(text, female))),
        ("fileName", create_string(state, &text.file_name)),
        (
            "loreDescription",
            create_string(state, &text.lore_description),
        ),
        ("alternateFormRaceData", Val::Nil),
        ("isAlliedRace", Val::Bool(roster.allied)),
        ("isNeutralRace", Val::Bool(roster.neutral)),
        // VERIFIED (Q15): server-sent availability array is empty
        // offline, so the offline native value is false for all rows.
        ("hasHeritageArmor", Val::Bool(false)),
    ]
}

fn race_row_fields(
    state: &mut LuaState,
    roster: &RaceRosterRow,
    female: bool,
    abilities: &[crate::lua_api::state::AlliedRaceRacialAbility],
) -> Vec<(&'static str, Val)> {
    let mut fields = race_text_fields(state, roster, female);
    fields.extend([
        ("enabled", Val::Bool(true)),
        ("disabledReason", Val::Num(disabled_reason_default())),
    ]);
    if let Some(order) = ui_display_order(roster.race_id) {
        fields.push(("uiDisplayOrder", Val::Num(order)));
    }
    // VERIFIED (Q14): row faction fields come from the same computed
    // pair as GetFactionForRace; no separate roster literal. Races
    // with no mask match omit both fields (never an invented value).
    if let Some((name, internal)) = faction_pair(roster.race_id) {
        fields.push(("factionName", create_string(state, name)));
        fields.push(("factionInternalName", create_string(state, internal)));
    }
    fields.extend([
        // `startingLevel` is UNKNOWN: no sourced column in the profile
        // exports, and base a05aed0517 did not publish the field. Omitted
        // here to match base; see the lane spec. Do not invent a value.
        (
            "racialAbilities",
            build_sequence(state, abilities, publish_racial_trait),
        ),
        ("createScreenIconAtlas", create_string(state, roster.atlas)),
    ]);
    fields
}

fn publish_race_row(
    state: &mut LuaState,
    roster: &RaceRosterRow,
    female: bool,
    abilities: &[crate::lua_api::state::AlliedRaceRacialAbility],
) -> Val {
    let fields = race_row_fields(state, roster, female, abilities);
    create_table_with_fields(state, &fields)
}

pub(super) fn publish_available_races(state: &mut LuaState) -> LuaResult<u32> {
    let female = selected_female(state)?;
    let list = create_table(state);
    let Val::Table(list_ref) = list else {
        unreachable!()
    };
    for (index, roster) in ROSTER.iter().enumerate() {
        let abilities = abilities_for(state, roster.race_id)?;
        let row = publish_race_row(state, roster, female, &abilities);
        table_set_num(state, list_ref, (index + 1) as f64, row);
    }
    state.push(list);
    Ok(1)
}

// VERIFIED (Q2, 70688/70707): `GetRaceDataByID` does not apply the
// selectable-list eligibility filter, so every catalog race resolves.
// Roster races publish the full modelled row; other catalog races keep
// the sparse fallback shape base a05aed0517 published for them
// (`find_race` in character_create_defaults.rs:103-115): raceID, name,
// fileName, loreDescription and racialAbilities only. Unknown IDs keep
// the verified exactly-one-nil miss.
pub(super) fn publish_race_data_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    let female = selected_female(state)?;
    let abilities = abilities_for(state, race_id)?;
    let row = match roster_row(race_id) {
        Some(roster) => publish_race_row(state, roster, female, &abilities),
        None => match catalog_race_row(state, race_id, female, &abilities) {
            Some(row) => row,
            None => Val::Nil,
        },
    };
    state.push(row);
    Ok(1)
}

fn catalog_race_row(
    state: &mut LuaState,
    race_id: i64,
    female: bool,
    abilities: &[crate::lua_api::state::AlliedRaceRacialAbility],
) -> Option<Val> {
    let text = catalog().races.get(&race_id)?;
    let mut fields = vec![
        ("raceID", Val::Num(race_id as f64)),
        ("name", create_string(state, display_name(text, female))),
        ("fileName", create_string(state, &text.file_name)),
        (
            "loreDescription",
            create_string(state, &text.lore_description),
        ),
    ];
    // VERIFIED (Q13a): uiDisplayOrder is always published from the
    // pinned ChrRaces order column (int8 fallback only when zero).
    // VERIFIED (Q15): the availability array is server-sent and empty
    // offline, so hasHeritageArmor=false for every row.
    if let Some(order) = ui_display_order(race_id) {
        fields.push(("uiDisplayOrder", Val::Num(order)));
    }
    fields.push(("hasHeritageArmor", Val::Bool(false)));
    fields.push((
        "racialAbilities",
        build_sequence(state, abilities, publish_racial_trait),
    ));
    Some(create_table_with_fields(state, &fields))
}

pub(super) fn publish_faction_for_race(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    // VERIFIED (Q11/Q14): success returns exactly 2 values
    // (FactionGroup.Name, FactionGroup.InternalName); unknown race,
    // missing FactionTemplate row, or no FactionGroup match returns
    // ZERO values. No roster check and no 'Alliance' fallback.
    let Some((name, internal)) = faction_pair(race_id) else {
        return Ok(0);
    };
    let display = create_string(state, name);
    let tag = create_string(state, internal);
    state.push(display);
    state.push(tag);
    Ok(2)
}

pub(super) fn publish_name_for_race(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    let female = selected_female(state)?;
    // VERIFIED (70688/70707): returns (raceName, clientFileString),
    // sex-sensitive; a miss routes to the error helper (effect UNKNOWN),
    // modelled here as zero returns.
    // Full catalog, like `GetRaceDataByID` (Q2): base a05aed0517
    // resolved names through the same `find_race` catalog fallback.
    let Some(text) = catalog().races.get(&race_id) else {
        return Ok(0);
    };
    let name = create_string(state, display_name(text, female));
    let file = create_string(state, &text.file_name);
    state.push(name);
    state.push(file);
    Ok(2)
}

pub(super) fn publish_race_id_from_name(state: &mut LuaState) -> LuaResult<u32> {
    let wanted = String::from_stack(state, 1)?;
    // VERIFIED (Q12/Q5, 70688/70707): first match in DB2 cursor order
    // wins over one string column, ASCII case-insensitive; a miss
    // returns exactly one numeric 0. Cursor order itself is UNKNOWN,
    // so iteration uses the pinned DB2 export row order (the evidenced
    // repo order). Duplicate file strings (e.g. Skyborne 95/96) have
    // an UNKNOWN native winner; no tie-break is asserted. Iteration
    // follows race_inputs() row order, which preserves export order.
    let found = race_inputs().rows.iter().find(|row| {
        catalog()
            .races
            .get(&row.id)
            .is_some_and(|race| race.file_name.eq_ignore_ascii_case(&wanted))
    });
    state.push(Val::Num(found.map_or(0.0, |row| row.id as f64)));
    Ok(1)
}

fn merge_abilities(
    mut lists: CreationRacialAbilities,
) -> Vec<crate::lua_api::state::AlliedRaceRacialAbility> {
    // Native ordering within one list on equal keys is unknown.
    lists.primary.sort_unstable_by_key(|row| row.order);
    lists.extra.sort_unstable_by_key(|row| row.order);
    let mut primary = lists.primary.into_iter().peekable();
    let mut extra = lists.extra.into_iter().peekable();
    let mut abilities = Vec::with_capacity(primary.len() + extra.len());
    while let (Some(p), Some(e)) = (primary.peek(), extra.peek()) {
        let next = if p.order < e.order {
            primary.next()
        } else {
            extra.next()
        };
        abilities.push(next.unwrap().ability);
    }
    abilities.extend(primary.chain(extra).map(|row| row.ability));
    abilities
}

fn publish_racial_trait(
    state: &mut LuaState,
    ability: &crate::lua_api::state::AlliedRaceRacialAbility,
) -> Val {
    let name = create_string(state, &ability.name);
    let description = create_string(state, &ability.description);
    let icon = if ability.icon == 0 {
        Val::Nil
    } else {
        Val::Num(f64::from(ability.icon as i32))
    };
    create_table_with_fields(
        state,
        &[("name", name), ("description", description), ("icon", icon)],
    )
}
