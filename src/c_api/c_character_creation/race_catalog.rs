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

#[cfg(modern_retail_api)]
use crate::lua_api::methods::table_set;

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
    flags: i64,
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
    #[cfg(feature = "client-ptr")]
    const DATA: &str = include_str!("../../../data/character-creation/ptr-12.1.7.70493-races.json");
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
    #[cfg(feature = "client-ptr")]
    const DATA: &str =
        include_str!("../../../data/character-creation/ptr-12.1.7.70493-race-inputs.json");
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

// VERIFIED (Q35 FINAL, both builds): isAlliedRace is ChrRaces.Flags
// bit 19 alone. A race with no input row is not allied.
fn is_allied_race(race_id: i64) -> bool {
    race_input_row(race_id).is_some_and(|row| (row.flags >> 19) & 1 != 0)
}

// VERIFIED (Q35 FINAL, both builds): isNeutralRace is
// ((mask&1)!=0 && (mask&6)==0) where mask is
// FactionTemplate[ChrRaces.FactionID].FactionGroup. No template row
// (FactionID 0 on Forever) means no mask; neutral is then false
// (miss -> 0). Never derived from roster literals.
fn is_neutral_race(race_id: i64) -> bool {
    let Some(mask) = race_input_row(race_id).and_then(|row| row.faction_mask) else {
        return false;
    };
    mask & 1 != 0 && mask & 6 == 0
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
    let row = race_input_row(race_id)?;
    let Some(mask) = row.faction_mask else {
        // VERIFIED (Q36, Forever template miss): FactionID has no
        // FactionTemplate row, so the handler publishes its two
        // initial empty strings ("",""). Push count UNKNOWN; modelled
        // as the two empty strings. Q26 zero-values governs the
        // unknown-race path above (no input row).
        return Some(("", ""));
    };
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
    atlas: &'static str,
}

const ROSTER: &[RaceRosterRow] = &[
    RaceRosterRow {
        race_id: 1,
        atlas: "charactercreate-humans",
    },
    RaceRosterRow {
        race_id: 2,
        atlas: "charactercreate-orcs",
    },
    RaceRosterRow {
        race_id: 3,
        atlas: "charactercreate-dwarves",
    },
    RaceRosterRow {
        race_id: 4,
        atlas: "charactercreate-nightelves",
    },
    RaceRosterRow {
        race_id: 5,
        atlas: "charactercreate-undead",
    },
    RaceRosterRow {
        race_id: 6,
        atlas: "charactercreate-tauren",
    },
    RaceRosterRow {
        race_id: 7,
        atlas: "charactercreate-gnomes",
    },
    RaceRosterRow {
        race_id: 8,
        atlas: "charactercreate-trolls",
    },
    RaceRosterRow {
        race_id: 9,
        atlas: "charactercreate-goblins",
    },
    RaceRosterRow {
        race_id: 10,
        atlas: "charactercreate-bloodelf",
    },
    RaceRosterRow {
        race_id: 11,
        atlas: "charactercreate-draenei",
    },
    RaceRosterRow {
        race_id: 22,
        atlas: "charactercreate-worgen",
    },
    RaceRosterRow {
        race_id: 24,
        atlas: "charactercreate-pandaren",
    },
    RaceRosterRow {
        race_id: 27,
        atlas: "charactercreate-nightborne",
    },
    RaceRosterRow {
        race_id: 28,
        atlas: "charactercreate-highmountain",
    },
    RaceRosterRow {
        race_id: 29,
        atlas: "charactercreate-voidelf",
    },
    RaceRosterRow {
        race_id: 30,
        atlas: "charactercreate-lightforged",
    },
    RaceRosterRow {
        race_id: 31,
        atlas: "charactercreate-zandalari",
    },
    RaceRosterRow {
        race_id: 32,
        atlas: "charactercreate-kultiran",
    },
    RaceRosterRow {
        race_id: 34,
        atlas: "charactercreate-darkirondwarf",
    },
    RaceRosterRow {
        race_id: 35,
        atlas: "charactercreate-vulpera",
    },
    RaceRosterRow {
        race_id: 36,
        atlas: "charactercreate-maghar",
    },
    RaceRosterRow {
        race_id: 37,
        atlas: "charactercreate-mechagnome",
    },
    RaceRosterRow {
        race_id: 52,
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
        ("isAlliedRace", Val::Bool(is_allied_race(roster.race_id))),
        ("isNeutralRace", Val::Bool(is_neutral_race(roster.race_id))),
        // VERIFIED (Q15): server-sent availability array is empty
        // offline, so the offline native value is false for all rows.
        ("hasHeritageArmor", Val::Bool(false)),
    ]
}

fn race_faction_fields(state: &mut LuaState, race_id: i64) -> Vec<(&'static str, Val)> {
    // VERIFIED (Q35 FINAL): row faction fields come from the same
    // selection as GetFactionForRace. No match omits both fields;
    // never an invented value or Alliance fallback.
    let Some((name, internal)) = faction_pair(race_id) else {
        return Vec::new();
    };
    vec![
        ("factionName", create_string(state, name)),
        ("factionInternalName", create_string(state, internal)),
    ]
}

fn race_tail_fields(
    state: &mut LuaState,
    race_id: i64,
    abilities: &[crate::lua_api::state::AlliedRaceRacialAbility],
) -> Vec<(&'static str, Val)> {
    let mut fields = race_faction_fields(state, race_id);
    // `startingLevel` source column exists in the pinned ChrRaces CSV
    // but is not projected into the inputs JSON (see generator); base
    // did not publish it, so it stays omitted. Do not invent a value.
    fields.push((
        "racialAbilities",
        build_sequence(state, abilities, publish_racial_trait),
    ));
    fields
}

// VERIFIED (Q35 FINAL, both builds): enabled defaults true and
// disabledReason defaults 8 on Retail / 9 on Forever (labels
// UNKNOWN). The offline roster runs no creation gates, so every row
// publishes the default number alongside enabled=true.
fn disabled_reason_default() -> f64 {
    #[cfg(feature = "client-wowforever")]
    return 9.0;
    #[cfg(not(feature = "client-wowforever"))]
    8.0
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
    fields.extend(race_tail_fields(state, roster.race_id, abilities));
    fields.push(("createScreenIconAtlas", create_string(state, roster.atlas)));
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
// Roster races publish the full modelled row; other catalog races
// publish text + the computed field map (Q35 FINAL) + racialAbilities,
// without the roster-only atlas. Unknown IDs keep the verified
// exactly-one-nil miss (Q26).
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

fn catalog_computed_fields(state: &mut LuaState, race_id: i64) -> Vec<(&'static str, Val)> {
    // VERIFIED (Q35 FINAL): catalog rows carry the same computed
    // field map as roster rows (bit19 allied, mask neutral, offline
    // heritage=false, enabled=true with the profile default
    // disabledReason, faction strings from the selection).
    let mut fields = vec![
        ("isAlliedRace", Val::Bool(is_allied_race(race_id))),
        ("isNeutralRace", Val::Bool(is_neutral_race(race_id))),
        ("hasHeritageArmor", Val::Bool(false)),
        ("enabled", Val::Bool(true)),
        ("disabledReason", Val::Num(disabled_reason_default())),
    ];
    if let Some(order) = ui_display_order(race_id) {
        fields.push(("uiDisplayOrder", Val::Num(order)));
    }
    fields.extend(race_faction_fields(state, race_id));
    fields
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
    fields.extend(catalog_computed_fields(state, race_id));
    fields.push((
        "racialAbilities",
        build_sequence(state, abilities, publish_racial_trait),
    ));
    Some(create_table_with_fields(state, &fields))
}

pub(super) fn publish_faction_for_race(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    // VERIFIED (Q11/Q14): success returns exactly 2 values
    // (FactionGroup.Name, FactionGroup.InternalName). Q26: an unknown
    // race returns ZERO values. Q36 (template miss): the handler
    // publishes its two initial empty strings (push count UNKNOWN),
    // modelled here as exactly those two; no 'Alliance' fallback.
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
    // VERIFIED (Q26, both builds): returns (raceName, clientFileString)
    // on a hit, ZERO values on a miss.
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
    let found = race_id_of_file_name(&wanted);
    state.push(Val::Num(found.map_or(0.0, |id| id as f64)));
    Ok(1)
}

pub(crate) fn race_id_of_file_name(wanted: &str) -> Option<i64> {
    let found = race_inputs().rows.iter().find(|row| {
        catalog()
            .races
            .get(&row.id)
            .is_some_and(|race| race.file_name.eq_ignore_ascii_case(wanted))
    });
    found.map(|row| row.id)
}

/// The other form of a race: its catalog row, and the roster race that lends the icon.
/// INFERRED: the pairs, and the icon of the visage.
#[cfg(modern_retail_api)]
fn alternate_form(race_id: i64) -> Option<(i64, i64)> {
    match race_id {
        22 => Some((23, 1)),
        52 => Some((75, 52)),
        70 => Some((76, 52)),
        _ => None,
    }
}

/// The five race fields of the player. VERIFIED (clean-room answer 508): `name` is the name of
/// the race, not of the character.
#[cfg(modern_retail_api)]
pub(crate) fn publish_player_character_data(state: &mut LuaState) -> LuaResult<u32> {
    let player = {
        let sim = borrow_state(state)?;
        let race = crate::lua_api::game_data::RACE_DATA.get(sim.player.race_index);
        let race = race.and_then(|race| race_id_of_file_name(race.1));
        race.filter(|_| sim.player.present)
            .map(|race| (race, i64::from(sim.player.sex) - 2))
    };
    let row = match player {
        Some((race, sex)) => character_data_row(state, race, sex),
        None => Val::Nil,
    };
    state.push(row);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn character_data_row(state: &mut LuaState, race: i64, sex: i64) -> Val {
    let female = is_female_creation_sex(sex);
    let Some(row) = form_row(state, race, race, female) else {
        return Val::Nil;
    };
    state.push(row);
    let form = alternate_form(race);
    let form = form.and_then(|(race, icon)| form_row(state, race, icon, female));
    table_set(
        state,
        row,
        "alternateFormRaceData",
        form.unwrap_or(Val::Nil),
    );
    table_set(state, row, "sex", Val::Num(sex as f64));
    state.top -= 1;
    row
}

#[cfg(modern_retail_api)]
fn form_row(state: &mut LuaState, race: i64, icon_race: i64, female: bool) -> Option<Val> {
    let text = catalog().races.get(&race)?;
    let atlas = roster_row(icon_race).map_or("", |row| row.atlas);
    let fields = [
        ("raceID", Val::Num(race as f64)),
        ("name", create_string(state, display_name(text, female))),
        ("fileName", create_string(state, &text.file_name)),
        ("createScreenIconAtlas", create_string(state, atlas)),
    ];
    Some(create_table_with_fields(state, &fields))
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
