//! PvpInfoDocumentation.lua `GetArenaCrowdControlInfo` / `RequestCrowdControlSpell`
//! (Retail 12.1.5 :1194, Forever 1.60.1 :169) over the supplied arena
//! crowd-control spell, observed through the documented synchronous
//! `ARENA_CROWD_CONTROL_SPELL_UPDATE` payload. Mists, Era and Anniversary
//! declare an `itemID` after the spell in both.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(classic_client_api))]
const CROWD_CONTROL: &str = r##"
    local seen = {}
    local observer = CreateFrame("Frame")
    observer:RegisterEvent("ARENA_CROWD_CONTROL_SPELL_UPDATE")
    observer:SetScript("OnEvent", function(_, _, unit, spellID)
        seen[#seen + 1] = unit .. ":" .. spellID
    end)
    assert(select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 0)
    C_PvP.RequestCrowdControlSpell("player")
    assert(#seen == 0)
    local now = GetTime()
    for _, case in ipairs({ { 336126, 120 }, { 42292, 90 } }) do
        A_Admin.SetArenaCrowdControl("player", case[1], now, case[2])
        local spellID, startMs, durationMs = C_PvP.GetArenaCrowdControlInfo("player")
        assert(spellID == case[1] and startMs == now * 1000 and durationMs == case[2] * 1000)
        C_PvP.RequestCrowdControlSpell("player")
        assert(seen[#seen] == "player:" .. case[1], seen[#seen])
    end
    A_Admin.SetArenaCrowdControl("player", 42292)
    assert(select(3, C_PvP.GetArenaCrowdControlInfo("player")) == 0)
    A_Admin.SetArenaCrowdControl("player", 0)
    C_PvP.RequestCrowdControlSpell("player")
    assert(#seen == 2 and select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 0)
"##;

#[cfg(classic_client_api)]
const CROWD_CONTROL: &str = r##"
    local seen = {}
    local observer = CreateFrame("Frame")
    observer:RegisterEvent("ARENA_CROWD_CONTROL_SPELL_UPDATE")
    observer:SetScript("OnEvent", function(_, _, ...)
        seen[#seen + 1] = table.concat({ ... }, ":")
    end)
    assert(select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 0)
    C_PvP.RequestCrowdControlSpell("player")
    assert(#seen == 0)
    local now = GetTime()
    A_Admin.SetArenaCrowdControl("player", 42292, now, 120, 18854)
    local spellID, itemID, startMs, durationMs = C_PvP.GetArenaCrowdControlInfo("player")
    assert(spellID == 42292 and itemID == 18854 and startMs == now * 1000 and durationMs == 120000)
    C_PvP.RequestCrowdControlSpell("player")
    assert(seen[1] == "player:42292:18854", seen[1])
    assert(C_PvP.GetArenaCrowdControlDuration("player"):GetTotalDuration() == 120)
    A_Admin.SetArenaCrowdControl("player", 59752)
    assert(select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 4)
    assert(select(2, C_PvP.GetArenaCrowdControlInfo("player")) == 0)
    C_PvP.RequestCrowdControlSpell("player")
    assert(seen[2] == "player:59752:0", seen[2])
    A_Admin.SetArenaCrowdControl("player", 0)
    C_PvP.RequestCrowdControlSpell("player")
    assert(#seen == 2 and select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 0)
"##;

#[test]
fn arena_crowd_control_spell_follows_the_supplied_spell() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(CROWD_CONTROL)
        .expect("crowd-control spell follows the input");
}
