#![cfg(feature = "client-wowforever")]
//! Forever original QueueStatusFrame lobby queue consumer (F31-1).
//!
//! Preservation label: no failure observed at 79891d77a604; this pins the
//! runtime-selected Forever consumer (Mainline QueueStatusFrame.lua via the
//! Camelot TOC) against host-supplied lobby snapshots. It does not claim
//! secret toggles or server settlement, which remain UNKNOWN.

use crate::common::forever_game_env;
use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_QueueStatusFrame'), 'original consumer loaded')
assert(type(QueueStatusFrame) == 'table' and QueueStatusFrame.Update ~= nil, 'original Update')
local playlist, states = Enum.PartyPlaylistEntry, Enum.PlunderstormQueueState
local function supply(enabled, entry, state, start, active)
    A_Admin.SetMainlineLobbyQueueEnabled(enabled)
    A_Admin.SetMainlineLobbyQueueDetails(entry, state, start, active)
end
local function plunder_entries()
    local found = {}
    for entry in QueueStatusFrame.statusEntriesPool:EnumerateActive() do
        if entry.Title:GetText() == WOW_LABS_PLUNDERSTORM_CATEGORY then
            found[#found + 1] = entry
        end
    end
    return found
end
local function leave_button()
    local description = MenuUtil.CreateRootMenuDescription(
        MenuVariants.GetDefaultContextMenuMixin())
    QueueStatusDropdown_AddPlunderstormButtons(description)
    local button
    for _, row in description:EnumerateElementDescriptions() do
        if MenuUtil.GetElementText(row) == WOW_LABS_LEAVE_QUEUE then button = row end
    end
    return button
end
local abandoned
local observer = CreateFrame('Frame')
observer:RegisterEvent('LOBBY_MATCHMAKER_QUEUE_ABANDONED')
observer:SetScript('OnEvent', function() abandoned = true end)
"#;

#[test]
fn original_queue_frame_displays_each_supplied_lobby_snapshot() {
    let env = forever_game_env();
    assert_queue_displays(&env);
}

fn assert_queue_displays(env: &WowLuaEnv) {
    let script = format!(
        r#"{SETUP}
for _, row in ipairs({{
    {{playlist.SoloGameMode, FRONT_END_LOBBY_SOLOS, states.Proposed,
        QUEUED_STATUS_PROPOSAL, 30}},
    {{playlist.DuoGameMode, FRONT_END_LOBBY_DUOS, states.Suspended,
        QUEUED_STATUS_SUSPENDED, 120}},
}}) do
    supply(true, row[1], row[3], row[5], true)
    QueueStatusFrame:Update()
    local entries = plunder_entries()
    assert(#entries == 1, 'exactly one Plunderstorm entry while queued')
    local entry = entries[1]
    assert(entry.Title:GetText() == WOW_LABS_PLUNDERSTORM_CATEGORY)
    assert(entry.SubTitle:GetText() == row[2], 'subtitle follows supplied playlist')
    assert(entry.Status:GetText() == row[4], 'status follows supplied queue state')
    assert(entry.queuedTime == row[5], 'entry stores the supplied start time')
end
supply(false, playlist.SoloGameMode, states.Proposed, 30, false)
QueueStatusFrame:Update()
assert(#plunder_entries() == 0, 'no Plunderstorm entry once membership clears')
"#
    );
    env.exec(&script).unwrap();
}

#[test]
fn original_queue_menu_abandon_follows_the_game_rule_toggle() {
    let env = forever_game_env();
    assert_menu_abandon(&env);
}

fn assert_menu_abandon(env: &WowLuaEnv) {
    assert_enabled_abandon(env);
    assert_disabled_abandon(env);
}

fn assert_enabled_abandon(env: &WowLuaEnv) {
    let script = format!(
        r#"{SETUP}
supply(true, playlist.SoloGameMode, states.Proposed, 30, true)
QueueStatusFrame:Update()
assert(#plunder_entries() == 1, 'queued before enabled abandon')
local button = leave_button()
assert(button ~= nil, 'original menu builds the leave-queue button')
assert(button:IsEnabled(), 'menu button carries no enable predicate')
abandoned = nil
assert(button:Pick(MenuInputContext.MouseButton, 'LeftButton'))
assert(abandoned, 'enabled abandon emits the abandoned event')
assert(not C_LobbyMatchmakerInfo.IsInQueue(), 'enabled abandon clears membership')
assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == states.None)
assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 30, 'start time retained')
QueueStatusFrame:Update()
assert(#plunder_entries() == 0, 'no entry after enabled abandon')
"#
    );
    env.exec(&script).unwrap();
}

fn assert_disabled_abandon(env: &WowLuaEnv) {
    let script = format!(
        r#"{SETUP}
supply(false, playlist.DuoGameMode, states.Suspended, 120, true)
QueueStatusFrame:Update()
assert(#plunder_entries() == 1, 'queued before disabled abandon')
local button = leave_button()
assert(button ~= nil and button:IsEnabled(), 'disabled toggle leaves button enabled')
abandoned = nil
assert(button:Pick(MenuInputContext.MouseButton, 'LeftButton'))
assert(not abandoned, 'disabled abandon emits no abandoned event')
assert(C_LobbyMatchmakerInfo.IsInQueue(), 'disabled abandon retains membership')
assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == states.Suspended)
assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 120, 'start time retained')
QueueStatusFrame:Update()
assert(#plunder_entries() == 1, 'entry remains after disabled abandon')
"#
    );
    env.exec(&script).unwrap();
}
