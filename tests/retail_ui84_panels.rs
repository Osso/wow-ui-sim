//! Lane retail-ui84: Retail visible-panel defects found by headless audit.
//!
//! 1. Toy Box: `C_ToyBox.GetToyInfo` for a catalog toy that is not in the
//!    seeded owned list (Hearthstone 6948) must publish the catalog identity
//!    through the original `ToySpellButton_UpdateButton` consumer path
//!    (`Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:322`), which
//!    dereferences `itemID`/`toyName` and falls back to the numeric ID for an
//!    empty name. A wholly unknown ID keeps the empty miss.
//!    Native catalog-miss shape: UNKNOWN pending decompilation reply; the
//!    simulator contract here is INFERRED from the consumer's nil/empty
//!    handling and the seeded-toy precedent in `state_defaults::default_toys`.
//! 2. Achievements: the original `AchievementFrame_SelectAchievement(nil)`
//!    (Back button with empty selection history) and
//!    `ShowAchievementFrameForAchievement(nil)` (bootstrap guild check) must
//!    not error. `IsValidAchievement` / `IsGuildAchievement` answer
//!    false/false for a missing argument; `GetSupercedingAchievements`
//!    stays strict (existing probe contract). Native nil behavior: UNKNOWN
//!    pending decompilation reply; false is INFERRED from the consumers'
//!    guard style (`not C_AchievementInfo.IsValidAchievement(id)` then return).
//! 3. Wardrobe: hovering a populated appearance tile runs
//!    `WardrobeItemsCollectionMixin:SetAppearanceTooltip` ->
//!    `CollectionWardrobeUtil.GetBestVisibilityWarning` ->
//!    `model:IsSlotVisible(slotID)` (`CollectionsUtil.lua:456`). The model
//!    must answer the slot-visibility query instead of nil-method error.
//!    Native slot visibility for a normal player: UNKNOWN pending reply;
//!    true is INFERRED (no Dracthyr-style invisibility warning by default).
#![cfg(all(feature = "gui", feature = "client-retail"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

fn plain_env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

#[test]
fn retail84_toy_info_publishes_catalog_identity_for_unowned_toy() {
    let env = plain_env();
    env.exec(
        r#"
        local itemID, name, icon = C_ToyBox.GetToyInfo(6948)
        assert(itemID == 6948, 'catalog toy keeps its itemID: ' .. tostring(itemID))
        assert(name == 'Hearthstone', 'catalog toy name: ' .. tostring(name))
        assert(type(icon) == 'number' and icon > 0, 'catalog toy icon: ' .. tostring(icon))
        local secondID, secondName = C_ToyBox.GetToyInfo(18705)
        assert(secondID == 18705, 'second catalog toy keeps its itemID')
        assert(secondName == 'Mature Black Dragon Sinew',
            'second catalog toy name: ' .. tostring(secondName))
        "#,
    )
    .unwrap();
}

#[test]
fn retail84_toy_info_unknown_id_keeps_empty_miss_and_owned_toy_unchanged() {
    let env = plain_env();
    env.exec(
        r#"
        local itemID, name, icon = C_ToyBox.GetToyInfo(999999999)
        assert(itemID == 0, 'unknown toy id miss: ' .. tostring(itemID))
        assert(name == '', 'unknown toy name miss')
        assert(icon == 0, 'unknown toy icon miss')
        local ownedID, ownedName, ownedIcon = C_ToyBox.GetToyInfo(13379)
        assert(ownedID == 13379, 'owned toy identity unchanged')
        assert(ownedName == 'Piccolo of the Flaming Fire', 'owned toy name unchanged')
        assert(ownedIcon == 133942, 'owned toy icon unchanged')
        "#,
    )
    .unwrap();
}

#[test]
fn retail84_achievement_selectors_tolerate_missing_id() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_AchievementUI"]);
    env.exec(
        r#"
        assert(AchievementFrame:IsShown() or true)
        ToggleAchievementFrame()
        assert(AchievementFrame:IsShown(), 'achievement frame shown')
        AchievementFrame_SelectAchievement(nil)
        assert(C_AchievementInfo.IsValidAchievement(nil) == false,
            'missing id is not a valid achievement')
        assert(C_AchievementInfo.IsGuildAchievement(nil) == false,
            'missing id is not a guild achievement')
        local relations = C_AchievementInfo.GetSupercedingAchievements(999999)
        assert(type(relations) == 'table' and next(relations) == nil,
            'unknown id has no superceding relations')
        HideUIPanel(AchievementFrame)
        ShowAchievementFrameForAchievement(nil)
        "#,
    )
    .unwrap();
}

#[test]
fn retail84_wardrobe_appearance_hover_publishes_tooltip_without_nil_method() {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(
        r#"
        if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
        ToggleCollectionsJournal(5)
        if A_Admin and A_Admin.AdvanceTime then pcall(A_Admin.AdvanceTime, 1) end
        local models = WardrobeCollectionFrame.ItemsCollectionFrame.Models
        assert(models and models[1], 'wardrobe models populated')
        assert(models[1]:IsShown(), 'first wardrobe model shown')
        GameTooltip:Hide()
        if A_Admin and A_Admin.SetMouseOverFrame then A_Admin.SetMouseOverFrame(models[1]) end
        local entered = models[1].OnEnter
        assert(entered ~= nil, 'wardrobe model exposes OnEnter')
        entered(models[1])
        assert(GameTooltip:IsShown(), 'wardrobe appearance tooltip must show')
        local firstLine = GameTooltipTextLeft1 and GameTooltipTextLeft1:GetText() or ''
        assert(firstLine ~= '', 'wardrobe tooltip title must be present')
        "#,
    )
    .unwrap();
}
