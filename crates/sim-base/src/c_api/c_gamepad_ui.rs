use rilua::Val;
use std::ops::RangeInclusive;

/// The three pages of the stock gamepad Lua use 181..=264, the stance bars start at 265.
pub const PLAYER_STORAGE: RangeInclusive<u32> = 181..=360;
/// The gamepad part of the pet action array. The normal pet bar is 1..=10.
pub const PET_STORAGE: RangeInclusive<u32> = 11..=18;

/// `Enum.ActionBarSet.Gamepad`. A search in this set gives no value on a miss: INFERRED from
/// `ActionButtonUtil.lua:418-424,463-466`, where nil means "missing from all bars".
pub const GAMEPAD_SET: Val = Val::Num(2.0);

pub fn is_player_storage_slot(slot: u32) -> bool {
    PLAYER_STORAGE.contains(&slot)
}

pub fn is_pet_storage_slot(slot: u32) -> bool {
    PET_STORAGE.contains(&slot)
}

/// Does `Enum.ActionBarSet` in `set` include the gamepad or the ordinary slots?
pub fn set_includes(set: Val, is_gamepad: bool) -> bool {
    match set {
        Val::Num(1.0) => !is_gamepad,
        Val::Num(2.0) => is_gamepad,
        Val::Num(3.0) | Val::Nil => true,
        _ => false,
    }
}
