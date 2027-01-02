//! Random names of Retail, PTR and Forever from the client name table (clean-room answer 357).

use super::classic_glue::{EventArg, defer};
use crate::c_api::c_character_creation_naming::name_rejection;
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::methods::{borrow_state, create_string};
use rilua::{LuaResult, RustFn, vm::state::LuaState};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::LazyLock;

pub const MEMBERS: &[(&str, RustFn)] = &[
    ("GenerateRandomName", generate_random_name),
    #[cfg(not(feature = "client-retail"))]
    ("GenerateRandomSurname", generate_random_surname),
    ("RequestRandomName", request_random_name),
];

const NAME_LENGTH: RangeInclusive<usize> = 4..=10;
/// The client has no known limit. Without a valid name after this many tries the result is "".
const MAX_ATTEMPTS: usize = 1000;
const NAME_EDGE: char = '_';

#[cfg(not(feature = "client-wowforever"))]
const NAMES_JSON: &str =
    include_str!("../../../../../data/blizzard/db2/retail-12.1.5.70961/character-names.json");
#[cfg(feature = "client-wowforever")]
const NAMES_JSON: &str =
    include_str!("../../../../../data/blizzard/db2/wowforever-1.60.1.71139/character-names.json");

static NAMES: LazyLock<Names> =
    LazyLock::new(|| serde_json::from_str(NAMES_JSON).expect("invalid character name projection"));

/// Race ID to the names for male and female.
type NamesByRace = BTreeMap<i64, [Vec<String>; 2]>;
type Piece = [char; 3];

#[derive(Deserialize)]
struct Names {
    first: NamesByRace,
    /// INFERRED: the type 1 rows are the surname list, chosen by race and sex.
    /// INFERRED: PTR gives no surname, because its table has no such rows.
    surnames: NamesByRace,
}

fn selected_rows(state: &LuaState, names: &'static NamesByRace) -> LuaResult<&'static [String]> {
    let sim = borrow_state(state)?;
    let by_sex = names.get(&sim.character_create_selected_race_id);
    let rows = by_sex.and_then(|sexes| sexes.get(sim.character_create_selected_sex as usize));
    Ok(rows.map_or(&[], Vec::as_slice))
}

/// The client trains with all rows of the race and sex, also with the surnames.
fn training_pieces(state: &LuaState) -> LuaResult<Vec<Piece>> {
    let first = selected_rows(state, &NAMES.first)?;
    let surnames = selected_rows(state, &NAMES.surnames)?;
    let rows = first.iter().chain(surnames);
    Ok(rows.flat_map(|name| pieces(name)).collect())
}

/// INFERRED: the mark at the end of a name is the piece that ends a new name.
fn pieces(name: &str) -> Vec<Piece> {
    let marked = format!("{NAME_EDGE}{}{NAME_EDGE}", name.trim().to_lowercase());
    let letters: Vec<char> = marked.chars().collect();
    let windows = letters.windows(3);
    windows
        .map(|piece| [piece[0], piece[1], piece[2]])
        .collect()
}

fn random_name(state: &mut LuaState) -> LuaResult<String> {
    let pieces = training_pieces(state)?;
    if pieces.is_empty() {
        return Ok(String::new());
    }
    for _ in 0..MAX_ATTEMPTS {
        let name = join_random_pieces(state, &pieces)?;
        let is_valid = name_rejection(&*borrow_state(state)?, name.as_bytes()).is_none();
        if is_valid && NAME_LENGTH.contains(&name.chars().count()) {
            return Ok(name);
        }
    }
    Ok(String::new())
}

/// A frequent piece is in the list more than once, so it has more weight.
fn join_random_pieces(state: &mut LuaState, pieces: &[Piece]) -> LuaResult<String> {
    let mut letters = vec![NAME_EDGE];
    let mut next = random_piece(state, pieces, |piece| piece[0] == NAME_EDGE)?;
    while let Some([_, middle, last]) = next {
        letters.push(middle);
        if last == NAME_EDGE || letters.len() > *NAME_LENGTH.end() + 1 {
            break;
        }
        next = random_piece(state, pieces, |piece| piece[..2] == [middle, last])?;
    }
    let mut letters = letters.into_iter().skip(1);
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    Ok(first.chain(letters).collect())
}

fn random_piece(
    state: &mut LuaState,
    pieces: &[Piece],
    matches: impl Fn(&Piece) -> bool,
) -> LuaResult<Option<Piece>> {
    let found: Vec<Piece> = pieces
        .iter()
        .copied()
        .filter(|piece| matches(piece))
        .collect();
    let index = random_index(state, found.len())?;
    Ok(index.map(|index| found[index]))
}

/// One whole row, not a joined name.
fn random_surname(state: &mut LuaState) -> LuaResult<String> {
    let rows = selected_rows(state, &NAMES.surnames)?;
    let index = random_index(state, rows.len())?;
    Ok(index.map_or_else(String::new, |index| rows[index].clone()))
}

fn generate_random_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = random_name(state)?;
    let name = create_string(state, &name);
    state.push(name);
    Ok(1)
}

#[cfg(not(feature = "client-retail"))]
fn generate_random_surname(state: &mut LuaState) -> LuaResult<u32> {
    let surname = random_surname(state)?;
    let surname = create_string(state, &surname);
    state.push(surname);
    Ok(1)
}

/// The answer of the server comes later as an event. Only Retail sends no surname.
fn request_random_name(state: &mut LuaState) -> LuaResult<u32> {
    let mut result = vec![EventArg::Bool(true), EventArg::Text(random_name(state)?)];
    if cfg!(not(feature = "client-retail")) {
        let has_surnames = borrow_state(state)?.player.regional_unique_names_enabled;
        let surname = if has_surnames {
            random_surname(state)?
        } else {
            String::new()
        };
        result.push(EventArg::Text(surname));
    }
    defer(state, "RANDOM_CHARACTER_NAME_RESULT", result)?;
    Ok(0)
}
