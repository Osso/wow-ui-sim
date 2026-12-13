#![cfg(feature = "client-wowforever")]

#[test]
fn forever_inspect_azerite_choices_click_expanded_item() {
    let env = crate::common::forever_game_env();
    // Seeded host inputs the original consumer path reads (all Lua-side so
    // the empowered check observes the same state as the click):
    // - equipped item 221125 in slot 16 (GetInventoryItemLink("player", 16))
    // - empowered-items catalog membership (IsAzeriteEmpoweredItemByID);
    //   supply_catalog replaces empowered_items from catalog keys, so seed
    //   through A_Admin.SetAzeriteEmpoweredCatalog, not a bare insert
    // - supplied powers for ("player", 16) via A_Admin.SetInspectedAzeritePowers
    //   (the getter keys on the inventory slot id from GetInventorySlotInfo;
    //   MainHandSlot resolves to 16, verified by probe)
    // - Shift held via A_Admin.SetShiftKeyDown for IsModifiedClick("EXPANDITEM")
    env.exec(INSPECT_AZERITE_CLICK).unwrap();
}

const INSPECT_AZERITE_CLICK: &str = r##"
    -- Producer surface (getter contract; see spec for keep/revert rationale).
    assert(type(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices) == "function")
    assert(type(A_Admin.SetInspectedAzeritePowers) == "function")
    assert(select("#", C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("player", 16)) == 0, "getter empty before seeding")
    A_Admin.SetInspectedAzeritePowers("player", 16, {11, 22})
    local direct = C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("player", 16)
    assert(type(direct) == "table" and #direct == 2 and direct[1] == 11 and direct[2] == 22)
    assert(not pcall(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices, "player"))
    assert(not pcall(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices, 16, 16))

    -- Original consumer: Mainline/InspectPaperDollFrame.lua:213-225
    -- (InspectPaperDollItemSlotButton_OnClick). The button template XML
    -- (Camelot/InspectPaperDollFrame.xml) binds OnClick by name, so drive a
    -- real frame click: inspect self, advance to INSPECT_READY, then click
    -- the main-hand slot button with EXPANDITEM held.
    A_Admin.SetManualClock(100)
    local _, _, playerClass = UnitClass("player")
    A_Admin.EquipItem(16, 221125)
    A_Admin.SetAzeriteEmpoweredCatalog(string.format(
        [[{"heartEquipped":true,"heartPowerLevel":15,"items":{"221125":{"%d":[{"azeritePowerIDs":[11,22],"unlockLevel":5}]}},"powers":{"11":{"spellID":123,"specs":[{"classID":%d,"specID":70}]},"22":{"spellID":456,"specs":[]}}}]],
        playerClass, playerClass))
    assert(C_AddOns.LoadAddOn("Blizzard_InspectUI"), "InspectUI load")
    assert(InspectFrame ~= nil and InspectMainHandSlot ~= nil, "inspect frames exist")
    assert(InspectPaperDollItemSlotButton_OnClick ~= nil, "slot OnClick exists")
    assert(GetInventoryItemLink("player", 16) ~= nil, "slot 16 link exists")
    assert(C_AzeriteEmpoweredItem.IsAzeriteEmpoweredItemByID(GetInventoryItemLink("player", 16)), "slot 16 is empowered")
    SetModifiedClick("EXPANDITEM", "SHIFT")
    A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick("EXPANDITEM"), "EXPANDITEM held")

    -- Capture the terminal UI call arguments instead of opening the full
    -- Azerite panel (Bootstrap loads Blizzard_AzeriteUI on demand).
    local captured
    OpenAzeriteEmpoweredItemUIFromLink = function(itemLink, classID, azeritePowerIDs)
        captured = {itemLink = itemLink, classID = classID, powers = azeritePowerIDs}
    end

    InspectFrame_Show("player")
    A_Admin.AdvanceTime(0.3)
    assert(InspectFrame.unit == "player", "inspecting self")
    InspectMainHandSlot:Click()
    assert(captured ~= nil, "consumer did not reach OpenAzeriteEmpoweredItemUIFromLink")
    assert(captured.itemLink == GetInventoryItemLink("player", 16))
    assert(type(captured.powers) == "table" and #captured.powers == 2
        and captured.powers[1] == 11 and captured.powers[2] == 22)
"##;

#[test]
fn forever_secret_restrictions_drive_arena_spec_wrapping() {
    crate::common::forever_game_env()
        .exec(SECRET_RESTRICTIONS)
        .unwrap();
}

const SECRET_RESTRICTIONS: &str = r##"
    assert(type(C_Secrets.HasSecretRestrictions) == "function")
    assert(C_Secrets.HasSecretRestrictions() == true)
    assert(not issecretvalue(C_Secrets.HasSecretRestrictions()))
    assert(select("#", C_Secrets.HasSecretRestrictions()) == 1)

    -- Original consumer: Shared/UnitFrameUtil.lua:377-393
    -- (ShouldArenaOpponentSpecBeSecret -> secretwrap in
    -- GetArenaOpponentSpecDisplayInfo, exported at :495).
    assert(UnitFrameUtil ~= nil and UnitFrameUtil.GetArenaOpponentSpecDisplayInfo ~= nil)
    A_Admin.SetArenaOpponent("arena1", true, "Player-0000-00000099", 8, 1482)
    assert(GetArenaOpponentSpec(1) == 1482)
    local info = UnitFrameUtil.GetArenaOpponentSpecDisplayInfo(1)
    assert(info.hasSpec == true)
    -- Effect: every display field is secret-wrapped because the build
    -- reports secret restrictions. A no-op/false producer leaves them plain.
    assert(issecretvalue(info.specName))
    assert(issecretvalue(info.className))
    assert(issecretvalue(info.specIcon))
    assert(info.role == nil)
    -- Spec identity itself stays a plain number (not part of info).
    assert(not issecretvalue(GetArenaOpponentSpec(1)))
"##;
