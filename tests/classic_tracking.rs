//! Minimap tracking with the original minimap frames of Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// The seeded paladin knows Sense Undead.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn a_cast_tracking_spell_shows_the_minimap_button_until_a_right_click() {
    let env = classic_env();
    run(
        &env,
        r#"
        assert(C_Minimap.GetNumTrackingTypes() == 1, C_Minimap.GetNumTrackingTypes())
        assert(GetTrackingTexture() == nil and not MiniMapTracking:IsShown())

        CastSpellByID(5502)
        assert(MiniMapTracking:IsShown())
        assert(C_Minimap.GetTrackingInfo(1).active)
        GameTooltip:Hide()
        MiniMapTracking:GetScript('OnEnter')(MiniMapTracking)
        assert(GameTooltip:IsShown() and select(2, GameTooltip:GetSpell()) == 5502)

        MiniMapTracking:GetScript('OnMouseUp')(MiniMapTracking, 'RightButton')
        assert(GetTrackingTexture() == nil and not MiniMapTracking:IsShown())
        "#,
    );
}

/// A druid knows Track Humanoids, the tracking spell of the Mists tables.
#[cfg(feature = "client-mists")]
#[test]
fn a_menu_row_turns_a_known_tracking_spell_on_and_off() {
    let env = classic_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerClass(11)
        assert(C_Minimap.GetNumTrackingTypes() == 1, C_Minimap.GetNumTrackingTypes())
        local row = C_Minimap.GetTrackingInfo(1)
        assert(row.spellID == 5225 and row.type == 'spell' and row.active == false)

        C_Minimap.SetTracking(1, true)
        assert(C_Minimap.GetTrackingInfo(1).active)
        assert(GetTrackingTexture() == row.texture)
        C_Minimap.SetTracking(1, false)
        assert(GetTrackingTexture() == nil)

        C_Minimap.SetTracking(1, true)
        C_Minimap.ClearAllTracking()
        assert(not C_Minimap.GetTrackingInfo(1).active)

        -- Another class has no row.
        A_Admin.SetPlayerClass(8)
        assert(C_Minimap.GetNumTrackingTypes() == 0 and C_Minimap.GetTrackingInfo(1) == nil)
        "#,
    );
}

/// The class that the test tracks with and its tracking spell.
const TRACKER: (u32, u32) = if cfg!(feature = "client-mists") {
    (11, 5225)
} else {
    (2, 5502)
};

/// Only the Era and Anniversary minimap button hides without a tracking spell.
#[test]
fn a_lost_tracking_spell_sends_one_change_notice() {
    let env = classic_env();
    let (class, spell) = TRACKER;
    let button = !cfg!(feature = "client-mists");
    run(
        &env,
        &format!(
            r#"
            local class, spell, button = {class}, {spell}, {button}
            local notices = 0
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('MINIMAP_UPDATE_TRACKING')
            listener:SetScript('OnEvent', function() notices = notices + 1 end)
            local function lose(change)
                C_Minimap.SetTracking(1, true)
                assert(GetTrackingTexture())
                notices = 0
                change()
                assert(notices == 1, notices)
                assert(GetTrackingTexture() == nil)
                assert(not button or not MiniMapTracking:IsShown())
            end

            A_Admin.SetPlayerClass(class)
            lose(function() A_Admin.UnlearnSpell(spell) end)
            A_Admin.LearnSpell(spell)
            assert(GetTrackingTexture() == nil, 'a relearned spell stays off')
            lose(function() A_Admin.SetPlayerClass(8) end)

            notices = 0
            A_Admin.SetPlayerClass(8)
            A_Admin.UnlearnSpell(spell)
            assert(notices == 0, notices)
            "#
        ),
    );
}
