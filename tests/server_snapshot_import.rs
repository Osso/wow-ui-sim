use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::{SavedVariablesManager, WtfConfig};

const SERVER_SNAPSHOT_ADDON_LUA: &str =
    include_str!("../docs/addons/ServerSnapshot/ServerSnapshot.lua");

const CAPTURE_BAG_APIS: &str = r#"
    NUM_TOTAL_EQUIPPED_BAG_SLOTS = 5
    BACKPACK_CONTAINER = 0
    C_Container = {
        GetContainerNumSlots = function(bag)
            return ({[0]=20, [1]=2, [2]=0, [3]=0, [4]=0, [5]=36})[bag]
        end,
        GetContainerNumFreeSlots = function(bag) return 0, bag == 5 and 1024 or 0 end,
        GetContainerItemInfo = function(bag, slot)
            if bag == 0 and slot == 1 then return {itemID=6948, stackCount=1, hyperlink='item:6948'} end
            if bag == 5 and slot == 30 then
                return {itemID=190315, stackCount=17,
                    hyperlink='|Hitem:190315:::::::::::::1:9999|h[Captured ore]|h'}
            end
        end,
        ContainerIDToInventoryID = function(bag) return CAPTURE_BAG_FIRST_SLOT+bag-1 end,
        GetBagName = function(bag) return bag == 0 and 'Captured Backpack' or 'Captured Bag '..bag end,
    }
    GetInventoryItemID = function(_, slot) if slot == CAPTURE_BAG_FIRST_SLOT then return 200000 end end
    GetInventoryItemLink = function(_, slot) if slot == CAPTURE_BAG_FIRST_SLOT then return 'item:200000' end end
"#;

fn expected_capture_bag_slot() -> i32 {
    if cfg!(feature = "client-wrath") {
        20
    } else {
        31
    }
}

fn write_producer_bag_snapshot(root: &std::path::Path) {
    let directory = root.join("Account/CapturedAccount/SavedVariables");
    let source = WowLuaEnv::new().unwrap();
    let mut writer = SavedVariablesManager::with_storage_dir(directory);
    source
        .loader_env()
        .with_state(|state| {
            writer.init_for_addon(state, "ServerSnapshot", &["ServerSnapshotDB".into()], &[])
        })
        .unwrap();
    source
        .exec(&format!(
            "CAPTURE_BAG_FIRST_SLOT = {}\n{CAPTURE_BAG_APIS}",
            expected_capture_bag_slot()
        ))
        .unwrap();
    source.exec(SERVER_SNAPSHOT_ADDON_LUA).unwrap();
    source.fire_event("BAG_UPDATE_DELAYED").unwrap();
    source
        .loader_env()
        .with_state(|state| writer.save_addon(state, "ServerSnapshot"))
        .unwrap();
}

fn import_producer_bag_snapshot(root: &std::path::Path, env: &WowLuaEnv) {
    let mut reader = SavedVariablesManager::with_storage_dir(root.join("sim-local"));
    reader.set_wtf_config(WtfConfig::new(
        root,
        "CapturedAccount",
        "Realm",
        "Character",
    ));
    wow_ui_sim::server_snapshot_import::load_from_saved_variables(env, &mut reader).unwrap();
    env.exec(&format!(
        "CAPTURE_BAG_FIRST_SLOT = {}",
        expected_capture_bag_slot()
    ))
    .unwrap();
}

const BAG_ROUNDTRIP_SETUP: &str = r#"
        A_Admin.AddBagItem(1, 1, 6948, 9)
        A_Admin.AddBagItem(-1, 1, 6948, 2)
        HeaderItemBeforeBagImport = GetInventoryItemID('player', 16)
        BagImportEvents = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('BAG_UPDATE')
        listener:RegisterEvent('BAG_UPDATE_DELAYED')
        listener:SetScript('OnEvent', function(_, event, bag)
            assert(C_Container.GetContainerNumSlots(0) == 20)
            assert(C_Container.GetContainerNumSlots(5) == 36)
            assert(C_Container.GetContainerItemInfo(5, 30).stackCount == 17)
            table.insert(BagImportEvents, {event, bag})
        end)
    "#;

const BAG_ROUNDTRIP_ASSERTIONS: &str = r#"
        assert(C_Container.GetContainerNumSlots(0) == 20)
        assert(C_Container.GetContainerNumSlots(1) == 2)
        assert(C_Container.GetContainerNumSlots(2) == 0)
        assert(C_Container.GetContainerNumSlots(5) == 36)
        assert(C_Container.GetBagName(0) == 'Captured Backpack')
        assert(C_Container.GetBagName(5) == 'Captured Bag 5')
        local bagSlot = C_Container.ContainerIDToInventoryID(1)
        assert(bagSlot == CAPTURE_BAG_FIRST_SLOT)
        assert(GetInventoryItemID('player', C_Container.ContainerIDToInventoryID(1)) == 200000)
        assert(GetInventoryItemLink('player', C_Container.ContainerIDToInventoryID(1)) == 'item:200000')
        assert(GetInventoryItemID('player', 16) == HeaderItemBeforeBagImport)
        assert(C_Container.GetContainerItemInfo(1, 1) == nil)
        assert(C_Container.GetContainerItemInfo(0, 1).itemID == 6948)
        assert(C_Container.GetContainerItemInfo(5, 30).itemID == 190315)
        assert(C_Container.GetContainerItemInfo(5, 30).stackCount == 17)
        local expectedLink = '|Hitem:190315:::::::::::::1:9999|h[Captured ore]|h'
        assert(C_Container.GetContainerItemLink(5, 30) == expectedLink)
        assert(C_Container.GetContainerItemInfo(5, 30).hyperlink == expectedLink)
        assert(C_Container.GetContainerItemInfo(5, 31) == nil)
        local free, family = C_Container.GetContainerNumFreeSlots(5)
        assert(free == 35 and family == 1024)
        assert(#C_Container.GetContainerFreeSlots(5) == 35)
        assert(C_Container.GetContainerItemInfo(-1, 1).stackCount == 2)
        assert(#BagImportEvents == 7)
        for index=1,6 do assert(BagImportEvents[index][1]=='BAG_UPDATE' and BagImportEvents[index][2]==index-1) end
        assert(BagImportEvents[7][1]=='BAG_UPDATE_DELAYED')
    "#;

#[test]
fn server_snapshot_bags_roundtrip_actual_producer_saved_variables_and_queries() {
    let root = tempfile::tempdir().unwrap();
    write_producer_bag_snapshot(root.path());
    let env = WowLuaEnv::new().unwrap();
    env.exec(BAG_ROUNDTRIP_SETUP).unwrap();
    import_producer_bag_snapshot(root.path(), &env);
    env.exec(BAG_ROUNDTRIP_ASSERTIONS).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

/// The imported stack is on an action button, so a changed stack would announce its slot.
#[test]
fn imported_items_send_bag_events_but_no_change_of_a_stack() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.ClearActionBars()
        A_Admin.AddBagItem(0, 1, 159, 5)
        C_Container.PickupContainerItem(0, 1)
        PlaceAction(1)
        ClearCursor()
        A_Admin.ClearBags()
        ServerSnapshotDB = {lastCharacterKey='One', characters={One={bags={
            maxBagID=0,
            containers={[0]={numSlots=16, family=0, items={[1]={itemID=159, stackCount=5}}}},
        }}}}
        "#,
    )
    .unwrap();
    event_log::install(&env);
    wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).unwrap();
    let events = event_log::take(&env);
    assert!(
        events.iter().any(|event| event == "BAG_UPDATE|0"),
        "{events:?}"
    );
    assert!(
        !events.iter().any(|event| is_stack_change(event)),
        "{events:?}"
    );

    env.exec("A_Admin.AddBagItem(0, 2, 159, 1)").unwrap();
    let events = event_log::take(&env);
    assert!(
        events.iter().any(|event| is_stack_change(event)),
        "{events:?}"
    );
}

fn is_stack_change(event: &str) -> bool {
    event.starts_with("ITEM_COUNT_CHANGED") || event.starts_with("ACTIONBAR_SLOT_CHANGED")
}

const REMOVE_BAG_DOMAIN: &str = r#"
        SelectedBagSnapshot = ServerSnapshotDB.characters[ServerSnapshotDB.lastCharacterKey]
        CapturedBagDomain = SelectedBagSnapshot.bags
        SelectedBagSnapshot.bags = nil
    "#;

const CLEAR_BAG_ITEMS: &str = r#"
        assert(C_Container.GetContainerItemInfo(5, 30).stackCount == 17)
        SelectedBagSnapshot.bags = CapturedBagDomain
        CapturedBagDomain.containers[0].items = {}
        CapturedBagDomain.containers[5].items = {}
        CapturedBagDomain.containers[1].numSlots = 0
        CapturedBagDomain.containers[1].itemID = nil
        CapturedBagDomain.containers[1].hyperlink = nil
    "#;

const EMPTY_BAG_ASSERTIONS: &str = r#"
        assert(C_Container.GetContainerNumSlots(0) == 20)
        assert(C_Container.GetContainerItemInfo(0, 1) == nil)
        assert(C_Container.GetContainerItemInfo(5, 30) == nil)
        assert(C_Container.GetContainerNumFreeSlots(5) == 36)
        assert(C_Container.GetContainerNumSlots(1) == 0)
        assert(GetInventoryItemID('player', CAPTURE_BAG_FIRST_SLOT) == nil)
    "#;

#[test]
fn server_snapshot_empty_bags_clear_stale_items_but_missing_domain_preserves_state() {
    let root = tempfile::tempdir().unwrap();
    write_producer_bag_snapshot(root.path());
    let env = WowLuaEnv::new().unwrap();
    import_producer_bag_snapshot(root.path(), &env);
    env.exec(REMOVE_BAG_DOMAIN).unwrap();
    wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).unwrap();
    env.exec(CLEAR_BAG_ITEMS).unwrap();
    wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).unwrap();
    env.exec(EMPTY_BAG_ASSERTIONS).unwrap();
}

#[test]
fn server_snapshot_rejects_invalid_bags_before_mutating_inventory_or_actions() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.AddBagItem(0, 1, 6948, 3)
        A_Admin.SetActionSlot(1, 19750)
        ServerSnapshotDB = {lastCharacterKey='Bad', characters={Bad={
            actionBars={slots={[1]={type='spell',id=4987}}},
            bags={maxBagID=0,containers={[0]={numSlots=2,family=0,
                items={[3]={itemID=190315,stackCount=1}}}}},
        }}}
    "#,
    )
    .unwrap();
    let error = wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).unwrap_err();
    assert!(error.to_string().contains("bags.containers[0].items key"));
    env.exec(
        r#"
        assert(C_Container.GetContainerNumSlots(0) == 16)
        assert(C_Container.GetContainerItemInfo(0, 1).stackCount == 3)
        local kind, id = GetActionInfo(1)
        assert(kind == 'spell' and id == 19750)
        ServerSnapshotDB.characters.Bad.actionBars = nil
        ServerSnapshotDB.characters.Bad.bags.containers[0].items = {}
    "#,
    )
    .unwrap();
    assert_eq!(
        wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).unwrap(),
        0
    );
    env.exec("assert(C_Container.GetContainerNumSlots(0) == 2); assert(C_Container.GetContainerNumSlots(1) == 0)").unwrap();
}

#[test]
fn server_snapshot_rejects_bag_mapping_to_profession_equipment() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .player
        .equipped_items
        .insert(26, wow_ui_sim::lua_api::state::EquippedItem::new(6256));
    env.exec(
        r#"
        ServerSnapshotDB = {lastCharacterKey='Bad', characters={Bad={bags={
            maxBagID=1, containers={
                [0]={numSlots=2,family=0,items={}},
                [1]={numSlots=4,family=0,inventorySlot=26,itemID=6948,items={}},
            },
        }}}}
    "#,
    )
    .unwrap();
    let error = wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("bags.containers[1].inventorySlot")
    );
    env.exec("assert(GetInventoryItemID('player',26)==6256); assert(C_Container.GetContainerNumSlots(0)==16)").unwrap();
}

#[test]
fn server_snapshot_action_bars_seed_get_action_info() {
    let env = WowLuaEnv::new().expect("Lua env");

    env.exec(
        r#"
        ServerSnapshotDB = {
            lastCharacterKey = "SimRealm/SimPlayer",
            characters = {
                ["SimRealm/SimPlayer"] = {
                    actionBars = {
                        slots = {
                            [1] = { type = "spell", id = 19750, spellID = 19750 },
                            [2] = { type = "macro", id = 1 },
                            [3] = { empty = true },
                            [13] = { type = "spell", id = 4987 },
                        },
                    },
                },
            },
        }
        "#,
    )
    .expect("seed ServerSnapshotDB");

    let imported = wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env)
        .expect("import snapshot action bars");
    assert_eq!(imported, 2);

    let (slot1_type, slot1_id, slot13_type, slot13_id, slot2_has, slot3_has): (
        String,
        i64,
        String,
        i64,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local t1, id1 = GetActionInfo(1)
            local t13, id13 = GetActionInfo(13)
            return t1, id1, t13, id13, HasAction(2), HasAction(3)
            "#,
        )
        .expect("read action bars");

    assert_eq!(slot1_type, "spell");
    assert_eq!(slot1_id, 19750);
    assert_eq!(slot13_type, "spell");
    assert_eq!(slot13_id, 4987);
    assert!(!slot2_has, "non-spell snapshot entries are ignored for now");
    assert!(!slot3_has, "empty snapshot entries stay empty");
}

/// The default paladin does not know Frostbolt. The import teaches it and fills no other slot.
fn env_with_imported_frostbolt() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua env");
    env.exec(
        r#"
        assert(not C_SpellBook.IsSpellKnown(116))
        ServerSnapshotDB = { characters = { Mage = { capturedAt = 1, actionBars = { slots = {
            [5] = { type = "spell", id = 116 },
        } } } } }
        "#,
    )
    .expect("seed ServerSnapshotDB");
    wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).expect("import snapshot");
    env
}

#[test]
fn server_snapshot_teaches_the_spells_of_its_slots() {
    env_with_imported_frostbolt()
        .exec(
            r#"
        assert(C_SpellBook.IsSpellKnown(116))
        assert(not C_SpellBook.IsSpellInSpellBook(116), "Frostbolt in the paladin book")
        for slot = 1, 120 do
            local _, id = GetActionInfo(slot)
            assert((id == 116) == (slot == 5), slot)
        end
        "#,
        )
        .expect("known imported spell");
}

/// The startup applies the class again after the import.
#[test]
fn an_imported_slot_still_casts_after_a_level_and_a_class_reapply() {
    env_with_imported_frostbolt()
        .exec(
            r#"
            A_Admin.SetTarget("Boss", 63, 1, true)
            for _, reapply in ipairs({
                function() A_Admin.SetPlayerLevel(UnitLevel("player")) end,
                function() A_Admin.SetPlayerClass(2) end,
            }) do
                reapply()
                A_Admin.SetPlayerPower(100000, 100000, 0)
                A_Admin.SetGCD(0)
                assert(C_SpellBook.IsSpellKnown(116) and select(2, GetActionInfo(5)) == 116)
                UseAction(5)
                assert(UnitCastingInfo("player"), "Frostbolt does not start")
                assert(SpellStopCasting())
            end
            "#,
        )
        .expect("cast from the imported slot");
}

#[test]
fn server_snapshot_uses_latest_character_when_last_key_missing() {
    let env = WowLuaEnv::new().expect("Lua env");

    env.exec(
        r#"
        ServerSnapshotDB = {
            characters = {
                Older = {
                    capturedAt = 10,
                    actionBars = {
                        slots = {
                            [1] = { type = "spell", id = 111 },
                        },
                    },
                },
                Newer = {
                    capturedAt = 20,
                    actionBars = {
                        slots = {
                            [1] = { type = "spell", id = 222 },
                        },
                    },
                },
            },
        }
        "#,
    )
    .expect("seed ServerSnapshotDB");

    let imported = wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env)
        .expect("import latest snapshot");
    assert_eq!(imported, 1);

    let spell_id: i64 = env
        .eval(
            r#"
            local _type, id = GetActionInfo(1)
            return id
            "#,
        )
        .expect("read imported spell id");
    assert_eq!(spell_id, 222);
}

#[test]
fn server_snapshot_loads_from_wtf_saved_variables_file() {
    let temp = tempfile::tempdir().expect("temp dir");
    let saved_vars_dir = temp.path().join("Account/AccountName/SavedVariables");
    std::fs::create_dir_all(&saved_vars_dir).expect("create saved vars dir");
    std::fs::write(
        saved_vars_dir.join("ServerSnapshot.lua"),
        r#"
        ServerSnapshotDB = {
            lastCharacterKey = "RealmName/CharacterName",
            characters = {
                ["RealmName/CharacterName"] = {
                    capturedAt = 123,
                    actionBars = {
                        slots = {
                            [1] = { type = "spell", id = 19750, spellID = 19750 },
                        },
                    },
                },
            },
        }
        "#,
    )
    .expect("write ServerSnapshot saved vars");

    let env = WowLuaEnv::new().expect("Lua env");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local"));
    saved_vars.set_wtf_config(WtfConfig::new(
        temp.path(),
        "AccountName",
        "RealmName",
        "CharacterName",
    ));

    let imported =
        wow_ui_sim::server_snapshot_import::load_from_saved_variables(&env, &mut saved_vars)
            .expect("load ServerSnapshot from WTF");
    assert_eq!(imported, 1);

    let (action_type, spell_id): (String, i64) = env
        .eval(
            r#"
            local actionType, id = GetActionInfo(1)
            return actionType, id
            "#,
        )
        .expect("read imported action");
    assert_eq!(action_type, "spell");
    assert_eq!(spell_id, 19750);
}

#[test]
fn server_snapshot_addon_derives_active_edit_mode_layout_name_from_c_api() {
    let env = WowLuaEnv::new().expect("Lua env");

    env.exec(
        r#"
        ServerSnapshotDB = nil
        EditModeManagerFrame = nil
        C_EditMode = {
            GetLayouts = function()
                return {
                    activeLayout = 3,
                    layouts = {
                        { layoutName = "Modern" },
                        { layoutName = "Classic" },
                        { layoutName = "Ultrawide" },
                    },
                }
            end,
        }
        "#,
    )
    .expect("seed EditMode API");

    env.exec(SERVER_SNAPSHOT_ADDON_LUA)
        .expect("load ServerSnapshot addon");

    let active_layout_name: String = env
        .eval(
            r#"
            local snapshot = ServerSnapshot:Snapshot("test")
            return snapshot.editMode.activeLayoutName or ""
            "#,
        )
        .expect("snapshot active layout");

    assert_eq!(active_layout_name, "Ultrawide");
}

#[test]
fn server_snapshot_addon_loads_edit_mode_before_capturing_layout_name() {
    let env = WowLuaEnv::new().expect("Lua env");

    env.exec(
        r#"
        ServerSnapshotDB = nil
        EditModeManagerFrame = nil
        C_EditMode = nil
        ServerSnapshotTestLoadCalls = 0
        UIParentLoadAddOn = function(name)
            if name == "Blizzard_EditMode" then
                ServerSnapshotTestLoadCalls = ServerSnapshotTestLoadCalls + 1
                EditModeManagerFrame = {
                    GetActiveLayoutInfo = function()
                        return { layoutName = "Ultrawide" }
                    end,
                }
                return true
            end
            return false
        end
        "#,
    )
    .expect("seed lazy EditMode addon");

    env.exec(SERVER_SNAPSHOT_ADDON_LUA)
        .expect("load ServerSnapshot addon");

    let (load_calls, active_layout_name): (i64, String) = env
        .eval(
            r#"
            local snapshot = ServerSnapshot:Snapshot("test")
            local editMode = snapshot.editMode or {}
            return ServerSnapshotTestLoadCalls, editMode.activeLayoutName or ""
            "#,
        )
        .expect("snapshot active layout");

    assert!(load_calls >= 1);
    assert_eq!(active_layout_name, "Ultrawide");
}

/// The import teaches a form that the class does not have. The next import takes it away.
/// The stance bar of Retail and PTR depends only on the class.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn an_imported_form_is_on_the_stance_bar_until_the_next_import() {
    let env = WowLuaEnv::new().expect("Lua env");
    let import = |slots: &str| {
        env.exec(&format!(
            "ServerSnapshotDB = {{ characters = {{ Captured = {{ capturedAt = 1,
                actionBars = {{ slots = {{ {slots} }} }} }} }} }}"
        ))
        .expect("seed ServerSnapshotDB");
        wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).expect("import snapshot");
    };
    let form_spells = || -> Vec<u32> {
        let sim = env.state().borrow();
        sim.shapeshift_forms
            .iter()
            .map(|form| form.spell_id)
            .collect()
    };
    let paladin = form_spells();
    // Cat Form twice, and the first aura or seal of the paladin, which he also learned.
    let known = paladin[0];
    import(&format!(
        r#"[1] = {{ type = "spell", id = 768 }}, [2] = {{ type = "spell", id = 768 }},
           [3] = {{ type = "spell", id = {known} }}"#
    ));
    let imported = form_spells();
    assert_eq!(imported.len(), paladin.len() + 1, "{imported:?}");
    assert!(imported.contains(&768));

    import(r#"[1] = { type = "spell", id = 6603 }"#);
    assert_eq!(form_spells(), paladin);
}

/// The class has a stance with its own page: the monk on Mists, else the warrior. The stances of
/// Retail and PTR have none.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn an_import_without_a_stance_page_shows_page_1() {
    let class = if cfg!(feature = "client-mists") {
        10
    } else {
        1
    };
    for (slot, offset) in [(1, 0), (73, 1)] {
        let env = WowLuaEnv::new().expect("Lua env");
        env.exec(&format!(
            r#"
            A_Admin.SetPlayerLevel(60)
            A_Admin.SetPlayerClass({class})
            assert(C_ActionBar.GetBonusBarOffset() == 1)
            ServerSnapshotDB = {{ characters = {{ Captured = {{ capturedAt = 1, actionBars = {{
                slots = {{ [{slot}] = {{ type = "spell", id = 6603 }} }},
            }} }} }} }}
            "#
        ))
        .expect("seed ServerSnapshotDB");
        wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).expect("import snapshot");
        let actual: i32 = env
            .eval("return C_ActionBar.GetBonusBarOffset()")
            .expect("read the bonus bar");
        assert_eq!(actual, offset, "slot {slot}");
    }
}
