#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, script: &str) {
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(script).unwrap();
}

prefork_full_ui_case! {
fn original_guild_news_filters_reopen_with_distinct_choices(env: &WowLuaEnv) {
    replay(env, NEWS);
}
}

const NEWS: &str = r#"
ToggleGuildFrame(); A_Admin.AdvanceTime(.3)
CommunitiesFrame.GuildInfoTab:Click(); A_Admin.AdvanceTime(.3)
local b = CommunitiesFrame.GuildDetailsFrame.News.SetFiltersButton
local f = CommunitiesGuildNewsFiltersFrame
assert(b:IsVisible() and b:IsEnabled())
b:Click(); assert(f:IsVisible())
local a, c = f.EpicItemLooted, f.LegendaryItemLooted
assert(a:IsVisible() and c:IsVisible() and a:GetChecked() and c:GetChecked())
a:Click(); b:Click(); b:Click()
assert(not a:GetChecked() and c:GetChecked())
a:Click(); c:Click(); b:Click(); b:Click()
assert(a:GetChecked() and not c:GetChecked())
A_Admin.SetEncounterGuildNewsEnabled(false); b:Click(); b:Click()
assert(not f.DungeonEncounter:IsShown())
A_Admin.SetEncounterGuildNewsEnabled(true); b:Click(); b:Click()
assert(f.DungeonEncounter:IsShown())
"#;
