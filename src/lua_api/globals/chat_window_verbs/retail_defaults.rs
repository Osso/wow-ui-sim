//! R88h165 §6: VERIFIED Retail 70688 named RGB palette and window routing.

use crate::lua_api::SimState;

#[cfg(feature = "client-retail")]
pub(super) fn restore_palette(sim: &mut SimState) {
    sim.chat_type_colors = NAMED_COLORS
        .iter()
        .map(|&(name, rgb)| (name.to_owned(), rgb_components(rgb)))
        .collect();
}

#[cfg(feature = "client-retail")]
fn rgb_components(rgb: u32) -> (f32, f32, f32) {
    let component = |shift: u32| ((rgb >> shift) & 0xff) as f32 / 255.0;
    (component(16), component(8), component(0))
}

pub(super) fn restore_routing(sim: &mut SimState) {
    for (&index, window) in &mut sim.chat_windows {
        window.messages = default_message_groups(index);
    }
}

// INFERRED: also use the Retail masks as the Forever scenario defaults.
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

#[cfg(feature = "client-retail")]
const NAMED_COLORS: &[(&str, u32)] = &[
    ("SYSTEM", 0xFFFF00),
    ("MONEY", 0xFFFF00),
    ("ACHIEVEMENT", 0xFFFF00),
    ("TARGETICONS", 0xFFFF00),
    ("BN_WHISPER_PLAYER_OFFLINE", 0xFFFF00),
    ("SAY", 0xFFFFFF),
    ("TRADESKILLS", 0xFFFFFF),
    ("BATTLENET", 0xFFFFFF),
    ("ARENA_POINTS", 0xFFFFFF),
    ("PARTY", 0xAAAAFF),
    ("MONSTER_PARTY", 0xAAAAFF),
    ("PING", 0xAAAAFF),
    ("RAID", 0xFF7F00),
    ("INSTANCE_CHAT", 0xFF7F00),
    ("GUILD", 0x40FF40),
    ("GUILD_ACHIEVEMENT", 0x40FF40),
    ("GUILD_ITEM_LOOTED", 0x40FF40),
    ("OFFICER", 0x40C040),
    ("YELL", 0xFF4040),
    ("MONSTER_YELL", 0xFF4040),
    ("WHISPER", 0xFF80FF),
    ("WHISPER_FOREIGN", 0xFF80FF),
    ("WHISPER_INFORM", 0xFF80FF),
    ("AFK", 0xFF80FF),
    ("DND", 0xFF80FF),
    ("EMOTE", 0xFF8040),
    ("TEXT_EMOTE", 0xFF8040),
    ("MONSTER_EMOTE", 0xFF8040),
    ("QUEST_BOSS_EMOTE", 0xFF8040),
    ("MONSTER_SAY", 0xFFFF9F),
    ("MONSTER_WHISPER", 0xFFB5EB),
    ("CHANNEL", 0xFFC0C0),
    ("COMMUNITIES_CHANNEL", 0xFFC0C0),
    ("CHANNEL_JOIN", 0xC08080),
    ("CHANNEL_LEAVE", 0xC08080),
    ("CHANNEL_LIST", 0xC08080),
    ("CHANNEL_NOTICE", 0xC0C0C0),
    ("CHANNEL_NOTICE_USER", 0xC0C0C0),
    ("IGNORED", 0xFF0000),
    ("BG_SYSTEM_HORDE", 0xFF0000),
    ("FILTERED", 0xFF0000),
    ("RESTRICTED", 0xFF0000),
    ("SKILL", 0x5555FF),
    ("LOOT", 0x00AA00),
    ("CURRENCY", 0x00AA00),
    ("OPENING", 0x8080FF),
    ("PET_INFO", 0x8080FF),
    ("COMBAT_MISC_INFO", 0x8080FF),
    ("COMBAT_FACTION_CHANGE", 0x8080FF),
    ("COMBAT_XP_GAIN", 0x6F6FFF),
    ("COMBAT_HONOR_GAIN", 0xE0CA0A),
    ("BG_SYSTEM_NEUTRAL", 0xFF780A),
    ("BG_SYSTEM_ALLIANCE", 0x00AEEF),
    ("RAID_LEADER", 0xFF4809),
    ("INSTANCE_CHAT_LEADER", 0xFF4809),
    ("RAID_WARNING", 0xFF4800),
    ("RAID_BOSS_EMOTE", 0xFFDD00),
    ("RAID_BOSS_WHISPER", 0xFFDD00),
    ("ENCOUNTER_EVENT", 0xFFDD00),
    ("ENCOUNTER_RAID_BOSS_EMOTE", 0xFFDD00),
    ("ENCOUNTER_RAID_BOSS_WHISPER", 0xFFDD00),
    ("PARTY_LEADER", 0x76C8FF),
    ("BN_WHISPER", 0x00FFF6),
    ("BN_WHISPER_INFORM", 0x00FFF6),
    ("BN_INLINE_TOAST_ALERT", 0x82C5FF),
    ("BN_INLINE_TOAST_BROADCAST", 0x82C5FF),
    ("BN_INLINE_TOAST_BROADCAST_INFORM", 0x82C5FF),
    ("BN_INLINE_TOAST_CONVERSATION", 0x82C5FF),
    ("PET_BATTLE_COMBAT_LOG", 0xE7DEAB),
    ("PET_BATTLE_INFO", 0xE1DE5D),
    ("VOICE_TEXT", 0x9EFFFC),
    ("GUILD_DISCORD", 0x727EFF),
];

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
