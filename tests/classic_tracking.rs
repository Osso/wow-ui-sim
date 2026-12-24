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
