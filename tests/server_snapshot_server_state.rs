//! ServerSnapshot round trip: the addon captures a synthetic client, the simulator starts with
//! the file. No entry of the client is in the simulator before.

use std::path::Path;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::{SavedVariablesManager, WtfConfig};

const ADDON: &str = include_str!("../docs/addons/ServerSnapshot/ServerSnapshot.lua");

/// The query functions of the captured client.
const CLIENT: &str = r#"
    local actions = {
        [1] = { "spell", 116 },
        [2] = { "macro", 1, "", nil, "Wave" },
        -- The macro shows its spell, so the ID is the spell.
        [3] = { "macro", 116, "spell", nil, "Ice" },
        [4] = { "item", 6948 },
        [5] = { "item", 990001 },
        [6] = { "summonmount", 990002 },
        [7] = { "summonmount", 268435455 },
        [8] = { "summonpet", "BattlePet-0-00000099ABCD" },
        [9] = { "equipmentset", 3 },
        [10] = { "flyout", 9900 },
        [11] = { "outfit", 7 },
        [12] = { "summonmount", 990099 },
    }
    GetActionInfo = function(slot) return unpack(actions[slot] or {}, 1, 4) end
    C_ActionBar.GetActionText = function(slot) return actions[slot] and actions[slot][5] end
    C_ActionBar.GetActionTexture = function(slot) return actions[slot] and 134400 end

    local macros = {
        [1] = { "Wave", 132485, "/wave" },
        [121] = { "Ice", 135846, "/dance" },
    }
    GetNumMacros = function() return 1, 1 end
    GetMacroInfo = function(index) return unpack(macros[index] or {}) end

    PlayerHasToy = function(item) return item == 990001 end
    C_ToyBox = { GetToyInfo = function(item) return item, "Test Toy", 990011 end }
    C_MountJournal = {
        GetMountInfoByID = function(id)
            if id == 990002 then return "Test Mount", 990022, 990012, false, true, 3 end
        end,
        GetMountInfoExtraByID = function() return 1, "Lore", "Source", false, 424 end,
    }
    C_PetJournal = {
        GetPetInfoByPetID = function()
            return 990003, "Rex", 25, 0, 100, 5, true, "Test Pet", 990013, 4
        end,
        GetPetStats = function() return 100, 100, 20, 20, 4 end,
    }
    C_EquipmentSet = {
        GetEquipmentSetIDs = function() return { 3 } end,
        GetEquipmentSetInfo = function(id) return "Tank", 990014, id end,
        GetEquipmentSetAssignedSpec = function() return 2 end,
        GetItemIDs = function() return { [1] = 6948, [16] = 25 } end,
        GetIgnoredSlots = function() return { [4] = true, [5] = false } end,
    }
    local flyoutSlots = { { 116, 117, true, "Ice", nil }, { 118, 118, false, "Fire", 64 } }
    C_Flyout = nil
    GetFlyoutInfo = function() return "Test Flyout", "Two spells", 2, true end
    GetFlyoutSlotInfo = function(_, index) return unpack(flyoutSlots[index], 1, 5) end
"#;

fn write_capture(root: &Path, client: &str) {
    let directory = root.join("Account/CapturedAccount/SavedVariables");
    let source = WowLuaEnv::new().expect("captured client");
    let mut writer = SavedVariablesManager::with_storage_dir(directory);
    source
        .loader_env()
        .with_state(|state| {
            writer.init_for_addon(state, "ServerSnapshot", &["ServerSnapshotDB".into()], &[])
        })
        .expect("declare saved variables");
    source.exec(client).expect("client functions");
    source.exec(ADDON).expect("capture at load");
    source
        .loader_env()
        .with_state(|state| writer.save_addon(state, "ServerSnapshot"))
        .expect("write saved variables");
}

fn reader(root: &Path) -> SavedVariablesManager {
    let mut reader = SavedVariablesManager::with_storage_dir(root.join("sim-local"));
    reader.set_wtf_config(WtfConfig::new(
        root,
        "CapturedAccount",
        "Realm",
        "Character",
    ));
    reader
}

fn env_with_imported_client(root: &Path) -> WowLuaEnv {
    write_capture(root, CLIENT);
    let env = WowLuaEnv::new().expect("simulator");
    let imported =
        wow_ui_sim::server_snapshot_import::load_from_saved_variables(&env, &mut reader(root))
            .expect("import");
    assert_eq!(imported, 11, "each slot but the mount without data");
    env
}

#[test]
fn each_captured_action_kind_is_on_its_slot() {
    let root = tempfile::tempdir().expect("temporary directory");
    let env = env_with_imported_client(root.path());
    env.exec(
        r#"
        local expected = {
            [1] = { "spell", 116 },
            [2] = { "macro", 1 },
            [3] = { "macro", 121 },
            [4] = { "item", 6948 },
            [5] = { "item", 990001 },
            [6] = { "summonmount", 990002 },
            [7] = { "summonmount", 268435455 },
            [8] = { "summonpet", "BattlePet-0-00000099ABCD" },
            [9] = { "equipmentset", 3 },
            [10] = { "flyout", 9900 },
        }
        for slot, action in pairs(expected) do
            local kind, id = GetActionInfo(slot)
            assert(kind == action[1] and id == action[2],
                slot .. ": " .. tostring(kind) .. " " .. tostring(id))
        end
        assert(not HasAction(12), "a mount without data")
        assert(C_ActionBar.GetActionText(3) == "Ice")
        assert(GetMacroInfo(1) == "Wave" and select(3, GetMacroInfo(121)) == "/dance")
        "#,
    )
    .expect("imported actions");
    assert_eq!(env.state().borrow().action_outfits.get(&11), Some(&7));
}

#[test]
fn the_objects_of_the_captured_slots_have_their_data() {
    let root = tempfile::tempdir().expect("temporary directory");
    let env = env_with_imported_client(root.path());
    let sim = env.state().borrow();

    let mounts = &sim.world.mounts;
    let mount = mounts.iter().find(|mount| mount.mount_id == 990_002);
    let mount = mount.expect("captured mount");
    assert_eq!(
        (mount.name.as_str(), mount.spell_id),
        ("Test Mount", 990_022)
    );
    assert_eq!((mount.icon, mount.source_type), (990_012, 3));
    assert!(mount.is_collected && mount.is_usable);

    let toys = &sim.world.toys;
    let toy = toys.iter().find(|toy| toy.item_id == 990_001);
    let toy = toy.expect("captured toy");
    assert_eq!((toy.name.as_str(), toy.icon), ("Test Toy", 990_011));

    let pets = &sim.world.pets;
    let pet = pets.iter().find(|pet| pet.species_id == 990_003);
    let pet = pet.expect("captured pet");
    assert_eq!((pet.level, pet.quality, pet.pet_type_index()), (25, 4, 4));
    assert_eq!(pet.custom_name.as_deref(), Some("Rex"));

    let [set] = sim.equipment_manager.sets.as_slice() else {
        panic!("one equipment set");
    };
    assert_eq!((set.name.as_str(), set.spec_index), ("Tank", Some(2)));
    assert_eq!((set.item_ids[&1], set.item_ids[&16]), (6948, 25));
    assert_eq!(set.ignored_slots, [4].into());

    let flyout = &sim.spell_flyouts[&9900];
    assert_eq!(flyout.texture_id, Some(134_400));
    let spells: Vec<_> = flyout
        .slots
        .iter()
        .map(|slot| (slot.spell_id, slot.override_spell_id, slot.is_known))
        .collect();
    assert_eq!(spells, [(116, 117, true), (118, 118, false)]);
}

/// Wrath has no Edit Mode.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_captured_edit_mode_layout_is_active_without_a_variable() {
    const EDIT_MODE_CLIENT: &str = r#"
        EditModeManagerFrame = {
            GetActiveLayoutInfo = function() return { layoutName = "Ultrawide" } end,
        }
        C_EditMode = {
            GetLayouts = function()
                return {
                    activeLayout = PRESETS + 2,
                    layouts = {
                        { layoutName = "Raid", layoutType = 1, systems = {} },
                        { layoutName = "Ultrawide", layoutType = 1, systems = {} },
                    },
                }
            end,
            GetAccountSettings = function() return { { setting = 0, value = 1 } } end,
        }
    "#;
    let env = WowLuaEnv::new().expect("simulator");
    let presets: i32 = env
        .eval("return Enum.EditModePresetLayoutsMeta.NumValues")
        .expect("preset count");
    let root = tempfile::tempdir().expect("temporary directory");
    write_capture(
        root.path(),
        &format!("PRESETS = {presets}\n{EDIT_MODE_CLIENT}"),
    );

    let mut saved_vars = reader(root.path());
    wow_ui_sim::server_snapshot_import::read_edit_mode_layouts(&env, &mut saved_vars)
        .expect("read capture");
    // The second world entry of the process has a new Lua state, but the same manager.
    let next_entry = WowLuaEnv::new().expect("next world entry");
    for env in [env, next_entry] {
        env.loader_env()
            .with_state(|state| saved_vars.load_edit_mode_cache(state))
            .expect("load layouts");
        let (count, active): (i32, i32) = env
            .eval("local info = C_EditMode.GetLayouts() return #info.layouts, info.activeLayout")
            .expect("published layouts");
        assert_eq!((count, active), (2, presets + 2));
        let shown: i32 = env
            .eval(
                r#"for _, row in ipairs(C_EditMode.GetAccountSettings()) do
                    if row.setting == 0 then return row.value end
                end"#,
            )
            .expect("account setting");
        assert_eq!(shown, 1);
    }
}
