//! The stock engraving window over `A_Admin` runes, and the `C_Engraving` filters.
#![cfg(classic_client_api)]

use wow_ui_sim::loader::{discover_blizzard_startup_addons_for_screen, load_startup_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

const RUNES: &str = r#"
    local function rune(id, name, slot, known, equipped)
        A_Admin.SetEngravingRune({
            skillLineAbilityID = id, itemEnchantmentID = id + 100, name = name,
            iconTexture = 134400, equipmentSlot = slot, level = 1,
            learnedAbilitySpellIDs = { id + 200 }, known = known, equipped = equipped,
        })
    end
    rune(41001, "Test Chest Rune", 5, true, true)
    rune(41002, "Test Chest Second Rune", 5, false, false)
    rune(42001, "Test Legs Rune", 7, true, false)

    function WindowRows()
        local rows = {}
        local index = 1
        while _G["EngravingFrameHeader" .. index] do
            local header = _G["EngravingFrameHeader" .. index]
            if header:IsShown() then rows[#rows + 1] = "header:" .. header.filter end
            index = index + 1
        end
        for _, button in ipairs(EngravingFrame.scrollFrame.buttons) do
            if button:IsShown() then rows[#rows + 1] = button.tooltipName end
        end
        return table.concat(rows, ",")
    end

    function AssertRows(expected)
        EngravingFrame_UpdateRuneList(EngravingFrame)
        assert(WindowRows() == expected, WindowRows())
    end
"#;

fn load_game_ui() -> WowLuaEnv {
    let ui = crate::common::blizzard_ui_dir();
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
            .unwrap_or_else(|error| panic!("load {:?}: {error}", addon.toc_path));
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

fn open_window(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetEngravingEnabled(true)
        assert(LoadAddOn("Blizzard_EngravingUI"))
        EngravingFrame:Show()
        "#,
    )
    .expect("open the stock engraving window");
}

fn assert_no_errors(env: &WowLuaEnv) {
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn engraving_window_without_runes_is_empty() {
    let env = load_game_ui();
    open_window(&env);
    env.exec(
        r##"
        assert(#C_Engraving.GetRuneCategories(false, false) == 0)
        assert(select("#", C_Engraving.GetExclusiveCategoryFilter()) == 1)
        assert(C_Engraving.GetExclusiveCategoryFilter() == nil)
        local known, max = C_Engraving.GetNumRunesKnown()
        assert(known == 0 and max == 0)
        assert(EngravingFrame.scrollFrame.emptyText:IsShown())
        "##,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[test]
fn engraving_window_lists_known_runes_and_collapses_a_category() {
    let env = load_game_ui();
    env.exec(RUNES).unwrap();
    open_window(&env);
    env.exec(
        r#"
        AssertRows("header:5,header:7,Test Chest Rune,Test Legs Rune")
        RuneHeader_OnClick(EngravingFrameHeader1)
        AssertRows("header:5,header:7,Test Legs Rune")
        RuneHeader_OnClick(EngravingFrameHeader1)
        AssertRows("header:5,header:7,Test Chest Rune,Test Legs Rune")

        assert(#C_Engraving.GetRunesForCategory(5, false) == 2)
        local known, max = C_Engraving.GetNumRunesKnown(5)
        assert(known == 1 and max == 2)
        "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[test]
fn engraving_window_follows_the_category_equipped_and_search_filters() {
    let env = load_game_ui();
    env.exec(RUNES).unwrap();
    open_window(&env);
    env.exec(
        r#"
        C_Engraving.AddExclusiveCategoryFilter(7)
        AssertRows("header:7,Test Legs Rune")
        assert(#C_Engraving.GetRuneCategories(false, true) == 2)
        C_Engraving.ClearExclusiveCategoryFilter()

        C_Engraving.EnableEquippedFilter(true)
        AssertRows("header:5,Test Chest Rune")
        C_Engraving.EnableEquippedFilter(false)

        C_Engraving.SetSearchFilter("legs")
        AssertRows("header:7,Test Legs Rune")
        "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[test]
fn rune_queries_and_casting_read_the_supplied_runes() {
    let env = load_game_ui();
    env.exec(RUNES).unwrap();
    open_window(&env);
    env.exec(
        r#"
        assert(C_Engraving.IsKnownRuneSpell(41201) and not C_Engraving.IsKnownRuneSpell(41202))
        assert(C_Engraving.IsRuneEquipped(41001) and not C_Engraving.IsRuneEquipped(42001))
        assert(C_Engraving.IsEquipmentSlotEngravable(5))
        assert(not C_Engraving.IsEquipmentSlotEngravable(6))
        assert(C_Engraving.GetRuneForEquipmentSlot(5).skillLineAbilityID == 41001)
        assert(C_Engraving.GetRuneForEquipmentSlot(7) == nil)

        local rune = EngravingFrame.scrollFrame.buttons[2]
        assert(rune.skillLineAbilityID)
        RuneSpellButton_OnEnter(rune)
        assert(GameTooltipTextLeft1:GetText() == rune.tooltipName)

        C_Engraving.CastRune(41002)
        assert(C_Engraving.GetCurrentRuneCast() == nil, "an unknown rune is not cast")
        C_Engraving.CastRune(42001)
        assert(C_Engraving.GetCurrentRuneCast().skillLineAbilityID == 42001)
        "#,
    )
    .unwrap();
}
