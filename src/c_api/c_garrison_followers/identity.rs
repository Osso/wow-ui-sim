//! How Lua names a follower: a `GarrFollower` ID, or the ID text of an owned follower.

use super::model::{FollowerRow, OwnedFollower};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// No follower has this ID; the client reads an invalid ID text as zero (answer 523-A).
pub(in crate::c_api) const NO_FOLLOWER: u64 = 0;
const ID_DIGITS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::c_api) enum FollowerKey {
    Row(u32),
    Owned(u64),
}

impl FromStack for FollowerKey {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        if matches!(stack_val(state, index), Val::Num(_)) {
            return u32::from_stack(state, index).map(Self::Row);
        }
        String::from_stack(state, index).map(|text| Self::Owned(read_id_text(&text)))
    }
}

/// VERIFIED (answer 523-A): `0x` and 16 upper-case digits; the reader takes either case.
pub(in crate::c_api) fn id_text(id: u64) -> String {
    format!("0x{id:016X}")
}

pub(in crate::c_api) fn read_id_text(text: &str) -> u64 {
    let digits = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"));
    digits
        .filter(|digits| digits.len() == ID_DIGITS)
        .filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))
        .and_then(|digits| u64::from_str_radix(digits, ID_DIGITS as u32).ok())
        .unwrap_or(NO_FOLLOWER)
}

/// A follower that an argument names.
#[derive(Clone)]
pub(in crate::c_api) enum Selected {
    Row(FollowerRow),
    Owned(FollowerRow, OwnedFollower),
}

impl Selected {
    pub fn row(&self) -> FollowerRow {
        let (Self::Row(row) | Self::Owned(row, _)) = self;
        *row
    }

    pub fn abilities(&self) -> &[u32] {
        match self {
            Self::Row(of) => &of.side.abilities,
            Self::Owned(_, follower) => &follower.abilities,
        }
    }
}

pub(in crate::c_api) fn player_is_horde(state: &LuaState) -> LuaResult<bool> {
    let race = borrow_state(state)?.player.race_index;
    Ok(crate::lua_api::game_data::is_horde_race(race))
}

pub(in crate::c_api) fn row(state: &LuaState, id: u32) -> LuaResult<Option<FollowerRow>> {
    Ok(FollowerRow::find(id, player_is_horde(state)?))
}

pub(in crate::c_api) fn select(state: &LuaState, key: FollowerKey) -> LuaResult<Option<Selected>> {
    match key {
        FollowerKey::Row(id) => Ok(row(state, id)?.map(Selected::Row)),
        FollowerKey::Owned(id) => {
            Ok(owned(state, id)?.map(|(of, follower)| Selected::Owned(of, follower)))
        }
    }
}

pub(in crate::c_api) fn owned(
    state: &LuaState,
    db_id: u64,
) -> LuaResult<Option<(FollowerRow, OwnedFollower)>> {
    let found = borrow_state(state)?.garrison_followers.find(db_id).cloned();
    let Some(follower) = found else {
        return Ok(None);
    };
    Ok(row(state, follower.follower_id)?.map(|of| (of, follower)))
}

/// The ID text in an argument; a number is no ID text.
pub(in crate::c_api) fn id_argument(state: &LuaState, index: i32) -> LuaResult<u64> {
    String::from_stack(state, index).map(|text| read_id_text(&text))
}

/// The owned follower of argument 1, which must exist.
pub(in crate::c_api) fn required_owned(
    state: &LuaState,
) -> LuaResult<(FollowerRow, OwnedFollower)> {
    owned(state, id_argument(state, 1)?)?.ok_or_else(|| runtime_error("Invalid followerID"))
}

#[cfg(test)]
mod tests {
    use super::{id_text, read_id_text};

    #[test]
    fn the_id_text_has_sixteen_digits_and_reads_in_either_case() {
        assert_eq!(id_text(0xab), "0x00000000000000AB");
        assert_eq!(read_id_text("0X00000000000000ab"), 0xab);
        for invalid in ["0xAB", "00000000000000AB", "0x00000000000000AG", ""] {
            assert_eq!(read_id_text(invalid), 0, "{invalid}");
        }
    }
}
