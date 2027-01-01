//! Fake chat messages for a realistic UI appearance: a simulator feature, not a workaround.
//! The vendor files and Edit Mode own the chat frames.
use super::WowLuaEnv;
use sim_social::lua_api::chat_init::FAKE_CHAT_MESSAGES_LUA;
use sim_social::lua_api::chat_init::FAKE_CHAT_METHOD;
use sim_social::lua_api::chat_init::SCHEDULE_FAKE_CHAT_TICKERS_LUA;

/// Register the fake messages and start their tickers.
pub fn start_fake_chat(env: &WowLuaEnv) {
    register_fake_chat_data(env);
    schedule_fake_chat_tickers(env);
}

fn register_fake_chat_data(env: &WowLuaEnv) {
    register_fake_chat_messages(env);
    register_fake_chat_names(env);
}

fn register_fake_chat_messages(env: &WowLuaEnv) {
    let _ = env.exec(FAKE_CHAT_MESSAGES_LUA);
}

fn register_fake_chat_names(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if not _FakeChat then return end
        _FakeChat.names.general = {"Thunderfury", "Moonwhisper", "Stabbymcstab", "Healbot", "Tanklord"}
        _FakeChat.names.trade = {"Goldmaker", "Craftypants", "Auctioneer", "Bankalt"}
        _FakeChat.names.say = {"Legolas", "Arthasdklol", "Pwnstar", "Noobslayer"}
        _FakeChat.names.guild = {"Valorheart", "Shieldmaiden", "Firestorm", "Arcanewing"}
        _FakeChat.idx = {general = 1, trade = 1, say = 1, guild = 1}
        function _FakeChat:pick(channel)
            local list = self.msgs[channel]
            local i = self.idx[channel]
            self.idx[channel] = (i % #list) + 1
            return list[i], self.names[channel][math.random(#self.names[channel])]
        end
    "#,
    );
}

fn schedule_fake_chat_tickers(env: &WowLuaEnv) {
    let _ = env.exec(&format!(
        "local ADD_MESSAGE = '{FAKE_CHAT_METHOD}'\n{SCHEDULE_FAKE_CHAT_TICKERS_LUA}"
    ));
}
