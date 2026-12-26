#![cfg(feature = "client-wrath")]
use crate::wrath_legacy_lod_apis::original_lines;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn arrow_original_49_and_lazy_children() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("BattlefieldMinimap = CreateFrame('Frame', 'BattlefieldMinimap'); WorldMapParty1 = CreateFrame('Frame', 'WorldMapParty1')").unwrap();
    env.exec(&original_lines("Blizzard_BattlefieldMinimap", 38, 55))
        .unwrap();
    env.exec(r#"
        BattlefieldMinimap_OnLoad(BattlefieldMinimap)
        assert(PlayerMiniArrowFrame:GetObjectType() == 'Model')
        assert(PlayerMiniArrowFrame:GetModel() == 'MinimapArrow.mdx')
        assert(PlayerMiniArrowEffectFrame:GetObjectType() == 'Model')
        assert(PlayerMiniArrowFrame:GetParent() == BattlefieldMinimap)
        assert(PlayerMiniArrowEffectFrame:GetParent() == BattlefieldMinimap)
        local arrow, effect = PlayerMiniArrowFrame, PlayerMiniArrowEffectFrame
        local other = CreateFrame('Frame')
        assert(select('#', CreateMiniWorldMapArrowFrame(other)) == 0)
        assert(arrow == PlayerMiniArrowFrame and effect == PlayerMiniArrowEffectFrame)
        assert(arrow:GetParent() == BattlefieldMinimap and effect:GetParent() == BattlefieldMinimap)
        local cases = {
            {false, 'Usage: CreateMiniWorldMapArrowFrame(parent)'},
            {{}, "CreateMiniWorldMapArrowFrame(): Couldn't find 'this' in parent object"},
            {BattlefieldMinimap:CreateTexture(), 'CreateMiniWorldMapArrowFrame(): Wrong object type, expected frame'},
        }
        assert(not pcall(CreateMiniWorldMapArrowFrame))
        for _, case in ipairs(cases) do
            local ok, err = pcall(CreateMiniWorldMapArrowFrame, case[1])
            assert(not ok and string.find(err, case[2], 1, true), tostring(err))
        end
    "#).unwrap();
}

#[test]
fn a_reload_creates_the_minimap_arrows_again() {
    let mut env = WowLuaEnv::new().unwrap();
    let create = "CreateMiniWorldMapArrowFrame(CreateFrame('Frame'))";
    env.exec(create).unwrap();

    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    env.exec(create).unwrap();

    env.exec(
        "assert(PlayerMiniArrowFrame:GetObjectType() == 'Model' and PlayerMiniArrowEffectFrame)",
    )
    .expect("the new environment has both arrows");
}
