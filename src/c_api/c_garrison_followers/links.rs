//! Chat links of followers and their abilities.
//!
//! INFERRED from the original tooltip, which splits them: ID, quality, level, item level, four
//! abilities, four traits, one specialization; an owned follower and a catalogue follower alike.

use super::abilities::is_trait;
use super::identity::{id_argument, owned, row};
use super::model::{FollowerRow, ability};
use crate::c_api::garrison_values::push_optional_text;
use crate::c_api::item_quality_color::quality_record;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const LINKED_ABILITIES: usize = 4;
/// INFERRED: the colour of ability links, which is the one of spell links.
const ABILITY_COLOR: u32 = 0xff71_d5ff;
struct Linked<'a> {
    of: FollowerRow,
    name: String,
    quality: u32,
    level: u32,
    item_level: u32,
    abilities: &'a [u32],
}

impl Linked<'_> {
    fn text(&self, state: &mut LuaState) -> String {
        let (traits, abilities): (Vec<u32>, Vec<u32>) = self
            .abilities
            .iter()
            .partition(|id| ability(**id).is_some_and(is_trait));
        let mut parts = vec![self.of.id, self.quality, self.level, self.item_level];
        parts.extend(four(&abilities));
        parts.extend(four(&traits));
        parts.push(0);
        let parts: Vec<String> = parts.iter().map(u32::to_string).collect();
        // INFERRED: a follower quality has the colour of the item quality with its number.
        let (color, _) = quality_record(state, self.quality as i32);
        link(
            color,
            &format!("garrfollower:{}", parts.join(":")),
            &self.name,
        )
    }
}

fn four(ids: &[u32]) -> impl Iterator<Item = u32> {
    let padding = std::iter::repeat(0);
    ids.iter().copied().chain(padding).take(LINKED_ABILITIES)
}

fn link(color: u32, target: &str, name: &str) -> String {
    format!("|c{color:08x}|H{target}|h[{name}]|h|r")
}

pub(super) fn follower_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some((of, follower)) = owned(state, id_argument(state, 1)?)? else {
        return Ok(0);
    };
    let linked = Linked {
        of,
        name: follower.name(of),
        quality: follower.quality,
        level: follower.level,
        item_level: follower.item_level(),
        abilities: &follower.abilities,
    };
    let text = linked.text(state);
    push_optional_text(state, Some(&text));
    Ok(1)
}

pub(super) fn follower_link_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(of) = row(state, id)? else {
        return Ok(0);
    };
    let linked = Linked {
        of,
        name: of.name().to_owned(),
        quality: of.row.quality,
        level: of.row.level,
        item_level: of.item_level(),
        abilities: &of.side.abilities,
    };
    let text = linked.text(state);
    push_optional_text(state, Some(&text));
    Ok(1)
}

pub(super) fn ability_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let text = ability(id).map(|row| {
        link(
            ABILITY_COLOR,
            &format!("garrfollowerability:{id}"),
            &row.name,
        )
    });
    push_optional_text(state, text.as_deref());
    Ok(1)
}
