//! Native chat-type colors.
//!
//! Rows are the client's byte/255 values. `SimState::chat_type_colors` holds only
//! user changes; every other color comes from these tables.
//! Contract and evidence: `docs/specs/chat-type-colors.md`.

use crate::client_profile::ClientProfile;
use crate::lua_api::methods::create_string;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::cell::RefCell;

type Row = (&'static str, u32);

/// One event of a color send: event name, record name, arguments after the name.
type Publication = (&'static str, String, Vec<Val>);

/// Rows 0..=68: every client. VERIFIED on Retail, Forever, PTR and Mists.
const COMMON_ROWS: &[Row] = &[
    ("SYSTEM", 0xFFFF00),
    ("SAY", 0xFFFFFF),
    ("PARTY", 0xAAAAFF),
    ("RAID", 0xFF7F00),
    ("GUILD", 0x40FF40),
    ("OFFICER", 0x40C040),
    ("YELL", 0xFF4040),
    ("WHISPER", 0xFF80FF),
    ("WHISPER_FOREIGN", 0xFF80FF),
    ("WHISPER_INFORM", 0xFF80FF),
    ("EMOTE", 0xFF8040),
    ("TEXT_EMOTE", 0xFF8040),
    ("MONSTER_SAY", 0xFFFF9F),
    ("MONSTER_PARTY", 0xAAAAFF),
    ("MONSTER_YELL", 0xFF4040),
    ("MONSTER_WHISPER", 0xFFB5EB),
    ("MONSTER_EMOTE", 0xFF8040),
    ("CHANNEL", 0xFFC0C0),
    ("CHANNEL_JOIN", 0xC08080),
    ("CHANNEL_LEAVE", 0xC08080),
    ("CHANNEL_LIST", 0xC08080),
    ("CHANNEL_NOTICE", 0xC0C0C0),
    ("CHANNEL_NOTICE_USER", 0xC0C0C0),
    ("AFK", 0xFF80FF),
    ("DND", 0xFF80FF),
    ("IGNORED", 0xFF0000),
    ("SKILL", 0x5555FF),
    ("LOOT", 0x00AA00),
    ("MONEY", 0xFFFF00),
    ("OPENING", 0x8080FF),
    ("TRADESKILLS", 0xFFFFFF),
    ("PET_INFO", 0x8080FF),
    ("COMBAT_MISC_INFO", 0x8080FF),
    ("COMBAT_XP_GAIN", 0x6F6FFF),
    ("COMBAT_HONOR_GAIN", 0xE0CA0A),
    ("COMBAT_FACTION_CHANGE", 0x8080FF),
    ("BG_SYSTEM_NEUTRAL", 0xFF780A),
    ("BG_SYSTEM_ALLIANCE", 0x00AEEF),
    ("BG_SYSTEM_HORDE", 0xFF0000),
    ("RAID_LEADER", 0xFF4809),
    ("RAID_WARNING", 0xFF4800),
    ("RAID_BOSS_EMOTE", 0xFFDD00),
    ("RAID_BOSS_WHISPER", 0xFFDD00),
    ("FILTERED", 0xFF0000),
    ("RESTRICTED", 0xFF0000),
    ("BATTLENET", 0xFFFFFF),
    ("ACHIEVEMENT", 0xFFFF00),
    ("GUILD_ACHIEVEMENT", 0x40FF40),
    ("ARENA_POINTS", 0xFFFFFF),
    ("PARTY_LEADER", 0x76C8FF),
    ("TARGETICONS", 0xFFFF00),
    ("BN_WHISPER", 0x00FFF6),
    ("BN_WHISPER_INFORM", 0x00FFF6),
    ("BN_INLINE_TOAST_ALERT", 0x82C5FF),
    ("BN_INLINE_TOAST_BROADCAST", 0x82C5FF),
    ("BN_INLINE_TOAST_BROADCAST_INFORM", 0x82C5FF),
    ("BN_INLINE_TOAST_CONVERSATION", 0x82C5FF),
    ("BN_WHISPER_PLAYER_OFFLINE", 0xFFFF00),
    ("CURRENCY", 0x00AA00),
    ("QUEST_BOSS_EMOTE", 0xFF8040),
    ("PET_BATTLE_COMBAT_LOG", 0xE7DEAB),
    ("PET_BATTLE_INFO", 0xE1DE5D),
    ("INSTANCE_CHAT", 0xFF7F00),
    ("INSTANCE_CHAT_LEADER", 0xFF4809),
    ("GUILD_ITEM_LOOTED", 0x40FF40),
    ("COMMUNITIES_CHANNEL", 0xFFC0C0),
    ("VOICE_TEXT", 0x9EFFFC),
    ("PING", 0xAAAAFF),
    ("ENCOUNTER_EVENT", 0xFFDD00),
];

/// Rows 69..=71: Retail, PTR and Forever.
const MAINLINE_ROWS: &[Row] = &[
    ("GUILD_DISCORD", 0x727EFF),
    ("ENCOUNTER_RAID_BOSS_EMOTE", 0xFFDD00),
    ("ENCOUNTER_RAID_BOSS_WHISPER", 0xFFDD00),
];

/// Row 72: PTR and Forever.
const COLLECTED_ROWS: &[Row] = &[("COLLECTED_APPEARANCE", 0xFFFF00)];

/// VERIFIED on PTR and in the Retail/Forever reset code; their startup value is INFERRED.
const DISCORD_ROWS: &[Row] = &[("DISCORD_PLAYER_NAME", 0xE0E3FF)];

/// VERIFIED loop bound; one record per slot on each send is INFERRED.
const CHANNEL_SLOTS: usize = 20;

/// The tables a client builds from, then its separate rows, which it sends last.
fn client_rows(profile: ClientProfile) -> (&'static [&'static [Row]], &'static [Row]) {
    use ClientProfile::{Anniversary, Era, Mists, Ptr, Retail, WowForever, Wrath};
    match profile {
        Retail => (&[COMMON_ROWS, MAINLINE_ROWS], DISCORD_ROWS),
        Ptr | WowForever => (&[COMMON_ROWS, MAINLINE_ROWS, COLLECTED_ROWS], DISCORD_ROWS),
        // Wrath, Era and Anniversary use the Mists rows: INFERRED.
        Mists | Wrath | Era | Anniversary => (&[COMMON_ROWS], &[]),
    }
}

/// The dynamic channel slots copy the `CHANNEL` row.
fn channel_color() -> u32 {
    COMMON_ROWS
        .iter()
        .find_map(|&(name, color)| (name == "CHANNEL").then_some(color))
        .expect("the common rows include CHANNEL")
}

/// Records in send order: static rows, `CHANNEL1..20`, then the separate rows.
fn default_records(profile: ClientProfile) -> Vec<(String, u32)> {
    let (tables, separate) = client_rows(profile);
    let named = |&(name, color): &Row| (name.to_string(), color);
    let channel = channel_color();
    let slots = (1..=CHANNEL_SLOTS).map(|slot| (format!("CHANNEL{slot}"), channel));
    let fixed = tables.iter().flat_map(|table| table.iter().map(named));
    fixed
        .chain(slots)
        .chain(separate.iter().map(named))
        .collect()
}

fn rgb(packed: u32) -> (f32, f32, f32) {
    let byte = |shift: u32| f32::from((packed >> shift) as u8) / 255.0;
    (byte(16), byte(8), byte(0))
}

/// The user's color, else the client's default. `None` for an unknown type.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn color_of(sim: &SimState, name: &str) -> Option<(f32, f32, f32)> {
    sim.chat_type_colors.get(name).copied().or_else(|| {
        default_records(crate::client_profile::ACTIVE)
            .into_iter()
            .find_map(|(record, packed)| (record == name).then(|| rgb(packed)))
    })
}

pub(crate) fn color_arguments((r, g, b): (f32, f32, f32)) -> Vec<Val> {
    [r, g, b].map(|channel| Val::Num(channel.into())).to_vec()
}

/// VERIFIED order: each record sends its color, then its class-color flag.
fn publications(sim: &SimState, profile: ClientProfile) -> Vec<Publication> {
    let record_events = |(name, packed): (String, u32)| {
        let color = sim.chat_type_colors.get(&name).copied();
        let color = color_arguments(color.unwrap_or_else(|| rgb(packed)));
        let by_class = vec![Val::Bool(sim.chat_type_class_colors.contains(&name))];
        [
            ("UPDATE_CHAT_COLOR", name.clone(), color),
            ("UPDATE_CHAT_COLOR_NAME_BY_CLASS", name, by_class),
        ]
    };
    default_records(profile)
        .into_iter()
        .flat_map(record_events)
        .collect()
}

pub(crate) fn fire_record(state: &mut LuaState, event: &str, name: &str, tail: &[Val]) {
    // A new name string for each event: handlers can collect garbage.
    let mut args = vec![create_string(state, name)];
    args.extend_from_slice(tail);
    fire_named_event_state(state, event, &args);
}

/// The send order of login and `ResetChatWindows`: `UPDATE_CHAT_WINDOWS`, then
/// every color record. `send` delivers one event; only the window event has no
/// record name. Colors are read after the window event's handlers ran.
pub(crate) fn send_chat_settings(
    sim: &RefCell<SimState>,
    mut send: impl FnMut(&'static str, Option<&str>, &[Val]),
) {
    send("UPDATE_CHAT_WINDOWS", None, &[]);
    let events = publications(&sim.borrow(), crate::client_profile::ACTIVE);
    for (event, name, tail) in events {
        send(event, Some(&name), &tail);
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn publish_chat_settings(state: &mut LuaState) -> rilua::LuaResult<()> {
    let sim = crate::lua_api::methods::state_handle(state)?;
    send_chat_settings(&sim, |event, name, tail| match name {
        Some(name) => fire_record(state, event, name, tail),
        None => fire_named_event_state(state, event, tail),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::globals::real::chat_type_index::lookup_type;

    const PROFILES: [(ClientProfile, usize); 7] = [
        (ClientProfile::Retail, 93),
        (ClientProfile::Ptr, 94),
        (ClientProfile::WowForever, 94),
        (ClientProfile::Mists, 89),
        (ClientProfile::Wrath, 89),
        (ClientProfile::Era, 89),
        (ClientProfile::Anniversary, 89),
    ];

    #[test]
    fn each_client_sends_its_row_count() {
        for (profile, count) in PROFILES {
            assert_eq!(default_records(profile).len(), count, "{profile:?}");
        }
    }

    #[test]
    fn every_record_has_a_chat_type_id() {
        for (profile, _) in PROFILES {
            for (name, _) in default_records(profile) {
                assert!(lookup_type(&name).is_some(), "{profile:?} {name}");
            }
        }
    }

    #[test]
    fn dynamic_channels_follow_the_static_rows_and_copy_channel() {
        let records = default_records(ClientProfile::Retail);
        assert_eq!(records[71].0, "ENCOUNTER_RAID_BOSS_WHISPER");
        assert_eq!(records[72], ("CHANNEL1".to_string(), 0xFFC0C0));
        assert_eq!(records[91], ("CHANNEL20".to_string(), 0xFFC0C0));
        assert_eq!(records[92], ("DISCORD_PLAYER_NAME".to_string(), 0xE0E3FF));
    }
}
