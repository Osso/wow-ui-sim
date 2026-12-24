use super::{open_env, run};

/// The current pet in slot 0 and one stabled pet in slot 1.
const SUPPLY_PETS: &str = r#"
    local function pet(slot, name)
        return { slotID = slot, icon = 132203, level = 80, displayID = 1, uiModelSceneID = 1,
            petNumber = slot + 1, creatureID = 1, specID = 74, name = name, familyName = "Wolf",
            specialization = "Ferocity", type = "Beast", isFavorite = false, isExotic = false,
            petAbilities = {}, specAbilities = {} }
    end
    A_Admin.SetStablePetInfo(0, pet(0, "Fang"))
    A_Admin.SetStablePetInfo(1, pet(1, "Shadow"))
"#;

#[test]
fn stable_window_lists_pets_and_sells_a_slot() {
    let env = open_env();
    run(&env, SUPPLY_PETS);
    run(
        &env,
        r#"
        A_Admin.SetMoney(1000)
        A_Admin.OpenPetStable()
        assert(PetStableFrame:IsVisible(), "stable window")
        assert(PetStableLevelText:GetText():find("Fang"), PetStableLevelText:GetText())
        assert(PetStableStabledPet1:IsEnabled() == 0, "slot is not bought")
        "#,
    );
    run(
        &env,
        r#"
        PetStablePurchaseButton:Click()
        StaticPopup1Button1:Click()
        assert(GetMoney() == 500, GetMoney())
        assert(PetStableStabledPet1:IsEnabled() == 1)
        assert(PetStableStabledPet1.tooltip == "Shadow", PetStableStabledPet1.tooltip)
        "#,
    );
}

#[test]
fn swapping_in_a_stabled_pet_dismisses_the_summoned_pet() {
    let env = open_env();
    run(&env, SUPPLY_PETS);
    run(
        &env,
        r#"
        A_Admin.SetPet({ icon = "icon", name = "Fang", level = 80, healthMax = 100 })
        A_Admin.OpenPetStable()
        PickupStablePet(0)
        ClickStablePet(0)
        assert(UnitExists("pet"), "a drop on its own slot moves nothing")
        PickupStablePet(1)
        ClickStablePet(0)
        assert(select(2, GetStablePetInfo(0)) == "Shadow")
        assert(not UnitExists("pet"), "the old pet is not out")
        "#,
    );
}

#[test]
fn stabling_the_current_pet_dismisses_it() {
    let env = open_env();
    run(&env, SUPPLY_PETS);
    run(
        &env,
        r#"
        A_Admin.SetPet({ icon = "icon", name = "Fang", level = 80, healthMax = 100 })
        A_Admin.SetMoney(1000000)
        A_Admin.OpenPetStable()
        PetStablePurchaseButton:Click()
        StaticPopup1Button1:Click()
        PetStablePurchaseButton:Click()
        StaticPopup1Button1:Click()
        assert(UnitExists("pet"))
        PickupStablePet(0)
        ClickStablePet(2)
        assert(not UnitExists("pet"), "a stabled pet is not out")
        assert(PetStableStabledPet2.tooltip == "Fang", PetStableStabledPet2.tooltip)
        assert(PetStableCurrentPet.tooltip == EMPTY_STABLE_SLOT, PetStableCurrentPet.tooltip)
        "#,
    );
}
