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

/// Order of the last send: the window event, then color and class flag per record.
const SEND_ORDER: &str = r#"
    local first
    for index, event in ipairs(ProbeEvents) do
        if event[1] == "UPDATE_CHAT_WINDOWS" then first = index end
    end
    assert(first, "no UPDATE_CHAT_WINDOWS")
    assert(ProbeEvents[first + 1][2] == "SYSTEM", "first record")
    for index = first + 1, #ProbeEvents, 2 do
        local color, flag = ProbeEvents[index], ProbeEvents[index + 1]
        assert(color[1] == "UPDATE_CHAT_COLOR", color[1])
        assert(flag[1] == "UPDATE_CHAT_COLOR_NAME_BY_CLASS" and flag[2] == color[2], color[2])
    end
"#;

fn loaded_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    env
}

fn game_env() -> WowLuaEnv {
    let env = loaded_env();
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

#[cfg(modern_retail_api)]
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

#[cfg(not(modern_retail_api))]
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

/// `GameDialogDefs.lua` calls `RedockChatWindows` when the player accepts the dialog.
#[cfg(modern_retail_api)]
#[test]
fn accepting_the_redock_dialog_docks_each_shown_window() {
    let env = game_env();
    env.exec(
        r#"
        SetChatWindowShown(3, true)
        SetChatWindowDocked(3, 0)
        assert(select(9, GetChatWindowInfo(3)) == 0, "window 3 starts undocked")
        StaticPopup_Show("CONFIRM_REDOCK_CHAT")
        assert(StaticPopup_FindVisible("CONFIRM_REDOCK_CHAT")):GetButton1():Click()
        assert((select(9, GetChatWindowInfo(3)) or 0) > 0, "window 3 is docked")
        "#,
    )
    .expect("redock dialog");
}

const LOGIN_PROBE: &str = r#"
    LoginOrder = {}
    local probe = CreateFrame("Frame")
    for _, event in ipairs({
        "UPDATE_CHAT_WINDOWS", "UPDATE_CHAT_COLOR", "VARIABLES_LOADED", "PLAYER_LOGIN", "PLAYER_ENTERING_WORLD",
    }) do
        probe:RegisterEvent(event)
    end
    probe:SetScript("OnEvent", function(_, event)
        if LoginOrder[#LoginOrder] ~= event then LoginOrder[#LoginOrder + 1] = event end
        if event == "PLAYER_ENTERING_WORLD" then GuildAtWorldEntry = ChatTypeInfo.GUILD.b end
    end)
"#;

/// The login events in order, without repeats of one event in a row.
fn login_order(reload: bool) -> (Vec<String>, WowLuaEnv) {
    let env = loaded_env();
    env.exec("ChangeChatColor('GUILD', 0, 0, 0.25)").unwrap();
    env.exec(LOGIN_PROBE).unwrap();
    env.state().borrow_mut().ui_reloaded = reload;
    wow_ui_sim::startup::fire_startup_events(&env);
    let order: String = env.eval("return table.concat(LoginOrder, ' ')").unwrap();
    (order.split(' ').map(str::to_owned).collect(), env)
}

fn place(order: &[String], event: &str) -> usize {
    let found = order.iter().position(|name| name == event);
    found.unwrap_or_else(|| panic!("no {event} in {order:?}"))
}

fn assert_loader_send(order: &[String]) {
    assert_eq!(order[0], "UPDATE_CHAT_WINDOWS", "{order:?}");
    assert_ne!(order[1], "UPDATE_CHAT_COLOR", "the loader sends no colors");
    let windows = order.iter().filter(|name| *name == "UPDATE_CHAT_WINDOWS");
    assert_eq!(windows.count(), 2, "{order:?}");
    let colors = place(order, "UPDATE_CHAT_COLOR");
    assert_eq!(order[colors - 1], "UPDATE_CHAT_WINDOWS", "{order:?}");
}

/// The loader send is VERIFIED on Retail, the rest is INFERRED: without a chat cache the time
/// of the colors is UNKNOWN.
#[test]
fn a_first_login_sends_the_windows_first_and_the_colors_after_world_entry() {
    let (order, _env) = login_order(false);
    assert_loader_send(&order);
    assert!(
        place(&order, "PLAYER_ENTERING_WORLD") < place(&order, "UPDATE_CHAT_COLOR"),
        "{order:?}"
    );
}

/// VERIFIED on Retail and Mists (clean room 121), INFERRED on the others.
#[test]
fn a_reload_sends_the_saved_windows_and_colors_before_world_entry() {
    let (order, env) = login_order(true);
    assert_loader_send(&order);
    assert!(
        place(&order, "UPDATE_CHAT_COLOR") < place(&order, "PLAYER_ENTERING_WORLD"),
        "{order:?}"
    );
    let guild: f64 = env.eval("return GuildAtWorldEntry").unwrap();
    assert!((guild - 0.25).abs() < 1e-6, "saved color: {guild}");
}
