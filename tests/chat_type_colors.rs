//! Native chat-type colors after the production game startup.
//! Contract: `docs/specs/chat-type-colors.md`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

const HELPERS: &str = r#"
    function ProbeColor(name, r, g, b)
        local info = assert(ChatTypeInfo[name], name)
        local close = math.abs(info.r - r / 255) < 1e-6
            and math.abs(info.g - g / 255) < 1e-6
            and math.abs(info.b - b / 255) < 1e-6
        assert(close, ("%s is %s,%s,%s"):format(name, tostring(info.r), tostring(info.g), tostring(info.b)))
    end

    function ProbeLine(text)
        local found
        ChatFrame1:AdjustMessageColors(function(message, r, g, b)
            if message == text then found = ("%g,%g,%g"):format(r, g, b) end
            return false
        end)
        return found
    end

    ProbeEvents = {}
    local probe = CreateFrame("Frame")
    probe:RegisterEvent("UPDATE_CHAT_WINDOWS")
    probe:RegisterEvent("UPDATE_CHAT_COLOR")
    probe:RegisterEvent("UPDATE_CHAT_COLOR_NAME_BY_CLASS")
    probe:SetScript("OnEvent", function(_, event, name)
        ProbeEvents[#ProbeEvents + 1] = { event, name }
    end)
"#;

const NATIVE_COLORS: &str = r#"
    ProbeColor("SAY", 255, 255, 255)
    ProbeColor("PARTY_LEADER", 118, 200, 255)
    ProbeColor("RAID_LEADER", 255, 72, 9)
    ProbeColor("RAID_WARNING", 255, 72, 0)
    ProbeColor("GUILD", 64, 255, 64)
    ProbeColor("CHANNEL1", 255, 192, 192)
    for _, name in ipairs({ "SAY", "PARTY_LEADER", "RAID_LEADER", "RAID_WARNING", "GUILD" }) do
        assert(ChatTypeInfo[name].colorNameByClass == false, name .. " class flag")
    end
"#;

const USER_CHANGE: &str = r#"
    ChatFrame1:AddMessage("guild line", 0.5, 0.5, 0.5, ChatTypeInfo.GUILD.id)
    ChatFrame1:AddMessage("say line", 0.5, 0.5, 0.5, ChatTypeInfo.SAY.id)
    ChangeChatColor("guild", 0, 0, 1)
    ProbeColor("GUILD", 0, 0, 255)
    assert(ProbeLine("guild line") == "0,0,1", "guild line: " .. tostring(ProbeLine("guild line")))
    assert(ProbeLine("say line") == "0.5,0.5,0.5", "say line: " .. tostring(ProbeLine("say line")))
    ProbeEvents = {}
"#;

/// Order of one send: the window event, then color and class flag per record.
const SEND_ORDER: &str = r#"
    local first
    for index, event in ipairs(ProbeEvents) do
        if event[1] == "UPDATE_CHAT_WINDOWS" then first = index break end
    end
    assert(first, "no UPDATE_CHAT_WINDOWS")
    assert(ProbeEvents[first + 1][2] == "SYSTEM", "first record")
    for index = first + 1, #ProbeEvents, 2 do
        local color, flag = ProbeEvents[index], ProbeEvents[index + 1]
        assert(color[1] == "UPDATE_CHAT_COLOR", color[1])
        assert(flag[1] == "UPDATE_CHAT_COLOR_NAME_BY_CLASS" and flag[2] == color[2], color[2])
    end
"#;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn chat_frames_get_native_colors_and_keep_user_changes() {
    let env = game_env();
    env.exec(HELPERS).expect("install probes");
    env.exec(NATIVE_COLORS)
        .expect("native colors after startup");
    env.exec(USER_CHANGE)
        .expect("a user change recolors its type");

    wow_ui_sim::startup::fire_startup_events(&env);
    env.exec(SEND_ORDER).expect("native event order");
    env.exec(r#"ProbeColor("GUILD", 0, 0, 255)"#)
        .expect("a second send keeps the user color");

    assert_resets(&env);
}

#[cfg(feature = "retail-12-1-5")]
fn assert_resets(env: &WowLuaEnv) {
    env.exec(
        r#"
        ProbeEvents = {}
        ResetChatColors()
        assert(#ProbeEvents == 0, "ResetChatColors sends no event")
        local guild = C_ChatInfo.GetColorForChatType("GUILD")
        assert(math.abs(guild.r - 64 / 255) < 1e-6, "model has the native color")
        ProbeColor("GUILD", 0, 0, 255)

        ChangeChatColor("SAY", 1, 0, 0)
        ProbeEvents = {}
        ResetChatWindows(14)
        ProbeColor("GUILD", 64, 255, 64)
        ProbeColor("SAY", 255, 255, 255)
        "#,
    )
    .expect("Retail reset contract");
    env.exec(SEND_ORDER)
        .expect("ResetChatWindows sends all again");
}

#[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
fn assert_resets(env: &WowLuaEnv) {
    env.exec(
        r#"
        ProbeEvents = {}
        ResetChatWindows(14)
        ProbeColor("GUILD", 64, 255, 64)
        "#,
    )
    .expect("window reset contract");
    env.exec(SEND_ORDER)
        .expect("ResetChatWindows sends all again");
}

/// These clients have no reset function in the simulator.
#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
)))]
fn assert_resets(_: &WowLuaEnv) {}
