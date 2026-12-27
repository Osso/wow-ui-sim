#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;

fn replay(input: &str, script: &str) {
    let env = forever_game_env();
    crate::common::collection_rows::supply_toys(&env);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(&format!("{input}\n{script}")).unwrap();
}

#[test]
fn audit57_mount_uncollect_brown_horse() {
    audit57_mount("local mountID, collected = 6, false");
}
#[test]
fn audit57_mount_collect_deathcharger() {
    audit57_mount("local mountID, collected = 69, true");
}
fn audit57_mount(input: &str) {
    replay(input, AUDIT57_MOUNT);
}
const AUDIT57_MOUNT: &str = r#"
    ToggleCollectionsJournal(1); A_Admin.AdvanceTime(.6)
    assert(MountJournal:IsEventRegistered('MOUNT_JOURNAL_USABILITY_CHANGED'), 'mount consumer selected')
    assert(MountJournal.MountCount.Count:GetText() == '9', 'initial mount count')
    local box = MountJournal.ScrollBox
    local function matches(data) return data.mountID == mountID end
    local function row()
        box:ScrollToElementDataByPredicate(matches)
        A_Admin.AdvanceTime(.6)
        return assert(box:FindFrameByPredicate(function(_, data) return matches(data) end), 'mount row')
    end
    assert(select(11, C_MountJournal.GetMountInfoByID(mountID)) ~= collected, 'initial mount state')
    local before = row()
    assert((before.name:GetFontObject() == GameFontDisable) == collected, 'initial mount row font')
    A_Admin.SetMountCollected(mountID, collected); A_Admin.AdvanceTime(.6)
    assert(select(11, C_MountJournal.GetMountInfoByID(mountID)) == collected, 'mount getter')
    local expected = collected and '10' or '8'
    assert(MountJournal.MountCount.Count:GetText() == expected, 'stale mount count for '..mountID)
    local after = row()
    assert((after.name:GetFontObject() == GameFontDisable) == (not collected), 'stale mount row font '..mountID)
    assert(after.DragButton:IsEnabled() == collected, 'stale mount drag '..mountID)
    assert(math.abs(after.icon:GetAlpha() - (collected and 1 or 0.25)) < 0.001, 'stale mount alpha '..mountID)
"#;

#[test]
fn audit57_pet_uncollect_squirrel() {
    audit57_pet("local speciesID, collected = 39, false");
}
#[test]
fn audit57_pet_collect_green_dragon() {
    audit57_pet("local speciesID, collected = 757, true");
}
fn audit57_pet(input: &str) {
    replay(input, AUDIT57_PET);
}
const AUDIT57_PET: &str = r#"
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.6)
    assert(PetJournal:IsEventRegistered('PET_JOURNAL_LIST_UPDATE'), 'pet consumer selected')
    assert(PetJournal.PetCount.Count:GetText() == '9', 'initial pet count')
    local function row()
        local f = EnumerateFrames()
        while f do
            if f.speciesID == speciesID and f.name and f:IsVisible() then return f end
            f = EnumerateFrames(f)
        end
        error('pet row')
    end
    local function owned()
        for k = 1, C_PetJournal.GetNumPets() do
            local _, sp, isOwned = C_PetJournal.GetPetInfoByIndex(k)
            if sp == speciesID then return isOwned end
        end
    end
    assert(owned() ~= collected, 'initial pet state')
    assert(row().owned == (not collected), 'initial pet row')
    A_Admin.SetPetCollected(speciesID, collected); A_Admin.AdvanceTime(.6)
    assert(owned() == collected, 'pet getter')
    local expected = collected and '10' or '8'
    assert(PetJournal.PetCount.Count:GetText() == expected, 'stale pet count for '..speciesID)
    local after = row()
    assert(after.owned == collected, 'stale pet row owned '..speciesID)
    assert(after.dragButton:IsEnabled() == collected, 'stale pet drag '..speciesID)
    assert(after.icon:IsDesaturated() == (not collected), 'stale pet icon '..speciesID)
"#;

#[test]
fn audit57_toy_uncollect_reflector() {
    audit57_toy("local itemID = 18639");
}
#[test]
fn audit57_toy_uncollect_enlarger() {
    audit57_toy("local itemID = 18660");
}
fn audit57_toy(input: &str) {
    replay(input, AUDIT57_TOY);
}
const AUDIT57_TOY: &str = r#"
    ToggleCollectionsJournal(3); A_Admin.AdvanceTime(.6)
    assert(ToyBox:IsEventRegistered('TOYS_UPDATED'), 'toy consumer selected')
    assert(ToyBox.ProgressTracker.Count:GetText() == '9', 'initial toy count')
    assert(PlayerHasToy(itemID), 'initial toy owned')
    local function btn()
        for i = 1, 18 do
            local b = ToyBox.iconsFrame['spellButton'..i]
            if b and b.itemID == itemID then return b end
        end
        error('toy button')
    end
    local before = btn()
    assert(before.slotFrameCollected:IsShown() and not before.slotFrameUncollected:IsShown(), 'initial toy frames')
    A_Admin.SetToyCollected(itemID, false); A_Admin.AdvanceTime(.6)
    assert(not PlayerHasToy(itemID), 'toy getter')
    assert(ToyBox.ProgressTracker.Count:GetText() == '8', 'stale toy progress for '..itemID)
    local after = btn()
    assert(after.slotFrameUncollected:IsShown() and not after.slotFrameCollected:IsShown(), 'stale toy art '..itemID)
"#;

#[test]
fn audit57_legacy_challenge_627_earns() {
    audit57_legacy("local filteredIndex = 1");
}
#[test]
fn audit57_legacy_challenge_728_earns() {
    audit57_legacy("local filteredIndex = 2");
}
fn audit57_legacy(input: &str) {
    replay(input, AUDIT57_LEGACY);
}
const AUDIT57_LEGACY: &str = r#"
    ToggleLegacyChallenges(); A_Admin.AdvanceTime(.6); A_Admin.AdvanceTime(.6)
    local page = assert(LegacySystemFrame.ChallengesPage, 'legacy page')
    assert(page:IsEventRegistered('ACHIEVEMENT_EARNED'), 'legacy consumer selected')
    local id = GetFilteredAchievementID(filteredIndex)
    LegacySystemFrame:SelectChallenge(id)
    A_Admin.AdvanceTime(.6); A_Admin.AdvanceTime(.6); A_Admin.AdvanceTime(.6)
    local sb = page.DetailPane.ScrollBox
    local function btn()
        return assert(sb:FindFrameByPredicate(function(_, d) return d.id == id end), 'challenge button')
    end
    local function complete()
        local cat = GetAchievementCategory(id)
        local total = select(1, GetCategoryNumAchievements(cat))
        for ix = 1, total do
            local a, _, _, cc = GetAchievementInfo(cat, ix)
            if a == id then return cc end
        end
    end
    assert(not complete(), 'initial challenge incomplete')
    local before = btn()
    assert(before.completed ~= true, 'initial challenge art realised')
    local bgBefore = before.Background:GetAtlas()
    A_Admin.SetAchievementEarned(id, true); A_Admin.AdvanceTime(.6); A_Admin.AdvanceTime(.6)
    assert(complete(), 'challenge getter')
    local after = btn()
    assert(after.completed == true, 'stale challenge completed for '..id)
    assert(after.Background:GetAtlas() ~= bgBefore, 'stale challenge art for '..id)
"#;
