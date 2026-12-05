//! Supplied eligibility through the selected generic ItemUtil, not the upgrade window.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use std::path::Path;
use wow_ui_sim::loader::find_toc_file;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

// Pinned ItemUpgradeDocumentation.lua: R/P/F11–24; M/E/A11–23.
// Generic ItemUtil calls: R147, P/F217, M/E/A142 (rechecked 2026-10-26).
const ITEM_UTIL_SETUP: &str = r#"
        local info = debug.getinfo(ItemButtonUtil.GetItemContextMatchResultForItem, 'S')
        local suffix = 'Blizzard_FrameXMLUtil/ItemUtil.lua'
        local source = info.source:gsub('\\', '/')
        assert(info.what == 'Lua' and source:sub(-#suffix) == suffix, 'generic consumer provenance')
        print('generic ItemUtil provenance', source, info.linedefined, info.lastlinedefined)
        -- Context input only. Era/Anniversary do not select an upgrade window.
        -- No Blizzard function is replaced and no upgrade-window behavior is claimed.
        assert(not ItemUpgradeFrame, 'closure must not load the upgrade window')
        ItemUpgradeFrame = CreateFrame('Frame', nil, UIParent)
        ItemUpgradeFrame:Show()
        assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.UpgradableItem)
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 6948, 1)
        A_Admin.AddBagItem(0, 2, 19019, 1)
        firstLocation = ItemLocation:CreateFromBagAndSlot(0, 1)
        secondLocation = ItemLocation:CreateFromBagAndSlot(0, 2)
        equipmentLocation = ItemLocation:CreateFromEquipmentSlot(16)
        function CheckUpgrade(location, expected)
            assert(C_Item.DoesItemExist(location), 'fixture location must resolve')
            local results = ItemButtonUtil.ItemContextMatchResult
            local result = ItemButtonUtil.GetItemContextMatchResultForItem(location)
            assert(result == (expected and results.Match or results.Mismatch), 'original ItemUtil supplied match')
            local function checkResult(...)
                assert(select('#', ...) == 1 and type((...)) == 'boolean', 'documented boolean arity')
                assert((...) == expected, 'supplied direct eligibility')
            end
            checkResult(C_ItemUpgrade.CanUpgradeItem(location))
        end
        function CheckUpgradeDefault(location)
            local function checkResult(...)
                assert(select('#', ...) == 1 and (...) == false, 'unsupplied location defaults to false')
            end
            checkResult(C_ItemUpgrade.CanUpgradeItem(location))
        end
        function CheckUpgradeInvalid(location)
            local ok, reason = pcall(C_ItemUpgrade.CanUpgradeItem, location)
            assert(not ok and tostring(reason):find('itemLocation must be', 1, true), tostring(reason))
        end
    "#;

fn load_original_item_util() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    verify_item_util_toc(&ui);
    let env = new_blizzard_addon_env(&ui);
    seed_item_util_inventory_inputs(&env);
    load_item_util_addons(&env, &ui);
    assert_original_item_util_fixture(&env);
    env
}

fn verify_item_util_toc(ui: &Path) {
    let toc_path = find_toc_file(&ui.join("Blizzard_FrameXMLUtil")).unwrap();
    let toc = TocFile::from_file(&toc_path).unwrap();
    assert!(toc.allows_screen(ScreenKind::Game));
    assert!(!toc.is_game_type_restricted());
    assert!(toc.files.iter().any(|entry| entry == "ItemUtil.lua"));
    eprintln!(
        "selected generic ItemUtil: {} {:?}",
        toc_path.display(),
        toc.metadata
    );
}

fn seed_item_util_inventory_inputs(env: &WowLuaEnv) {
    // Explicit scenario count/mode evidence; this is not a native default.
    let mut sim = env.state().borrow_mut();
    sim.r88s_inventory_inputs.inventory_count = Some(105);
    sim.r88s_inventory_inputs.inventory_mode_active = Some(false);
}

fn load_item_util_addons(env: &WowLuaEnv, ui: &Path) {
    let loaded = load_blizzard_addon_closure_into_env(
        env,
        ui,
        &["Blizzard_ObjectAPI", "Blizzard_FrameXMLUtil"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_FrameXMLUtil"));
    eprintln!(
        "unfiltered closure diagnostics: {:?}",
        env.state().borrow().lua_errors
    );
}

fn assert_original_item_util_fixture(env: &WowLuaEnv) {
    env.exec(ITEM_UTIL_SETUP)
        .expect("original generic consumer and real two-location fixture");
}

#[test]
fn original_item_util_tracks_supplied_eligibility_movement_removal_and_isolation() {
    crate::common::with_timeout(90, || {
        let first = load_original_item_util();
        let second = load_original_item_util();
        first.exec(r#"
            A_Admin.SetItemUpgradeEligibility(firstLocation, true)
            A_Admin.SetItemUpgradeEligibility(secondLocation, false)
            CheckUpgrade(firstLocation, true)
            CheckUpgrade(secondLocation, false)
            A_Admin.SetItemUpgradeEligibility(firstLocation, false)
            A_Admin.SetItemUpgradeEligibility(secondLocation, true)
            CheckUpgrade(firstLocation, false)
            CheckUpgrade(secondLocation, true)
            -- Swap two different items through the real cursor path.
            C_Container.PickupContainerItem(0, 1)
            C_Container.PickupContainerItem(0, 2)
            C_Container.PickupContainerItem(0, 1)
            CheckUpgrade(firstLocation, true)
            CheckUpgrade(secondLocation, false)
            -- Bag -> equipment -> bag retains the observation, not slot policy.
            C_Container.PickupContainerItem(0, 1)
            PickupInventoryItem(16)
            C_Container.PickupContainerItem(0, 1)
            CheckUpgrade(equipmentLocation, true)
            PickupInventoryItem(16)
            C_Container.PickupContainerItem(0, 3)
            movedLocation = ItemLocation:CreateFromBagAndSlot(0, 3)
            CheckUpgrade(movedLocation, true)
            A_Admin.RemoveBagItem(0, 3)
            assert(ItemButtonUtil.GetItemContextMatchResultForItem(movedLocation) == ItemButtonUtil.ItemContextMatchResult.DoesNotApply)
            CheckUpgradeDefault(movedLocation)
            A_Admin.AddBagItem(0, 3, 19019, 1)
            CheckUpgradeDefault(movedLocation)
            A_Admin.SetItemUpgradeEligibility(movedLocation, false)
            CheckUpgrade(movedLocation, false)
            A_Admin.ClearItemUpgradeEligibility(movedLocation)
            CheckUpgradeDefault(movedLocation)
            A_Admin.ClearItemUpgradeEligibility()
            CheckUpgradeDefault(secondLocation)
            A_Admin.SetItemUpgradeEligibility(secondLocation, true)
            A_Admin.RemoveBagItem(0, 1)
            C_Container.PickupContainerItem(0, 2)
            PutItemInBackpack()
            CheckUpgrade(firstLocation, true)
            C_Container.PickupContainerItem(0, 1)
            DeleteCursorItem()
            A_Admin.AddBagItem(0, 1, 6948, 1)
            CheckUpgradeDefault(firstLocation)
            A_Admin.SetItemUpgradeEligibility(firstLocation, true)
            CheckUpgrade(firstLocation, true)
        "#).expect("supplied location eligibility must drive original ItemUtil through lifecycle");
        second
            .exec(
                r#"
            CheckUpgradeDefault(firstLocation)
            A_Admin.SetItemUpgradeEligibility(firstLocation, false)
            A_Admin.SetItemUpgradeEligibility(secondLocation, true)
            CheckUpgrade(firstLocation, false)
            CheckUpgrade(secondLocation, true)
        "#,
            )
            .expect("second environment has independent supplied eligibility");
        first
            .exec("CheckUpgrade(firstLocation, true); CheckUpgradeDefault(secondLocation)")
            .unwrap();
        second.exec(r#"
            A_Admin.SetItemUpgradeEligibility(firstLocation, true)
            CheckUpgrade(firstLocation, true)
            A_Admin.RemoveBagItem(0, 1)
            assert(ItemButtonUtil.GetItemContextMatchResultForItem(firstLocation) == ItemButtonUtil.ItemContextMatchResult.DoesNotApply)
        "#).expect("second environment changes and removes its own observation");
        first.exec("CheckUpgrade(firstLocation, true)").unwrap();
        assert!(first.state().borrow().lua_errors.is_empty());
        assert!(second.state().borrow().lua_errors.is_empty());
    });
}

#[test]
fn item_upgrade_uses_shared_r88s_item_location_resolution() {
    crate::common::with_timeout(90, || {
        let env = load_original_item_util();
        env.exec(
            r#"
            A_Admin.SetItemUpgradeEligibility(firstLocation, true)
            local fractionalBag = {bagID = 0.9, slotIndex = 1.9}
            assert(ItemButtonUtil.GetItemContextMatchResultForItem(fractionalBag)
                == ItemButtonUtil.ItemContextMatchResult.Match)

            local numericBag = {bagID = '0.9', slotIndex = '1.9'}
            A_Admin.SetItemUpgradeEligibility(numericBag, true)
            assert(C_ItemUpgrade.CanUpgradeItem(numericBag) == true)

            A_Admin.EquipItem(101, 19019)
            local negativeBag = {bagID = '-2.9', slotIndex = '1.9'}
            A_Admin.SetItemUpgradeEligibility(negativeBag, true)
            assert(C_ItemUpgrade.CanUpgradeItem(negativeBag) == true)

            A_Admin.EquipItem(16, 19019)
            local equipmentFirst = {equipmentSlotIndex = '16.9', bagID = 0, slotIndex = 1}
            A_Admin.SetItemUpgradeEligibility(equipmentFirst, true)
            assert(C_ItemUpgrade.CanUpgradeItem(equipmentFirst) == true)
            assert(ItemButtonUtil.GetItemContextMatchResultForItem(equipmentFirst)
                == ItemButtonUtil.ItemContextMatchResult.Match)
        "#,
        )
        .expect("ItemUpgrade uses the shared R88s location reader");
    });
}

#[test]
fn item_upgrade_unknown_inventory_count_returns_false_through_item_util() {
    crate::common::with_timeout(90, || {
        let env = load_original_item_util();
        env.exec(
            r#"
            A_Admin.EquipItem(7, 19019)
            unknownInventoryLocation = ItemLocation:CreateFromEquipmentSlot(7)
            A_Admin.SetItemUpgradeEligibility(unknownInventoryLocation, true)
        "#,
        )
        .expect("seed the original ItemUtil path with supplied eligibility");
        env.state()
            .borrow_mut()
            .r88s_inventory_inputs
            .inventory_count = None;
        env.exec(
            r#"
            assert(ItemButtonUtil.GetItemContextMatchResultForItem(unknownInventoryLocation)
                == ItemButtonUtil.ItemContextMatchResult.Mismatch)
            assert(C_ItemUpgrade.CanUpgradeItem(unknownInventoryLocation) == false)
        "#,
        )
        .expect("unknown inventory bounds must reject without changing the boolean API");
    });
}

#[test]
fn item_upgrade_unsupplied_locations_default_false_and_invalid_inputs_error() {
    crate::common::with_timeout(90, || {
        let env = load_original_item_util();
        env.exec(r#"
            CheckUpgradeDefault(firstLocation)
            CheckUpgradeDefault(ItemLocation:CreateFromBagAndSlot(0, 9))
            CheckUpgradeInvalid({itemID = 19019})
            CheckUpgradeInvalid(nil)
            CheckUpgradeInvalid('not a location')
            local ok = pcall(A_Admin.SetItemUpgradeEligibility, ItemLocation:CreateFromBagAndSlot(0, 9), true)
            assert(not ok, 'admin cannot supply an absent item')
            A_Admin.SetItemUpgradeEligibility(firstLocation, true)
            CheckUpgrade(firstLocation, true)
            A_Admin.AddBagItem(0, 1, 6948, 1)
            CheckUpgradeDefault(firstLocation)
            A_Admin.SetItemUpgradeEligibility(firstLocation, false)
            CheckUpgrade(firstLocation, false)
            A_Admin.ClearBags()
            CheckUpgradeDefault(firstLocation)
            A_Admin.AddBagItem(0, 1, 6948, 1)
            CheckUpgradeDefault(firstLocation)
            A_Admin.ClearBags()
            A_Admin.EquipItem(16, 19019)
            A_Admin.SetItemUpgradeEligibility(equipmentLocation, true)
            CheckUpgrade(equipmentLocation, true)
            A_Admin.UnequipItem(16)
            CheckUpgradeDefault(equipmentLocation)
            A_Admin.EquipItem(16, 19019)
            CheckUpgradeDefault(equipmentLocation)
        "#).expect("unsupplied locations use the best-guess false default");
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_upgrade_window_uses_distinct_selected_previews() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(FOREVER_UPGRADE_WINDOW).unwrap();
}

#[cfg(feature = "client-wowforever")]
const FOREVER_UPGRADE_WINDOW: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetItemLocationInputs(16, false, {})
    local function hasLine(tooltip, text)
        for i = 1, tooltip:NumLines() do
            local line = _G[tooltip:GetName() .. 'TextLeft' .. i]
            if line and line:GetText() and line:GetText():find(text, 1, true) then return true end
        end
        return false
    end
    for _, data in ipairs({{19019,200,4,false,111,122,300},{6948,210,6,true,222,244,400}}) do
        local id,level,increment,bound,effect,upgraded,pvp=unpack(data)
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.ItemUpgrade)
        local f = assert(ItemUpgradeFrame)
        assert(f:IsVisible(), 'original upgrade panel did not open')
        A_Admin.AddBagItem(0,2,id,1)
        local preview = ([==[{"currentItemLevel":%d,"isPvpItemLevel":false,"isBound":%s,"effects":[["Increases power by %d","Increases power by %d"]],"pvpLevels":[%d,%d],"info":{"iconID":135349,"name":"Preview %d","itemUpgradeable":true,"displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,"minItemLevel":%d,"maxItemLevel":%d,"upgradeCostTypesForSeason":[],"upgradeLevelInfos":[{"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},{"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":%d,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}]}}]==]):format(level,tostring(bound),effect,upgraded,pvp,pvp+increment,id,level,level+increment,increment)
        A_Admin.SetItemUpgradePreview(id,preview)
        A_Admin.SetItemUpgradeEligibility(ItemLocation:CreateFromBagAndSlot(0,2),true)
        C_Container.PickupContainerItem(0,2)
        assert(select(2,GetCursorInfo())==id)
        f.UpgradeItemButton:Click('LeftButton')
        assert(not GetCursorInfo() and C_Container.GetContainerItemID(0,2)==id)
        assert(f.ItemInfo.ItemName:GetText():find('Preview '..id,1,true))
        local tip=f.LeftItemPreviewFrame
        assert(tip:IsShown() and hasLine(tip, ITEM_UPGRADE_ITEM_LEVEL_STAT_FORMAT:format(level)))
        assert(hasLine(tip, 'Increases power by '..effect), 'current effect missing')
        assert(hasLine(tip, PVP_ITEM_LEVEL_TOOLTIP:format(pvp)), 'current PvP level missing')
        local nextTip=f.RightItemPreviewFrame
        assert(hasLine(nextTip, tostring(upgraded)), 'upgraded effect missing')
        assert(hasLine(nextTip, PVP_ITEM_LEVEL_TOOLTIP:format(pvp+increment)), 'upgraded PvP level missing')
        assert(f.UpgradeButton:IsEnabled())
        f.UpgradeButton:Click()
        local popup=assert(StaticPopup_FindVisible('CONFIRM_UPGRADE_ITEM'))
        assert(popup.data.link==C_Container.GetContainerItemLink(0,2))
        assert(popup.data.isItemBound==bound)
        popup:GetButton1():Click()
        A_Admin.AdvanceTime(2)
        assert(C_ItemUpgrade.GetItemUpgradeCurrentLevel()==level+increment)
        assert(not f.UpgradeButton:IsEnabled())
        f:Hide()
        assert(not C_ItemUpgrade.GetItemUpgradeItemInfo(), 'closing panel must clear preview')
        A_Admin.RemoveBagItem(0,2)
    end
"#;
