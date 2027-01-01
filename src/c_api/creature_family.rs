//! The `CreatureFamily` rows (enUS) of the client: names and icons of pet families.
//! See `docs/specs/unit-family-resistance-difficulty.md`.

use crate::lua_api::methods::{create_string, create_table, table_set};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::sync::LazyLock;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const ROWS: &str = include_str!("../../data/db2/retail-12.1.5.70688/CreatureFamily.tsv");
#[cfg(feature = "client-wowforever")]
const ROWS: &str = include_str!("../../data/db2/wowforever-1.60.1.70707/CreatureFamily.tsv");
/// INFERRED: Wrath has the names of Mists; its own rows are not in the tables of this project.
#[cfg(any(feature = "client-mists", feature = "client-wrath"))]
const ROWS: &str = include_str!("../../data/db2/mists-5.5.4.70268/CreatureFamily.tsv");
#[cfg(vanilla_client_api)]
const ROWS: &str = include_str!("../../data/db2/era-1.15.9.70003/CreatureFamily.tsv");

pub(crate) struct CreatureFamily {
    pub id: u32,
    pub name: &'static str,
    icon: Option<u32>,
}

static FAMILIES: LazyLock<Vec<CreatureFamily>> = LazyLock::new(|| {
    ROWS.lines()
        .skip(1)
        .map(|row| parse(row).expect("CreatureFamily row"))
        .collect()
});

fn parse(row: &'static str) -> Option<CreatureFamily> {
    let mut fields = row.split('\t');
    Some(CreatureFamily {
        id: fields.next()?.parse().ok()?,
        name: fields.next()?,
        icon: fields.next()?.parse().ok().filter(|icon| *icon != 0),
    })
}

pub(crate) fn by_id(id: u32) -> Option<&'static CreatureFamily> {
    FAMILIES.iter().find(|family| family.id == id)
}

pub(crate) fn family_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = create_table(state);
    for (index, family) in FAMILIES.iter().enumerate() {
        let id = Val::Num(f64::from(family.id));
        super::helpers::set_table_array(state, ids, index as i64 + 1, id);
    }
    state.push(ids);
    Ok(1)
}

pub(crate) fn family_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = f64::from_stack(state, 1)?;
    let Some(family) = by_id(id as u32) else {
        return Ok(0);
    };
    let info = create_table(state);
    state.push(info);
    let name = create_string(state, family.name);
    table_set(state, info, "id", Val::Num(f64::from(family.id)));
    table_set(state, info, "name", name);
    if let Some(icon) = family.icon {
        table_set(state, info, "iconFile", Val::Num(f64::from(icon)));
    }
    Ok(1)
}
