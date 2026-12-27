use crate::common;

use common::blizzard_addon_harness::with_blizzard_addon_smoke_shape;

const ROOT: &str = "Blizzard_AutoComplete";
const GUILD_ROSTER_PROBE_LUA: &str = r#"
local failures = {}

local function expect(condition, message)
  if not condition then
    table.insert(failures, message)
  end
end

local originalRoster = C_GuildInfo.GuildRoster
local originalSelf = _G.self
local rosterCalls = 0

C_GuildInfo.GuildRoster = function()
  rosterCalls = rosterCalls + 1
end

AutoComplete_OnLoad(AutoCompleteBox)
expect(AutoCompleteBox:IsEventRegistered("GUILD_ROSTER_UPDATE"),
       "GUILD_ROSTER_UPDATE must be registered after OnLoad")

_G.self = AutoCompleteBox
local ok, message = pcall(AutoComplete_OnEvent, AutoCompleteBox, "GUILD_ROSTER_UPDATE", true)
_G.self = originalSelf

expect(not ok and message:find("attempt to call method 'UnRegisterEvent' (a nil value)", 1, true),
       "the stock handler calls a method that the client does not have: " .. tostring(message))
expect(rosterCalls == 1, "GuildRoster must be called when roster requests are allowed")
expect(AutoCompleteBox:IsEventRegistered("GUILD_ROSTER_UPDATE"),
       "GUILD_ROSTER_UPDATE stays registered after the error")

AutoComplete_OnLoad(AutoCompleteBox)
A_Admin.SetGameRule("GuildsDisabled", true)

_G.self = AutoCompleteBox
AutoComplete_OnEvent(AutoCompleteBox, "GUILD_ROSTER_UPDATE", true)
_G.self = originalSelf

A_Admin.SetGameRule("GuildsDisabled", nil)
C_GuildInfo.GuildRoster = originalRoster

expect(rosterCalls == 1, "GuildsDisabled must suppress the roster request")
expect(AutoCompleteBox:IsEventRegistered("GUILD_ROSTER_UPDATE"),
       "GuildsDisabled short-circuit must leave GUILD_ROSTER_UPDATE registered")

return table.concat(failures, "\n")
"#;

post_wrath_ui_fixture! {
/// VERIFIED: clean room answer 338. Blizzard_AutoComplete writes `self:UnRegisterEvent`, and no client
/// has that name.
#[test]
fn the_guild_roster_update_of_auto_complete_requests_the_roster_and_ends_in_the_stock_error() {
    common::with_perf_lock(|| {
        common::with_timeout(240, || {
            with_blizzard_addon_smoke_shape(&[ROOT], &[], |env, loaded| {
                assert!(
                    loaded.iter().any(|name| name == ROOT),
                    "`{ROOT}` must load before AutoComplete guild roster handling can be checked. \
                     Loaded set: {loaded:?}"
                );

                let failures: String = env
                    .eval(GUILD_ROSTER_PROBE_LUA)
                    .expect("AutoComplete guild roster probe should run");
                assert!(
                    failures.is_empty(),
                    "`{ROOT}` guild roster mismatches:\n{failures}"
                );
            });
        });
    });
}
}
