/// `AddMessage` is a Lua method of the stock mixin, except on Wrath: there it is our own
/// method and writes each message to the terminal.
pub const FAKE_CHAT_METHOD: &str = if cfg!(feature = "client-wrath") {
    "_AddMessageSilent"
} else {
    "AddMessage"
};

pub const FAKE_CHAT_MESSAGES_LUA: &str = r#"
    if not ChatFrame1 then return end
    _FakeChat = { msgs = {}, names = {}, idx = {} }
    _FakeChat.msgs.general = {
        "Anyone know where the portal trainer is?",
        "LFM Deadmines, need healer",
        "WTS [Copper Bar] x20, 5g each",
        "How do I get to Ironforge from here?",
        "Is the Darkmoon Faire up this week?",
        "Just hit level 60!",
        "What's the fastest way to level cooking?",
        "Any good guilds recruiting?",
    }
    _FakeChat.msgs.trade = {
        "WTS [Enchant Weapon - Crusader] your mats + 10g tip",
        "WTB [Large Brilliant Shard] x5, paying 3g each",
        "LF Blacksmith to craft [Arcanite Reaper], have mats",
        "WTS [Flask of the Titans] 45g, cheap!",
        "WTB [Righteous Orb] x2, PST with price",
        "Selling port to Dalaran, 1g",
    }
    _FakeChat.msgs.say = {
        "Anyone else lagging?", "Thanks for the group!",
        "Where did that quest NPC go?",
        "I think I took a wrong turn somewhere",
        "Wow, this place is huge", "Can someone help with this elite?",
    }
    _FakeChat.msgs.guild = {
        "Hey everyone!", "Anyone up for a dungeon run?",
        "Grats on the new gear!", "Guild bank has some free enchanting mats",
        "Raid signup is up on the calendar",
        "I just finished the attunement quest chain",
    }
"#;

pub const SCHEDULE_FAKE_CHAT_TICKERS_LUA: &str = r#"
    if not _FakeChat then return end
    local fc = _FakeChat
    local function timestamp()
        local fmt = GetCVar and GetCVar("showTimestamps")
        if fmt and fmt ~= "" and fmt ~= "none" then
            return date(fmt, time())
        end
        return ""
    end
    local function post(channel, prefix, r, g, b)
        local msg, name = fc:pick(channel)
        ChatFrame1[ADD_MESSAGE](ChatFrame1, timestamp() .. prefix ..
            "|Hplayer:" .. name .. "|h[" .. name .. "]|h: " .. msg,
            r, g, b)
    end
    C_Timer.After(0, function() C_Timer.NewTicker(40, function()
        post("general", "|Hchannel:General|h[1. General]|h ", 1.0, 0.75, 0.5)
    end) end)
    C_Timer.After(5, function() C_Timer.NewTicker(40, function()
        post("trade", "|Hchannel:Trade|h[2. Trade]|h ", 1.0, 0.75, 0.5)
    end) end)
    C_Timer.After(10, function() C_Timer.NewTicker(40, function()
        local msg, name = fc:pick("say")
        ChatFrame1[ADD_MESSAGE](ChatFrame1,
            timestamp() .. "|Hplayer:" .. name .. "|h[" .. name .. "]|h says: " .. msg,
            1.0, 1.0, 1.0)
    end) end)
    C_Timer.After(15, function() C_Timer.NewTicker(40, function()
        post("guild", "|Hchannel:Guild|h[Guild]|h ", 0.25, 1.0, 0.25)
    end) end)
"#;
