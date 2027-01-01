//! Host-supplied game-message metadata and measured Forever message rows.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::strings::string_data::GAME_ERRORS;

#[derive(Clone, Debug)]
pub struct GameMessageInfo {
    pub error_name: String,
    pub sound_kit: Option<u32>,
    pub vocal_error: Option<u32>,
}

// R88h225: VERIFIED 70707 table rows + 1 are the numeric API inputs. INFERRED: the input is
// the `LE_GAME_ERR_*` number with the same symbolic label; publication unmeasured.
// VERIFIED (R88h221/R88h225): vocal selectors from the 70707 records. These rows have no
// standalone kit. Selector zero is present, not the absence marker 68.
const FOREVER_MESSAGES: &[(&str, Option<u32>)] = &[
    ("ERR_INV_FULL", Some(0)),
    ("ERR_LOOT_LOCKED", Some(33)),
    ("ERR_MUST_EQUIP_ITEM", Some(49)),
    ("ERR_VOICE_CHAT_GENERIC_UNABLE_TO_CONNECT", None),
    ("ERR_VOICE_CHAT_SERVICE_LOST", None),
    ("ERR_VOICE_CHAT_CHANNEL_NAME_TOO_SHORT", None),
    ("ERR_VOICE_CHAT_CHANNEL_NAME_TOO_LONG", None),
    ("ERR_VOICE_CHAT_CHANNEL_ALREADY_EXISTS", None),
    ("ERR_VOICE_CHAT_TARGET_NOT_FOUND", None),
    ("ERR_VOICE_CHAT_TOO_MANY_REQUESTS", None),
    ("ERR_VOICE_CHAT_PLAYER_SILENCED", None),
    ("ERR_VOICE_CHAT_PARENTAL_DISABLE_ALL", None),
    ("ERR_VOICE_CHAT_DISABLED", None),
];

fn game_error_number(text_global: &str) -> u32 {
    let (_, number) = GAME_ERRORS
        .iter()
        .find(|(name, _)| name.strip_prefix("LE_GAME_") == Some(text_global))
        .expect("the Forever table has every message row");
    number.unsigned_abs()
}

pub(crate) fn default_rows() -> std::collections::HashMap<u32, GameMessageInfo> {
    if ACTIVE != ClientProfile::WowForever {
        return Default::default();
    }
    FOREVER_MESSAGES
        .iter()
        .map(|&(name, vocal_error)| {
            let info = GameMessageInfo {
                error_name: name.to_owned(),
                sound_kit: None,
                vocal_error,
            };
            (game_error_number(name), info)
        })
        .collect()
}
