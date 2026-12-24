//! The stock Mists, Era and Anniversary pet stable windows.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;

const HUNTER_CLASS_ID: i32 = 3;

/// `supply(slot, name)` records a wolf in a stable slot.
const SUPPLY: &str = r#"
    local function supply(slot, name)
        A_Admin.SetStablePetInfo(slot, { slotID = slot, icon = 132203, level = 42, displayID = 1,
            uiModelSceneID = 1, petNumber = slot, creatureID = 1, specID = 74, name = name,
            familyName = "Wolf", specialization = "Ferocity", type = "Beast",
            loyaltyName = "Best Friend", isFavorite = false, isExotic = false,
            petAbilities = {}, specAbilities = {} })
    end
"#;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(&format!("{SUPPLY}\n{script}")).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// A hunter with a dismissed current pet in slot 1 and a stabled pet in `stabled`.
fn open_stable(stabled: u32) -> WowLuaEnv {
    let env = classic_env();
    env.state().borrow_mut().player.class_index = HUNTER_CLASS_ID;
    run(
        &env,
        &format!(
            r#"
            supply(1, "Fang")
            supply({stabled}, "Shadow")
            A_Admin.SetMoney(1000)
            A_Admin.OpenPetStable()
            assert(PetStableFrame:IsVisible(), "stable window")
            "#
        ),
    );
    env
}

#[test]
fn stable_pet_info_returns_the_supplied_slot_in_the_stock_order() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let fifth = if ACTIVE.is_vanilla_client() {
        "Best Friend"
    } else {
        "Ferocity"
    };
    run(
        &env,
        &format!(
            r##"
            supply(1, "Fang")
            local icon, name, level, family, fifth = GetStablePetInfo(1)
            assert(icon == 132203 and name == "Fang" and level == 42 and family == "Wolf")
            assert(fifth == "{fifth}", fifth)
            assert(select("#", GetStablePetInfo(2)) == 5)
            "##
        ),
    );
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn stable_window_lists_selects_buys_and_swaps() {
    let env = open_stable(2);
    run(
        &env,
        r#"
        assert(PetStableCurrentPet.tooltip == "Fang", PetStableCurrentPet.tooltip)
        assert(PetStableLevelText:GetText():find("Fang"), PetStableLevelText:GetText())
        assert(PetStableLoyaltyText:GetText() == "Best Friend")
        -- The stock loop calls ClickStablePet(0), which selects no pet.
        assert(GetSelectedStablePet() == 0 and C_StableInfo.GetNumStablePets() == 1)
        assert(GetNumStableSlots() == 0 and GetNextStableSlotCost() == 500)

        PetStablePurchaseButton:Click()
        assert(GetNumStableSlots() == 1 and GetMoney() == 500, GetMoney())
        assert(PetStableStabledPet1.tooltip == "Shadow", PetStableStabledPet1.tooltip)

        PetStableStabledPet1:Click()
        assert(GetSelectedStablePet() == 2)
        assert(PetStableLevelText:GetText():find("Shadow"), PetStableLevelText:GetText())
        "#,
    );
    run(
        &env,
        r#"
        PetStableStabledPet1:GetScript("OnDragStart")(PetStableStabledPet1)
        local kind, slot = GetCursorInfo()
        assert(kind == "pet" and slot == 2, tostring(kind))
        PetStableCurrentPet:GetScript("OnReceiveDrag")(PetStableCurrentPet)
        assert(GetCursorInfo() == nil)
        assert(PetStableCurrentPet.tooltip == "Shadow", PetStableCurrentPet.tooltip)
        assert(PetStableStabledPet1.tooltip == "Fang", PetStableStabledPet1.tooltip)
        "#,
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn stable_window_lists_selects_and_swaps() {
    // The first stabled slot of page 1 follows the five active ones.
    let env = open_stable(6);
    run(
        &env,
        r#"
        assert(PetStableActivePet1.tooltip == "Fang", PetStableActivePet1.tooltip)
        assert(PetStableStabledPet1.tooltip == "Shadow", PetStableStabledPet1.tooltip)
        assert(PetStableNameText:GetText() == "Fang")
        assert(C_PlayerInfo.GetPetStableCreatureDisplayInfoID(1) == 1)

        PetStableStabledPet1:Click()
        assert(PetStableNameText:GetText() == "Shadow")
        "#,
    );
    run(
        &env,
        r#"
        PetStableStabledPet1:GetScript("OnDragStart")(PetStableStabledPet1)
        local kind, slot = GetCursorInfo()
        assert(kind == "pet" and slot == 6, tostring(kind))
        PetStableActivePet1:GetScript("OnReceiveDrag")(PetStableActivePet1)
        assert(GetCursorInfo() == nil)
        assert(PetStableActivePet1.tooltip == "Shadow", PetStableActivePet1.tooltip)
        assert(PetStableStabledPet1.tooltip == "Fang", PetStableStabledPet1.tooltip)
        "#,
    );
}

#[test]
#[cfg(not(feature = "client-mists"))]
fn stabling_the_current_pet_dismisses_it() {
    let env = open_stable(3);
    run(
        &env,
        r#"
        A_Admin.SetPet({ icon = "icon", name = "Fang", level = 42, healthMax = 100 })
        BuyStableSlot()
        assert(UnitExists("pet"))
        PickupStablePet(1)
        ClickStablePet(2)
        assert(not UnitExists("pet"), "a stabled pet is not out")
        "#,
    );
}

#[test]
fn get_pet_food_types_reads_the_current_pet() {
    let env = open_stable(6);
    run(
        &env,
        r##"
        local foods = { GetPetFoodTypes() }
        assert(#foods > 0 and #foods == select("#", GetStablePetFoodTypes(1)))
        "##,
    );
}

#[test]
fn rename_and_abandon_reach_the_current_stable_record() {
    let env = open_stable(6);
    run(
        &env,
        r#"
        A_Admin.SetPet({ icon = "icon", name = "Fang", level = 42, healthMax = 100,
            canRename = true, canAbandon = true })
        PetRename("Rex")
        assert(select(2, GetStablePetInfo(1)) == "Rex")
        PetAbandon()
        assert(select(2, GetStablePetInfo(1)) == nil)
        "#,
    );
}

#[test]
fn swapping_in_a_stabled_pet_dismisses_the_summoned_pet() {
    let stabled = if ACTIVE.is_vanilla_client() { 2 } else { 6 };
    let env = open_stable(stabled);
    run(
        &env,
        &format!(
            r#"
            local move = SetPetSlot or function(origin, destination)
                PickupStablePet(origin)
                ClickStablePet(destination)
            end
            A_Admin.SetPet({{ icon = "icon", name = "Fang", level = 42, healthMax = 100 }})
            PickupStablePet(1)
            ClickStablePet(1)
            assert(UnitExists("pet"), "a drop on its own slot moves nothing")
            move({stabled}, 1)
            assert(select(2, GetStablePetInfo(1)) == "Shadow")
            assert(not UnitExists("pet"), "the old pet is not out")
            "#
        ),
    );
}

/// Return shapes of clean-room answer 197, on a stable with pets in slots 1 and `stabled`.
#[test]
fn stable_functions_return_the_native_shapes() {
    let stabled = if ACTIVE.is_vanilla_client() { 2 } else { 6 };
    let env = open_stable(stabled);
    run(
        &env,
        r##"
        assert(select("#", GetStablePetInfo(3)) == 5)
        local icon, name, level, family, fifth = GetStablePetInfo(3)
        assert(icon == nil and name == nil and level == 0 and family == nil and fifth == nil)
        assert(select(2, GetStablePetInfo(0)) == "Fang", "index 0 is the current pet")
        assert(not pcall(A_Admin.SetStablePetInfo, 0, nil), "slot 0 takes no record")
        assert(select("#", GetStablePetFoodTypes(3)) == 0)
        for _, reader in ipairs({ GetStablePetInfo, GetStablePetFoodTypes,
                PickupStablePet, ClickStablePet }) do
            assert(not pcall(reader, "x"))
        end

        assert(ClickStablePet(1) == true and GetSelectedStablePet() == 1)
        assert(ClickStablePet(3) == true and GetSelectedStablePet() == 0, "empty slot")
        assert(ClickStablePet(1) == true and ClickStablePet(0) == true)
        assert(GetSelectedStablePet() == 0)

        assert(select("#", SetPetStablePaperdoll(CreateFrame("PlayerModel"))) == 0)
        assert(not pcall(SetPetStablePaperdoll, CreateFrame("Frame")))
        "##,
    );
    run(
        &env,
        &format!(
            r##"
            local stabled = {stabled}
            assert(select("#", BuyStableSlot()) == 0)
            ClickStablePet(stabled)
            assert(select("#", PickupStablePet(1)) == 0)
            assert(select("#", ClickStablePet(1)) == 1)
            assert(GetCursorInfo() == nil and GetSelectedStablePet() == stabled)

            PickupStablePet(1)
            assert(ClickStablePet(1) == nil and GetCursorInfo() == nil)

            -- A refused move still returns true and selects the source pet.
            PickupStablePet(1)
            assert(ClickStablePet(300) == true and GetSelectedStablePet() == 1)

            PickupStablePet(1)
            assert(ClickStablePet(stabled) == true and GetCursorInfo() == nil)
            assert(select(2, GetStablePetInfo(1)) == "Shadow")
            assert(GetSelectedStablePet() == stabled, "the selected pet moved")
            "##
        ),
    );
}
