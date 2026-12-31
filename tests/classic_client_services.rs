//! Client services that Mists, Era and Anniversary have, although their content comes later:
//! housing and bounty sets. They answer with their empty state.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{SpellFlyoutInfo, SpellFlyoutSlot};
use wow_ui_sim::lua_api::state_types::CollectionAction;

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn housing_requests_answer_without_houses() {
    let env = classic_env();
    run(
        &env,
        r#"
        answers = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("PLAYER_HOUSE_LIST_UPDATED")
        listener:RegisterEvent("NEIGHBORHOOD_LIST_UPDATED")
        listener:SetScript("OnEvent", function(_, event, ...) answers[event] = {...} end)
        C_Housing.GetPlayerOwnedHouses()
        C_Housing.HouseFinderRequestNeighborhoods()
        assert(next(answers) == nil, "the server answers later")
        "#,
    );
    env.process_timers().unwrap();
    run(
        &env,
        r#"
        assert(#answers.PLAYER_HOUSE_LIST_UPDATED[1] == 0)
        local result, rows = unpack(answers.NEIGHBORHOOD_LIST_UPDATED)
        assert(result == Enum.HousingResult.NeighborhoodNotFound and #rows == 0)
        assert(C_Housing.GetCurrentHouseInfo() == nil)
        C_Housing.StartTutorial()
        "#,
    );
}

/// The stock map helper asks each continent above the map for its bounty set.
#[test]
fn a_map_has_no_related_bounty_zones() {
    let env = classic_env();
    run(
        &env,
        r#"
        local asked = 0
        hooksecurefunc(C_Map, "GetBountySetIDForMap", function() asked = asked + 1 end)
        local zone = C_Map.GetBestMapForUnit("player")
        assert(#MapUtil.GetRelatedBountyZoneMaps(zone) == 0)
        assert(asked > 0, "the zone is on a continent")
        "#,
    );
}

/// The glow of a spell shows on the button of the flyout that has the spell.
#[test]
fn a_spell_glow_shows_on_the_button_of_its_flyout() {
    let env = classic_env();
    {
        let mut state = env.state().borrow_mut();
        let slot = SpellFlyoutSlot {
            spell_id: 688,
            is_known: true,
            ..Default::default()
        };
        let flyout = SpellFlyoutInfo {
            slots: vec![slot],
            ..Default::default()
        };
        state.spell_flyouts.insert(10, flyout);
        state
            .action_collections
            .insert(1, CollectionAction::Flyout(10));
    }
    run(
        &env,
        r#"
        local button = ActionButton1
        local function Glow(event, spellID) button:OnEvent(event, spellID) end
        Glow("SPELL_ACTIVATION_OVERLAY_GLOW_SHOW", 697)
        assert(not ActionButtonSpellAlertManager:HasAlert(button), "not a spell of the flyout")
        Glow("SPELL_ACTIVATION_OVERLAY_GLOW_SHOW", 688)
        assert(ActionButtonSpellAlertManager:HasAlert(button))
        Glow("SPELL_ACTIVATION_OVERLAY_GLOW_HIDE", 688)
        assert(not ActionButtonSpellAlertManager:HasAlert(button))
        "#,
    );
}
