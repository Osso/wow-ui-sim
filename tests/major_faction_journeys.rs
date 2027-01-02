#[cfg(feature = "client-retail")]
use crate::common;
#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
const SUPPLY_JOURNEY_FLAGS: &str = r#"
A_Admin.SetMajorFactionJourneyFlags(2710, true, false)
A_Admin.SetMajorFactionJourneyFlags(2696, true, true)
A_Admin.SetMajorFactionJourneyFlags(2704, false, false)
assert(C_MajorFactions.ShouldDisplayMajorFactionAsJourney(2710),
    "supplied journey display flag should be true")
assert(C_MajorFactions.ShouldDisplayMajorFactionAsJourney(2696),
    "second supplied journey display flag should be true")
assert(not C_MajorFactions.ShouldUseJourneyRewardTrack(2710),
    "first supplied faction should use the renown track")
assert(C_MajorFactions.ShouldUseJourneyRewardTrack(2696),
    "second supplied faction should use the Journey reward track")
"#;

#[cfg(feature = "client-retail")]
const ASSERT_JOURNEY_CARDS: &str = r#"
local journeys = EncounterJournal.JourneysFrame
journeys:Refresh()
local journeyIDs, renownIDs = {}, {}
for _, data in journeys.dataProvider:EnumerateEntireRange() do
    if data.factionID then
        local ids = data.isRenownJourney and renownIDs or journeyIDs
        ids[#ids + 1] = data.factionID
    end
end
table.sort(journeyIDs)
table.sort(renownIDs)
assert(#journeyIDs == 2 and journeyIDs[1] == 2696 and journeyIDs[2] == 2710,
    string.format("Journey cards must include only supplied Journey factions: count=%d ids=%s",
        #journeyIDs, table.concat(journeyIDs, ",")))
assert(#renownIDs == 2 and renownIDs[1] == 2699 and renownIDs[2] == 2704,
    string.format("non-Journey factions must remain renown cards: count=%d ids=%s",
        #renownIDs, table.concat(renownIDs, ",")))
"#;

#[cfg(feature = "client-retail")]
const ASSERT_REWARD_TRACKS: &str = r#"
local journeys = EncounterJournal.JourneysFrame
local progress = journeys.JourneyProgress
progress.majorFactionData = C_MajorFactions.GetMajorFactionData(2710)
progress:SetupRewardTrack()
local renownTrack = progress.track
progress.majorFactionData = C_MajorFactions.GetMajorFactionData(2696)
progress:SetupRewardTrack()
assert(renownTrack == progress.RenownTrackFrame,
    "first faction should use the renown track")
assert(progress.track == progress.EncounterRewardProgressFrame,
    "second faction should use the journey reward track")
assert(renownTrack ~= progress.track,
    "supplied factions must select different reward-track branches")
"#;

#[cfg(feature = "client-retail")]
#[test]
fn journeys_refresh_and_reward_track_follow_supplied_faction_flags() {
    let env = load_journeys_env();
    supply_journey_flags(&env);
    assert_journey_card_selection(&env);
    assert_reward_track_selection(&env);
}

#[cfg(feature = "client-retail")]
fn load_journeys_env() -> WowLuaEnv {
    let ui = common::blizzard_addon_harness::blizzard_ui_dir();
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    common::panel_fixtures::seed_addon_search_paths(&env);
    common::panel_fixtures::load_panel_addons(&env);
    let loaded = common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_EncounterJournal"],
        &[],
    );
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_EncounterJournal")
    );
    common::panel_fixtures::fire_startup_events(&env);
    env
}

#[cfg(feature = "client-retail")]
fn supply_journey_flags(env: &WowLuaEnv) {
    env.exec(SUPPLY_JOURNEY_FLAGS)
        .expect("Journey policy inputs should be accepted");
}

#[cfg(feature = "client-retail")]
fn assert_journey_card_selection(env: &WowLuaEnv) {
    env.exec(ASSERT_JOURNEY_CARDS)
        .expect("Journey refresh should render supplied faction flags");
}

#[cfg(feature = "client-retail")]
fn assert_reward_track_selection(env: &WowLuaEnv) {
    env.exec(ASSERT_REWARD_TRACKS)
        .expect("Journey progress should select each supplied reward track");
}

#[cfg(feature = "client-retail")]
#[test]
fn shipped_journeys_show_delve_and_prey_encounter_cards() {
    let env = load_journeys_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        ToggleEncounterJournal()
        EncounterJournal.JourneysTab:Click()
        local journeys = EncounterJournal.JourneysFrame
        journeys:Refresh()
        local list = journeys.JourneysList
        list:ScrollToEnd(ScrollBoxConstants.UpdateImmediately)
        for _, case in ipairs({{2796, 'Delves: Season 2', 3}, {2808, "Preyhunter's Journey", 4}}) do
            local card = list:FindFrameByPredicate(function(button, data)
                return data.factionID == case[1]
            end)
            assert(card and card:IsVisible(), case[2] .. ' card missing')
            assert(card.JourneyCardName:GetText() == case[2])
            assert(card.JourneyCardLevel:GetText() == JOURNEYS_LEVEL_LABEL:format(case[3], 10))
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn the_companion_button_of_the_delves_journey_opens_its_window(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    let errors = env.state().borrow().lua_errors.len();
    env.exec(
        r#"
        C_AddOns.LoadAddOn('Blizzard_EncounterJournal')
        C_AddOns.LoadAddOn('Blizzard_DelvesCompanionConfiguration')
        ToggleEncounterJournal()
        EncounterJournal.JourneysTab:Click()
        local journeys = EncounterJournal.JourneysFrame
        journeys:ResetView(nil, 2796)
        local button = journeys.JourneyProgress.DelvesCompanionConfigurationFrame.CompanionConfigBtn
        assert(button:IsVisible() and button:IsEnabled(), 'companion button')
        assert(button.CompanionName:GetText() == 'Valeera Sanguinar', button.CompanionName:GetText())
        button:Click()
        local window = DelvesCompanionConfigurationFrame
        assert(window:IsVisible(), 'companion window')
        assert(window.CompanionInfoFrame.CompanionName:GetText() == 'Valeera Sanguinar')
        assert(window.companionLevel == 20, window.companionLevel)
        assert(window.CompanionSlots.CompanionFlavorSlot:IsShown(), 'poison slot of season 5')
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    assert!(state.lua_errors[errors..].is_empty(), "{:?}", &state.lua_errors[errors..]);
}
}
