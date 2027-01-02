//! The artifact window opens from an artifact item, with the data of the client tables.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::EquippedItem;

const ASHBRINGER: u32 = 120_978;
const MAIN_HAND: i32 = 16;

fn wear_ashbringer(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let worn = &mut state.player.equipped_items;
    worn.insert(MAIN_HAND, EquippedItem::new(ASHBRINGER));
}

#[test]
fn socketing_an_artifact_shows_its_client_data() {
    let env = WowLuaEnv::new().unwrap();
    wear_ashbringer(&env);
    env.exec(
        r#"
        local events = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('ARTIFACT_UPDATE')
        listener:SetScript('OnEvent', function(_, event, new) events[#events + 1] = new end)
        assert(C_ArtifactUI.GetArtifactInfo() == nil, 'no view')
        assert(select('#', SocketInventoryItem(16)) == 0)
        assert(#events == 1 and events[1] == true, 'event')

        local item, _, name, icon = C_ArtifactUI.GetArtifactInfo()
        assert(item == 120978 and name == 'Ashbringer' and type(icon) == 'number')
        local art = C_ArtifactUI.GetArtifactArtInfo()
        assert(art.titleName == 'Ashbringer' and art.textureKit == 'Artifacts-Paladin')
        assert(C_ArtifactUI.IsViewedArtifactEquipped() and not C_ArtifactUI.IsAtForge())
        assert(C_ArtifactUI.GetTotalPurchasedRanks() == 0)

        local powers = {}
        for _, id in ipairs(C_ArtifactUI.GetPowers()) do powers[id] = C_ArtifactUI.GetPowerInfo(id) end
        assert(powers[1207] == nil, 'flag 8 is hidden')
        assert(powers[40].isStart and powers[40].prereqsMet and powers[40].tier == 1)
        assert(powers[41].spellID == 186941 and powers[41].currentRank == 0 and powers[41].maxRank == 3)
        assert(not powers[41].prereqsMet and powers[40].cost == 100)
        assert(C_ArtifactUI.IsArtifactDisabled(), 'a Legion weapon')
        assert(powers[49].isGoldMedal and powers[1118].isFinal and powers[1561].tier == 2)
        assert(C_ArtifactUI.GetPowerLinks(40)[1] == 1275 and tContains(C_ArtifactUI.GetPowerLinks(1275), 40))

        assert(C_ArtifactUI.GetNumAppearanceSets() == 6)
        local set, setName, _, count = C_ArtifactUI.GetAppearanceSetInfo(1)
        assert(set == 3 and setName == 'Ashbringer' and count == 4)
        local appearance, _, place, unlocked = C_ArtifactUI.GetAppearanceInfo(1, 1)
        assert(appearance == 9 and place == 1 and not unlocked, 'an unlock condition')
        assert(C_ArtifactUI.GetNumRelicSlots() == 2)
        assert(C_ArtifactUI.GetRelicSlotType(1) == 'Holy' and C_ArtifactUI.GetRelicSlotType(2) == 'Fire')

        C_ArtifactUI.Clear()
        assert(C_ArtifactUI.GetArtifactInfo() == nil)
    "#,
    )
    .unwrap();
}

prefork_full_ui_case! {
fn the_artifact_window_opens_from_the_worn_weapon(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    wear_ashbringer(env);
    let errors = env.state().borrow().lua_errors.len();
    env.exec(
        r#"
        SocketInventoryItem(16)
        assert(ArtifactFrame:IsVisible(), 'window')
        local disabled = ArtifactFrame.PerksTab.DisabledFrame
        assert(disabled:IsVisible() and disabled.ArtifactName:GetText() == 'Ashbringer')
    "#,
    )
    .unwrap();
    // The original window fills its powers in the next update.
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local shown = 0
        for button in ArtifactFrame.PerksTab.powerButtonPool:EnumerateActive() do
            if button:IsShown() then shown = shown + 1 end
        end
        assert(shown > 10, 'powers ' .. shown)
        HideUIPanel(ArtifactFrame)
        assert(not ArtifactFrame:IsShown() and C_ArtifactUI.GetArtifactInfo() == nil)
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    assert!(state.lua_errors[errors..].is_empty(), "{:?}", &state.lua_errors[errors..]);
}
}
