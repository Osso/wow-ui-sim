use wow_ui_sim::lua_api::WowLuaEnv;

fn voice_member(
    id: u32,
    guid: &str,
    name: &str,
    local: bool,
    active: bool,
    volume: f64,
) -> wow_ui_sim::c_api::c_voice_chat_channels::VoiceMember {
    wow_ui_sim::c_api::c_voice_chat_channels::VoiceMember {
        guid: guid.into(),
        name: name.into(),
        member_id: id,
        is_local_player: local,
        volume,
        is_muted_for_me: !active,
        energy: if active { 0.75 } else { 0.0 },
        is_active: active,
        is_speaking: active,
        is_muted_for_all: false,
        is_silenced: !active,
    }
}

fn voice_channel(
    id: u32,
    members: Vec<wow_ui_sim::c_api::c_voice_chat_channels::VoiceMember>,
) -> wow_ui_sim::c_api::c_voice_chat_channels::VoiceChannel {
    wow_ui_sim::c_api::c_voice_chat_channels::VoiceChannel {
        name: format!("Sample channel {id}"),
        channel_id: id,
        channel_type: id,
        club_id: String::new(),
        stream_id: String::new(),
        volume: 1.0,
        is_active: true,
        is_muted: false,
        is_transmitting: false,
        is_transcribing: false,
        members,
    }
}

pub(super) fn supply_voice_members(env: &WowLuaEnv) {
    let alice = voice_member(7, "Player-1-00000007", "Alice", true, true, 35.0);
    let bob = voice_member(12, "Player-1-00000012", "Bob", false, false, 85.0);
    let eve = voice_member(19, "Player-1-00000019", "Eve", false, true, 35.0);
    let mut other_bob = bob.clone();
    other_bob.member_id = 39;
    let mut other_alice = alice.clone();
    other_alice.member_id = 23;
    let mut sim = env.state().borrow_mut();
    sim.voice_channels = vec![
        voice_channel(1, vec![alice, bob, eve]),
        voice_channel(2, vec![other_alice, other_bob]),
    ];
    sim.voice_chat.active_channel_id = Some(1);
}

pub(super) fn supply_raid_voice(env: &WowLuaEnv) {
    let mut raid = voice_channel(
        71,
        vec![voice_member(
            9,
            "Player-1-00000009",
            "Voice Player",
            false,
            true,
            75.0,
        )],
    );
    raid.members[0].energy = 0.25;
    raid.channel_type = 2;
    raid.name = "Raid Voice".into();
    raid.club_id = "9007199254740993".into();
    raid.stream_id = "20".into();
    raid.volume = 0.75;
    raid.is_transmitting = true;
    env.state().borrow_mut().voice_channels.push(raid);
}
