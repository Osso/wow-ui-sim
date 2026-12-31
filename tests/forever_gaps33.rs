#![cfg(feature = "client-wowforever")]

#[test]
fn forever_request_new_config_stages_then_populates() {
    crate::common::forever_game_env()
        .exec(REQUEST_NEW_CONFIG)
        .unwrap();
}

const REQUEST_NEW_CONFIG: &str = r##"
    A_Admin.SetManualClock(100)
    local createdInfo
    local createdCount = 0
    local handler = CreateFrame("Frame")
    handler:RegisterEvent("TRAIT_CONFIG_CREATED")
    handler:SetScript("OnEvent", function(_, _, info)
        createdCount = createdCount + 1
        createdInfo = info
    end)

    assert(C_ClassTalents.RequestNewConfig("  ") == false)
    assert(createdCount == 0)
    assert(C_ClassTalents.RequestNewConfig("Gaps33 Alpha") == true)
    assert(C_ClassTalents.RequestNewConfig("Gaps33 Beta") == false)

    local configIDs = C_ClassTalents.GetConfigIDsBySpecID(1486)
    assert(configIDs and #configIDs == 0)
    assert(C_ClassTalents.IsConfigPopulated(C_ClassTalents.GetActiveConfigID()) == true)

    A_Admin.AdvanceTime(0.5)
    assert(createdCount >= 1 and createdInfo ~= nil)
    assert(createdInfo.name == "Gaps33 Alpha")
    for specID = 1482, 1493 do
        local seeded = C_ClassTalents.GetConfigIDsBySpecID(specID)
        assert(specID == 1486 or not tContains(seeded, createdInfo.ID), specID)
    end
    assert(C_ClassTalents.IsConfigPopulated(createdInfo.ID) == true)
    assert(C_ClassTalents.IsConfigPopulated(999999) == false)

    local info = C_Traits.GetConfigInfo(createdInfo.ID)
    assert(info and info.name == "Gaps33 Alpha")
    assert(info.treeIDs and #info.treeIDs >= 1)

    assert(C_ClassTalents.RenameConfig(createdInfo.ID, "Gaps33 Gamma") == true)
    C_ClassTalents.SetUsesSharedActionBars(createdInfo.ID, false)
    info = C_Traits.GetConfigInfo(createdInfo.ID)
    assert(info.name == "Gaps33 Gamma" and info.usesSharedActionBars == false)
    assert(C_ClassTalents.DeleteConfig(createdInfo.ID) == true)
    assert(C_ClassTalents.DeleteConfig(createdInfo.ID) == false)

    local active = C_ClassTalents.GetActiveConfigID()
    assert(C_ClassTalents.ViewLoadout({}) == false, "no view config yet")
    assert(C_ClassTalents.ImportLoadout(active + 1000, {}, "Imported") == false)
    assert(C_ClassTalents.ImportLoadout(active, {}, "Imported") == true)
"##;

#[test]
fn forever_macro_execute_line_callback_routes_lines() {
    // Bare env: after full startup the original MacroExecutionManager has
    // already captured and nilled the setter (see consumer test below).
    wow_ui_sim::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(MACRO_CALLBACK)
        .unwrap();
}

#[test]
fn forever_stop_macro_ends_a_stored_macro() {
    wow_ui_sim::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(STORED_MACRO)
        .unwrap();
}

const STORED_MACRO: &str = r##"
    local lines = {}
    C_Macro.SetMacroExecuteLineCallback(function(line)
        lines[#lines + 1] = line
        if line == "/stop" then StopMacro() end
    end)
    RunMacro(CreateMacro("Stored", 134400, "/one\n/stop\n/two"))
    assert(table.concat(lines, " ") == "/one /stop", table.concat(lines, " "))
    C_Macro.RunMacroText("/three\n/four", "LeftButton")
    assert(#lines == 4, "a stop request ends with its macro")
"##;

const MACRO_CALLBACK: &str = r##"
    assert(type(C_Macro.SetMacroExecuteLineCallback) == "function")
    local lines = {}
    C_Macro.SetMacroExecuteLineCallback(function(line)
        lines[#lines + 1] = line
    end)
    C_Macro.RunMacroText("/cast Fireball\n# comment\n/plain text")
    assert(#lines == 3)
    assert(lines[1] == "/cast Fireball" and lines[2] == "# comment" and lines[3] == "/plain text")

    local ok, err = pcall(C_Macro.SetMacroExecuteLineCallback, "not a function")
    assert(not ok and tostring(err):find("SetMacroExecuteLineCallback") ~= nil)
    -- A failed install keeps the previous callback.
    C_Macro.RunMacroText("/target player")
    assert(#lines == 4 and lines[4] == "/target player")

    C_Macro.SetMacroExecuteLineCallback(nil)
    C_Macro.RunMacroText("/cast Fireball")
    assert(#lines == 4)
"##;

#[test]
fn forever_macro_callback_captured_by_original_manager() {
    crate::common::forever_game_env()
        .exec(MACRO_MANAGER)
        .unwrap();
}

const MACRO_MANAGER: &str = r##"
    -- Blizzard_ChatFrameBase/Shared/MacroExecutionManager.lua captured the
    -- setter at startup and nils the namespace field. Firing the registered
    -- PLAYER_ENTERING_WORLD callback installs the private edit-box route.
    assert(C_Macro.SetMacroExecuteLineCallback == nil)
    local editBox = DEFAULT_CHAT_FRAME.editBox
    assert(editBox ~= nil and editBox.SendText ~= nil)
"##;

#[test]
fn forever_closest_game_object_position_projects_supplied_scene() {
    crate::common::forever_game_env()
        .exec(CLOSEST_GAME_OBJECT)
        .unwrap();
}

const CLOSEST_GAME_OBJECT: &str = r##"
    assert(select("#", ClosestGameObjectPosition(12345)) == 0)
    A_Admin.SetGroupActivityState('{"nearbyGameObjects":{"4242":[{"x":10,"y":20,"distance":30},{"x":1,"y":2,"distance":5}]}}')
    local x, y, distance = ClosestGameObjectPosition(4242)
    assert(x == 1 and y == 2 and distance == 5)
    assert(select("#", ClosestGameObjectPosition(9999)) == 0)
    assert(not pcall(ClosestGameObjectPosition, "4242"))
    assert(not pcall(ClosestGameObjectPosition, -1))
    assert(not pcall(ClosestGameObjectPosition, 1.5))
"##;

#[test]
fn forever_closest_game_object_position_feeds_original_range_manager() {
    crate::common::forever_game_env()
        .exec(RANGE_MANAGER)
        .unwrap();
}

const RANGE_MANAGER: &str = r##"
    A_Admin.SetManualClock(100)
    A_Admin.SetGroupActivityState('{"nearbyGameObjects":{"777":[{"x":3,"y":4,"distance":5}]}}')
    assert(TutorialRangeManager ~= nil)
    local completed = false
    TutorialRangeManager:Initialize()
    TutorialRangeManager:StartWatching(777, TutorialRangeManager.Type.Object, 10, function()
        completed = true
    end)
    A_Admin.AdvanceTime(1.5)
    assert(completed)
"##;

#[test]
fn forever_unit_battle_pet_species_id_reads_summoned_pet() {
    crate::common::forever_game_env()
        .exec(BATTLE_PET_SPECIES)
        .unwrap();
}

const BATTLE_PET_SPECIES: &str = r##"
    assert(UnitBattlePetSpeciesID("player") == nil)
    local guid = C_PetJournal.GetSummonedPetGUID()
    if guid == nil then
        local pets = C_PetJournal.GetOwnedPetIDs()
        assert(pets and #pets >= 1)
        assert(C_PetJournal.SummonPetByGUID(pets[1]) == nil or true)
        guid = C_PetJournal.GetSummonedPetGUID()
    end
    assert(guid ~= nil)
    local species = UnitBattlePetSpeciesID("pet")
    assert(type(species) == "number" and species > 0)
    local infoSpecies = C_PetJournal.GetPetInfoByPetID(guid)
    assert(infoSpecies == species)
    assert(UnitBattlePetSpeciesID("target") == nil)
"##;
