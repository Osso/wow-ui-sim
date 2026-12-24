//! R88h165 §6: VERIFIED Retail 70688 window routing. Colors: `chat_colors`.

use crate::lua_api::SimState;

pub(super) fn restore_routing(sim: &mut SimState) {
    for (&index, window) in &mut sim.chat_windows {
        window.messages = default_message_groups(index);
    }
}

// INFERRED: the other clients use the Retail masks; stock Lua skips a group that it does not know.
pub(super) fn default_message_groups(index: i32) -> Vec<String> {
    let mask = 1u32
        .checked_shl(index.saturating_sub(1) as u32)
        .unwrap_or(0);
    MESSAGE_GROUPS
        .iter()
        .filter(|(_, destinations)| destinations & mask != 0)
        .map(|(group, _)| (*group).to_owned())
        .collect()
}

// Bit 0 = General, bit 1 = Combat Log, bit 2 = Voice.
const MESSAGE_GROUPS: &[(&str, u32)] = &[
    ("SYSTEM", 1),
    ("SYSTEM_NOMENU", 1),
    ("SAY", 1),
    ("EMOTE", 1),
    ("YELL", 1),
    ("WHISPER", 1),
    ("PARTY", 1),
    ("PARTY_LEADER", 1),
    ("RAID", 1),
    ("RAID_LEADER", 1),
    ("RAID_WARNING", 1),
    ("GUILD", 1),
    ("OFFICER", 1),
    ("MONSTER_SAY", 1),
    ("MONSTER_YELL", 1),
    ("MONSTER_EMOTE", 1),
    ("MONSTER_WHISPER", 1),
    ("MONSTER_BOSS_EMOTE", 1),
    ("MONSTER_BOSS_WHISPER", 1),
    ("ERRORS", 1),
    ("AFK", 1),
    ("DND", 1),
    ("IGNORED", 1),
    ("BG_HORDE", 1),
    ("BG_ALLIANCE", 1),
    ("BG_NEUTRAL", 1),
    ("COMBAT_FACTION_CHANGE", 1),
    ("SKILL", 1),
    ("LOOT", 1),
    ("MONEY", 1),
    ("CHANNEL", 1),
    ("ACHIEVEMENT", 1),
    ("GUILD_ACHIEVEMENT", 1),
    ("BN_WHISPER", 1),
    ("BN_WHISPER_INFORM", 1),
    ("BN_CONVERSATION", 1),
    ("BN_INLINE_TOAST_ALERT", 1),
    ("CURRENCY", 1),
    ("BN_WHISPER_PLAYER_OFFLINE", 1),
    ("PET_BATTLE_INFO", 1),
    ("INSTANCE_CHAT", 1),
    ("INSTANCE_CHAT_LEADER", 1),
    ("GUILD_ITEM_LOOTED", 1),
    ("PING", 1),
    ("ENCOUNTER_EVENT", 1),
    ("GUILD_DISCORD", 1),
    // INFERRED: groups that only the Wrath FrameXML/ChatFrame.lua has, routed as `INSTANCE_CHAT`.
    #[cfg(feature = "client-wrath")]
    ("BATTLEGROUND", 1),
    #[cfg(feature = "client-wrath")]
    ("BATTLEGROUND_LEADER", 1),
    ("OPENING", 2),
    ("TRADESKILLS", 2),
    ("PET_INFO", 2),
    ("COMBAT_XP_GAIN", 2),
    ("COMBAT_MISC_INFO", 2),
    ("COMBAT_HONOR_GAIN", 3),
    ("VOICE_TEXT", 4),
    ("TARGETICONS", 0),
    ("PET_BATTLE_COMBAT_LOG", 0),
];
