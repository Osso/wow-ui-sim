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
    create_screen_icons: Vec<CreateScreenIconRow>,
}

/// One `ChrRacesCreateScreenIcon` row; the icons are UiTextureAtlasElement IDs.
#[derive(Deserialize)]
struct CreateScreenIconRow {
    race_id: i64,
    /// 0 male, 1 female, 3 both.
    sex: i64,
    icon: u32,
    icon_sd: u32,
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

/// `ChrRaces.Flags` bits that keep a race off the creation screen.
const NOT_OFFERED_FLAGS: i64 = 0x100_0201;

/// The races `GetAvailableRaces` lists: VERIFIED native filter on the `ChrRaces` rows.
fn offered_races() -> impl Iterator<Item = i64> {
    let rows = race_inputs().rows.iter();
    rows.filter(|row| row.flags & NOT_OFFERED_FLAGS == 0)
        .map(|row| row.id)
}

/// The race `SetSelectedRace` takes for `requested`.
/// INFERRED: an ID that is not offered selects the first race; native policy is UNKNOWN.
pub(super) fn selectable_race(requested: Val) -> Option<i64> {
    let is_requested = |id: &i64| requested == Val::Num(*id as f64);
    offered_races()
        .find(is_requested)
        .or_else(|| offered_races().next())
}

fn selected_female(state: &mut LuaState) -> LuaResult<bool> {
    Ok(is_female_creation_sex(
        borrow_state(state)?.character_create_selected_sex,
    ))
}

/// VERIFIED (retire-workarounds-95 answer): the atlas is column 3 of the row for the
/// race and sex, on Forever column 3 or 4 by a global byte; no row gives nil.
/// INFERRED: the byte is the account's SD setting, from the column name `RaceIconSD`.
fn create_screen_icon(
    state: &LuaState,
    race_id: i64,
    female: bool,
) -> LuaResult<Option<&'static str>> {
    let sd = cfg!(feature = "client-wowforever")
        && borrow_state(state)?.game_rules.account_has_sd_enabled;
    let sex = i64::from(female);
    let icon = race_inputs()
        .create_screen_icons
        .iter()
        .find(|row| row.race_id == race_id && (row.sex == sex || row.sex == 3))
        .map(|row| if sd { row.icon_sd } else { row.icon });
    Ok(icon.and_then(crate::atlas::get_atlas_name_by_element_id))
}

/// How the client shows one race and sex.
pub(crate) struct RaceIdentity {
    pub name: &'static str,
    pub file_name: &'static str,
    pub icon_atlas: Option<&'static str>,
}

pub(crate) fn race_identity(
    state: &LuaState,
    race_id: i64,
    female: bool,
) -> LuaResult<Option<RaceIdentity>> {
    let icon_atlas = create_screen_icon(state, race_id, female)?;
    let text = catalog().races.get(&race_id);
    Ok(text.map(|text| RaceIdentity {
        name: display_name(text, female),
        file_name: &text.file_name,
        icon_atlas,
    }))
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

pub(super) fn publish_available_races(state: &mut LuaState) -> LuaResult<u32> {
    let female = selected_female(state)?;
    let list = create_table(state);
    let Val::Table(list_ref) = list else {
        unreachable!()
    };
    for (index, race_id) in offered_races().enumerate() {
        let row = race_row(state, race_id, female)?;
        table_set_num(state, list_ref, (index + 1) as f64, row);
    }
    state.push(list);
    Ok(1)
}

// VERIFIED (Q2, 70688/70707): `GetRaceDataByID` does not apply the
// selectable-list eligibility filter, so every catalog race resolves.
// Unknown IDs keep the verified exactly-one-nil miss (Q26).
pub(super) fn publish_race_data_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    let female = selected_female(state)?;
    let row = race_row(state, race_id, female)?;
    state.push(row);
    Ok(1)
}

fn race_computed_fields(state: &mut LuaState, race_id: i64) -> Vec<(&'static str, Val)> {
    let mut fields = vec![
        ("isAlliedRace", Val::Bool(is_allied_race(race_id))),
        ("isNeutralRace", Val::Bool(is_neutral_race(race_id))),
        // VERIFIED (Q15): server-sent availability array is empty
        // offline, so the offline native value is false for all rows.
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

/// The row of one race, or nil for an unknown ID. `startingLevel` is not published:
/// the inputs JSON does not carry the column (see generator).
fn race_row(state: &mut LuaState, race_id: i64, female: bool) -> LuaResult<Val> {
    let Some(text) = catalog().races.get(&race_id) else {
        return Ok(Val::Nil);
    };
    let abilities = abilities_for(state, race_id)?;
    let icon = create_screen_icon(state, race_id, female)?;
    let icon = icon.map_or(Val::Nil, |name| create_string(state, name));
    let mut fields = vec![
        ("raceID", Val::Num(race_id as f64)),
        ("name", create_string(state, display_name(text, female))),
        ("fileName", create_string(state, &text.file_name)),
        (
            "loreDescription",
            create_string(state, &text.lore_description),
        ),
        ("createScreenIconAtlas", icon),
    ];
    fields.extend(race_computed_fields(state, race_id));
    fields.push((
        "racialAbilities",
        build_sequence(state, &abilities, publish_racial_trait),
    ));
    Ok(create_table_with_fields(state, &fields))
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

/// The other form of a race. INFERRED: the pairs.
#[cfg(modern_retail_api)]
fn alternate_form(race_id: i64) -> Option<i64> {
    match race_id {
        22 => Some(GILNEAN),
        52 => Some(75),
        70 => Some(76),
        _ => None,
    }
}

/// The human form of a Worgen.
#[cfg(modern_retail_api)]
const GILNEAN: i64 = 23;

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
        Some((race, sex)) => character_data_row(state, race, sex)?,
        None => Val::Nil,
    };
    state.push(row);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn character_data_row(state: &mut LuaState, race: i64, sex: i64) -> LuaResult<Val> {
    let female = is_female_creation_sex(sex);
    let Some(row) = form_row(state, race, female)? else {
        return Ok(Val::Nil);
    };
    state.push(row);
    table_set(state, row, "sex", Val::Num(sex as f64));
    if let Some(race) = alternate_form(race)
        && let Some(form) = form_row(state, race, female)?
    {
        table_set(state, form, "raceID", Val::Num(race as f64));
        table_set(state, row, "alternateFormRaceData", form);
    }
    state.top -= 1;
    Ok(row)
}

#[cfg(modern_retail_api)]
fn form_row(state: &mut LuaState, race: i64, female: bool) -> LuaResult<Option<Val>> {
    let Some(identity) = race_identity(state, race, female)? else {
        return Ok(None);
    };
    // The Gilnean has no icon row. INFERRED: it shows the icon of the Human.
    let icon = match race {
        GILNEAN => create_screen_icon(state, 1, female)?,
        _ => identity.icon_atlas,
    };
    let icon = icon.map_or(Val::Nil, |name| create_string(state, name));
    let fields = [
        ("name", create_string(state, identity.name)),
        ("fileName", create_string(state, identity.file_name)),
        ("createScreenIconAtlas", icon),
    ];
    Ok(Some(create_table_with_fields(state, &fields)))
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
