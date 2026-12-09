//! Race text and ordered racial abilities for the Glue creation catalog.

use std::collections::HashMap;
use std::sync::OnceLock;

use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};
use serde::Deserialize;

use crate::c_api::c_allied_races::build_sequence;
use crate::lua_api::methods::{borrow_state, create_string, create_table_with_fields};
use crate::lua_bridge::FromStack;

use super::is_female_creation_sex;

use super::{CreationRacialAbilities, CreationRacialAbility};

#[derive(Deserialize)]
struct RaceCatalog {
    races: HashMap<i64, RaceText>,
    abilities: HashMap<i64, Vec<CreationRacialAbility>>,
}

#[derive(Deserialize)]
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

pub(super) fn publish_race_text(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
    let female = is_female_creation_sex(borrow_state(state)?.character_create_selected_sex);
    let Some(row) = catalog().races.get(&race_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let name = if female && !row.female_name.is_empty() {
        &row.female_name
    } else {
        &row.name
    };
    let name = create_string(state, name);
    let file_name = create_string(state, &row.file_name);
    let lore = create_string(state, &row.lore_description);
    state.push(name);
    state.push(file_name);
    state.push(lore);
    Ok(3)
}

pub(super) fn publish_racial_traits(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = i64::from_stack(state, 1)?;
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
    let rows = build_sequence(state, &abilities, publish_racial_trait);
    state.push(rows);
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
