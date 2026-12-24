//! Equipment-set locks: derived item locks and supplied observations.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    with_blizzard_addon_startup_shape,
};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::loader::find_toc_file;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

// Pinned EquipmentManagerDocumentation.lua:56-69 (Retail/PTR/Forever),
// :53-65 (Mists): required numeric equipmentSetID -> one non-nil bool.
// PTR re-authentication: declaration remains :56-69, TOC moved to :105.
fn load_equipment_consumer() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let selected = assert_selected_equipment_toc(&ui);
    let env = new_blizzard_addon_env(&ui);
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_FrameXML"], &[]);
    assert!(loaded.iter().any(|name| name == "Blizzard_FrameXML"));
    assert_original_equipment_consumer(&env, selected);
    seed_saved_equipment_fixture(&env);
    env
}

fn assert_selected_equipment_toc(ui: &std::path::Path) -> &'static str {
    let toc_path = find_toc_file(&ui.join("Blizzard_FrameXML")).unwrap();
    let toc = TocFile::from_file(&toc_path).unwrap();
    assert!(toc.allows_screen(ScreenKind::Game));
    assert!(!toc.is_game_type_restricted());
    let selected = if ACTIVE == ClientProfile::Mists {
        "Wrath/EquipmentManager.lua"
    } else {
        "Mainline/EquipmentManager.lua"
    };
    assert!(
        toc.files
            .iter()
            .any(|file| file == std::path::Path::new(selected))
    );
    eprintln!(
        "Selected equipment TOC: {} -> {selected}",
        toc_path.display()
    );
    selected
}

fn assert_original_equipment_consumer(env: &WowLuaEnv, selected: &str) {
    env.exec(&format!(
        r#"
        local info = debug.getinfo(EquipmentManager_EquipSet, 'S')
        local suffix = 'Blizzard_FrameXML/{selected}'
        local source = info.source:gsub('\\', '/')
        assert(info.what == 'Lua' and source:sub(-#suffix) == suffix,
            'must execute the original selected EquipmentManager_EquipSet')
        print('equipment consumer provenance', source, info.linedefined, info.lastlinedefined)
        assert(UnitCastingInfo('player') == nil, 'fixture requires a non-casting player')
        assert(UIErrorsFrame and UIErrorsFrame.AddMessage, 'original rejection message sink')
        "#,
    ))
    .unwrap();
}

fn seed_saved_equipment_fixture(env: &WowLuaEnv) {
    env.state().borrow_mut().player.equipped_items.clear();
    env.exec(SAVED_EQUIPMENT_FIXTURE).unwrap();
}

// A set equips only items that the player carries. Move each worn item into
// a distinct bag slot before replacing equipment with a supplied item.
const SAVED_EQUIPMENT_FIXTURE: &str = r#"
    A_Admin.ClearBags()
    function replaceFixtureHead(itemID, bagSlot)
        PickupInventoryItem(1)
        C_Container.PickupContainerItem(0, bagSlot)
        assert(GetCursorInfo() == nil and C_Container.GetContainerItemID(0, bagSlot))
        A_Admin.EquipItem(1, itemID)
    end
    A_Admin.EquipItem(1, 211995)
    A_Admin.EquipItem(2, 211996)
    C_EquipmentSet.CreateEquipmentSet('Lock fixture', '12345')
    lockSetID = C_EquipmentSet.GetEquipmentSetID('Lock fixture')
    assert(type(lockSetID) == 'number', 'saved numeric set ID')
    replaceFixtureHead(211993, 1)
    equipmentSwaps = 0
    local observer = CreateFrame('Frame')
    observer:RegisterEvent('EQUIPMENT_SWAP_PENDING')
    observer:SetScript('OnEvent', function() equipmentSwaps = equipmentSwaps + 1 end)
"#;

// The preliminary missing-admin RED is input plumbing, not consumer proof.
#[test]
fn equipment_lock_admin_inputs_do_not_equip_items() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.EquipItem(1, 211993); A_Admin.SetEquipmentItemLock(211995, true)")
        .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .equipment_manager
            .item_lock_observations
            .get(&211995),
        Some(&true)
    );
    env.exec(
        "A_Admin.SetEquipmentItemLock(211995, false); A_Admin.SetEquipmentItemLock(211996, true)",
    )
    .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .equipment_manager
            .item_lock_observations
            .get(&211995),
        Some(&false)
    );
    env.exec(
        r#"
        A_Admin.ClearEquipmentItemLock(211995)
        assert(GetInventoryItemID('player', 1) == 211993, 'observations do not equip gear')
        "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    assert!(
        !sim.equipment_manager
            .item_lock_observations
            .contains_key(&211995)
    );
    assert_eq!(
        sim.equipment_manager.item_lock_observations.get(&211996),
        Some(&true)
    );
    assert_eq!(sim.equipment_manager.last_used_set_id, None);
}

#[test]
fn equipment_lock_admin_requires_explicit_boolean() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetEquipmentItemLock(211995, true)
        local attempts = {
            function() A_Admin.SetEquipmentItemLock(211995) end,
            function() A_Admin.SetEquipmentItemLock(211995, nil) end,
            function() A_Admin.SetEquipmentItemLock(211995, 0) end,
            function() A_Admin.SetEquipmentItemLock(211995, 'false') end,
            function() A_Admin.SetEquipmentItemLock(211995, {}) end,
        }
        for _, attempt in ipairs(attempts) do
            local ok, message = pcall(attempt)
            assert(not ok, 'admin must not turn unsupplied or non-boolean data into a lock observation')
            assert(message:find('explicit boolean lock observation', 1, true), message)
        end
        "#,
    )
    .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .equipment_manager
            .item_lock_observations
            .get(&211995),
        Some(&true)
    );
}

#[test]
fn equipment_set_original_equip_set_contract() {
    let env = load_equipment_consumer();
    env.exec(LOCKED_EQUIPMENT_SET)
        .expect("original consumer must reject a supplied locked saved item");
    assert_eq!(
        env.state().borrow().equipment_manager.last_used_set_id,
        None
    );
    env.exec(UNLOCKED_AND_RELOCKED_SET)
        .expect("original consumer must follow unlocked and relocked observations");
    let set_id: i32 = env.eval("return lockSetID").unwrap();
    assert_eq!(
        env.state().borrow().equipment_manager.last_used_set_id,
        Some(set_id)
    );
}

#[test]
fn equipment_set_locks_follow_live_saved_contents() {
    let env = load_equipment_consumer();
    env.exec(LIVE_SAVED_SET_CONTENTS).expect(
        "original consumer joins observations to current saved-set items, not all inventory",
    );
}

const LOCKED_EQUIPMENT_SET: &str = r#"
        A_Admin.SetEquipmentItemLock(211995, true)
        A_Admin.SetEquipmentItemLock(211996, false)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211993,
            'LOCKED: original consumer must not equip the saved item')
        assert(equipmentSwaps == 0, 'LOCKED: no swap may start')
        "#;

const UNLOCKED_AND_RELOCKED_SET: &str = r#"
        A_Admin.SetEquipmentItemLock(211995, false)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211995, 'UNLOCKED: saved item equipped')
        assert(GetInventoryItemID('player', 2) == 211996, 'UNLOCKED: second saved item equipped')
        assert(equipmentSwaps == 1, 'UNLOCKED: exactly one swap')
        assert(select('#', C_EquipmentSet.EquipmentSetContainsLockedItems(lockSetID)) == 1)
        assert(C_EquipmentSet.EquipmentSetContainsLockedItems(lockSetID) == false)
        replaceFixtureHead(211993, 3)
        A_Admin.SetEquipmentItemLock(211996, true)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211993, 'RELOCKED: second saved item blocks swap')
        assert(equipmentSwaps == 1, 'RELOCKED: no additional swap')
        assert(C_EquipmentSet.EquipmentSetContainsLockedItems(lockSetID) == true)
        "#;

const LIVE_SAVED_SET_CONTENTS: &str = r#"
        A_Admin.SetEquipmentItemLock(211995, false)
        A_Admin.SetEquipmentItemLock(211996, false)
        A_Admin.SetEquipmentItemLock(211997, true)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211995,
            'UNRELATED: a locked item outside the saved set must not block equip')
        assert(equipmentSwaps == 1)
        replaceFixtureHead(211997, 2)
        C_EquipmentSet.SaveEquipmentSet(lockSetID)
        replaceFixtureHead(211993, 3)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211993,
            'RESAVED: newly saved locked item must block equip')
        assert(equipmentSwaps == 1)
        A_Admin.SetEquipmentItemLock(211997, false)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211997, 'RESAVED: unlocked new saved contents equip')
        assert(equipmentSwaps == 2)
        "#;

#[test]
fn equipment_set_observations_replace_the_derived_lock() {
    let env = load_equipment_consumer();
    env.exec(
        r#"
        local contains = C_EquipmentSet.EquipmentSetContainsLockedItems
        assert(contains(lockSetID) == false, 'no observation: not locked')
        A_Admin.SetEquipmentItemLock(211995, true)
        assert(contains(lockSetID) == true)
        A_Admin.ClearEquipmentItemLock(211995)
        assert(contains(lockSetID) == false, 'cleared: derived state')

        C_Container.PickupContainerItem(0, 1)
        assert(select(2, GetCursorInfo()) == 211995)
        assert(contains(lockSetID) == true, 'derived: on the cursor')
        A_Admin.SetEquipmentItemLock(211995, false)
        assert(contains(lockSetID) == false, 'the observation wins')
        A_Admin.ClearEquipmentItemLock(211995)
        assert(contains(lockSetID) == true, 'cleared: derived state')
        C_Container.PickupContainerItem(0, 1)
        assert(contains(lockSetID) == false)
        "#,
    )
    .unwrap();
    let other = load_equipment_consumer();
    env.exec("A_Admin.SetEquipmentItemLock(211995, true)")
        .unwrap();
    let locked: bool = other
        .eval("return C_EquipmentSet.EquipmentSetContainsLockedItems(lockSetID)")
        .unwrap();
    assert!(!locked, "observations in another environment must not leak");
}

#[test]
fn equipment_set_ignored_slots_and_missing_items_are_not_locked() {
    let env = load_equipment_consumer();
    env.exec(
        r#"
        local contains = C_EquipmentSet.EquipmentSetContainsLockedItems
        C_EquipmentSet.IgnoreSlotForSave(2)
        C_EquipmentSet.SaveEquipmentSet(lockSetID)
        C_EquipmentSet.ClearIgnoredSlotsForSave()
        PickupInventoryItem(2)
        assert(select(2, GetCursorInfo()) == 211996)
        assert(contains(lockSetID) == false, 'the locked item is in an ignored slot')
        PickupInventoryItem(2)

        C_EquipmentSet.SaveEquipmentSet(lockSetID)
        PickupInventoryItem(2)
        assert(contains(lockSetID) == true, 'one locked item is enough')
        DeleteCursorItem()
        assert(GetCursorInfo() == nil and GetInventoryItemID('player', 2) == nil)
        assert(contains(lockSetID) == false, 'a missing item is not locked')
        "#,
    )
    .unwrap();
}

#[test]
fn equipment_set_unknown_set_has_no_locked_item() {
    let env = load_equipment_consumer();
    env.exec(
        r#"
        assert(C_EquipmentSet.EquipmentSetContainsLockedItems(987654) == false)
        EquipmentManager_EquipSet(987654)
        C_EquipmentSet.DeleteEquipmentSet(lockSetID)
        assert(C_EquipmentSet.EquipmentSetContainsLockedItems(lockSetID) == false)
        EquipmentManager_EquipSet(lockSetID)
        assert(GetInventoryItemID('player', 1) == 211993, 'an unknown set equips nothing')
        assert(equipmentSwaps == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn equipment_set_items_in_mail_and_trade_are_locked() {
    let env = WowLuaEnv::new().unwrap();
    seed_saved_equipment_fixture(&env);
    env.exec(
        r#"
        local contains = C_EquipmentSet.EquipmentSetContainsLockedItems
        InitiateTrade('Jaina')
        C_Container.PickupContainerItem(0, 1)
        ClickTradeButton(1)
        assert(GetCursorInfo() == nil and GetTradePlayerItemInfo(1), 'item is in the trade')
        assert(contains(lockSetID) == true, 'trade offer')
        CancelTrade()
        assert(C_Container.GetContainerItemID(0, 1) == 211995)
        assert(contains(lockSetID) == false, 'trade cancelled')

        C_Container.PickupContainerItem(0, 1)
        ClickSendMailItemButton(1)
        assert(GetCursorInfo() == nil and HasSendMailItem(1), 'item is in the mail draft')
        assert(contains(lockSetID) == true, 'mail draft')
        ClearSendMail()
        assert(contains(lockSetID) == false, 'mail draft cleared')
        "#,
    )
    .unwrap();
}

/// The "Equip Set" button of the character panel, without any supplied lock.
#[test]
fn equip_set_button_follows_the_item_on_the_cursor() {
    let panel = if ACTIVE == ClientProfile::Mists {
        "Blizzard_CharacterFrame"
    } else {
        "Blizzard_UIPanels_Game"
    };
    with_blizzard_addon_startup_shape(&["Blizzard_FrameXML", panel], &[], |env, _| {
        seed_saved_equipment_fixture(env);
        env.exec(EQUIP_SET_BUTTON).unwrap();
    });
}

const EQUIP_SET_BUTTON: &str = r#"
        local pane = PaperDollFrame.EquipmentManagerPane
        pane.selectedSetID = lockSetID
        local function clickEquipSet()
            pane.EquipSet:GetScript('OnClick')(pane.EquipSet, 'LeftButton')
        end

        C_Container.PickupContainerItem(0, 1)
        assert(select(2, GetCursorInfo()) == 211995)
        clickEquipSet()
        assert(GetInventoryItemID('player', 1) == 211993, 'item on the cursor: nothing is equipped')
        assert(equipmentSwaps == 0)

        C_Container.PickupContainerItem(0, 1)
        assert(GetCursorInfo() == nil)
        clickEquipSet()
        assert(GetInventoryItemID('player', 1) == 211995, 'the saved head item is equipped')
        assert(GetInventoryItemID('player', 2) == 211996)
        assert(equipmentSwaps == 1)
        "#;
