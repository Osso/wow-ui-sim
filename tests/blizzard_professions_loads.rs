use std::path::PathBuf;

use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::loader::{discover_all_blizzard_addons, find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn professions_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_Professions")
}

fn professions_toc() -> PathBuf {
    professions_dir().join("Blizzard_Professions.toc")
}

const PROFESSIONS_TOC_FILES: &[&str] = &[
    "Blizzard_Professions_Bootstrap.lua",
    "Blizzard_ProfessionsRankBar.xml",
    "Blizzard_ProfessionsGuildMemberList.xml",
    "Blizzard_ProfessionsCraftingOutputLog.xml",
    "Blizzard_ProfessionsRecipeLevel.xml",
    "Blizzard_ProfessionsCrafting.xml",
    "Blizzard_ProfessionsInspectRecipe.xml",
    "Blizzard_ProfessionsSpecializationsTemplates.xml",
    "Blizzard_ProfessionsSpecializations.xml",
    "Blizzard_ProfessionsCrafterOrderView.xml",
    "Blizzard_ProfessionsCrafterOrderPage.xml",
    "Blizzard_ProfessionsFrame.xml",
    "Blizzard_ProfessionsRegistration.lua",
    "Localization.lua",
];

const REQUIRED_DEPS: &[&str] = &[
    "Blizzard_ProfessionsTemplates",
    "Blizzard_SharedTalentUI",
    "Blizzard_Colors",
    "Blizzard_HelpPlate",
    "Blizzard_GameMenuEsc",
];

// The unified PTR TOC also depends on Blizzard_ProfessionsBook.
const PTR_REQUIRED_DEPS: &[&str] = &[
    "Blizzard_ProfessionsTemplates",
    "Blizzard_SharedTalentUI",
    "Blizzard_Colors",
    "Blizzard_HelpPlate",
    "Blizzard_ProfessionsBook",
    "Blizzard_GameMenuEsc",
];

fn required_deps() -> &'static [&'static str] {
    if toc_layout::unified_toc_tree() {
        PTR_REQUIRED_DEPS
    } else {
        REQUIRED_DEPS
    }
}

// The unified PTR TOC lists the Lua siblings of the Crafting, Frame, and
// OutputLog XML files and the shared FrameBase XML explicitly.
const PTR_PROFESSIONS_TOC_FILES: &[&str] = &[
    "Blizzard_Professions_Bootstrap.lua",
    "Blizzard_ProfessionsGuildMemberList.xml",
    "Blizzard_ProfessionsCraftingOutputLog.xml",
    "Blizzard_ProfessionsRecipeLevel.xml",
    "Blizzard_ProfessionsCrafting.lua",
    "Blizzard_ProfessionsCrafting.xml",
    "Blizzard_ProfessionsInspectRecipe.xml",
    "Blizzard_ProfessionsSpecializationsTemplates.xml",
    "Blizzard_ProfessionsSpecializations.xml",
    "Blizzard_ProfessionsCrafterOrderView.xml",
    "Blizzard_ProfessionsCrafterOrderPage.xml",
    "Blizzard_ProfessionsFrame.lua",
    "Blizzard_ProfessionsCraftingOutputLog.lua",
    "Blizzard_ProfessionsFrameBase.xml",
    "Mainline/Blizzard_ProfessionsFrame.xml",
    "Blizzard_ProfessionsRegistration.lua",
    "Localization.lua",
];

// The pinned Forever TOC resolves `[Game]` to Camelot, so it lists the Camelot
// Crafting/Frame/OutputLog overrides and excludes the Mainline frame XML.
const FOREVER_PROFESSIONS_TOC_FILES: &[&str] = &[
    "Blizzard_Professions_Bootstrap.lua",
    "Blizzard_ProfessionsGuildMemberList.xml",
    "Blizzard_ProfessionsCraftingOutputLog.xml",
    "Blizzard_ProfessionsRecipeLevel.xml",
    "Blizzard_ProfessionsCrafting.lua",
    "Camelot/Blizzard_ProfessionsCrafting.lua",
    "Blizzard_ProfessionsCrafting.xml",
    "Blizzard_ProfessionsInspectRecipe.xml",
    "Blizzard_ProfessionsSpecializationsTemplates.xml",
    "Blizzard_ProfessionsSpecializations.xml",
    "Blizzard_ProfessionsCrafterOrderView.xml",
    "Blizzard_ProfessionsCrafterOrderPage.xml",
    "Blizzard_ProfessionsFrame.lua",
    "Camelot/Blizzard_ProfessionsFrame.lua",
    "Blizzard_ProfessionsCraftingOutputLog.lua",
    "Camelot/Blizzard_ProfessionsCraftingOutputLog.lua",
    "Blizzard_ProfessionsFrameBase.xml",
    "Camelot/Blizzard_ProfessionsFrame.xml",
    "Blizzard_ProfessionsRegistration.lua",
    "Localization.lua",
];

fn professions_toc_files() -> &'static [&'static str] {
    if toc_layout::forever() {
        FOREVER_PROFESSIONS_TOC_FILES
    } else if toc_layout::unified_toc_tree() {
        PTR_PROFESSIONS_TOC_FILES
    } else {
        PROFESSIONS_TOC_FILES
    }
}

const PUBLIC_MIXIN_GLOBALS: &[&str] = &[
    "ProfessionsMixin",
    "ProfessionsCraftingPageMixin",
    "ProfessionsCraftingOrderPageMixin",
    "ProfessionsCrafterOrderViewMixin",
    "ProfessionsCraftingOutputLogMixin",
    "ProfessionsRankBarMixin",
    "ProfessionsRecipeLevelBarMixin",
    "ProfessionsSpecFrameMixin",
    "ProfessionsSpecPathMixin",
    "InspectRecipeMixin",
];

const NAMED_NON_VIRTUAL_TOP_LEVEL_FRAMES: &[&str] = &["ProfessionsFrame", "InspectRecipeFrame"];

const SAVED_VARIABLES_PER_CHARACTER: &[&str] = &[
    "g_professionsSpecsSelectedTabs",
    "g_professionsSpecsSelectedPaths",
];

// Literal cached inputs absent from Wrath manifest1-382/cache; behavior cases stay enabled.
retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_find_toc_resolves_bare_variant() {
    let resolved = find_toc_file(&professions_dir()).expect("Blizzard_Professions TOC resolves");
    assert_eq!(
        resolved,
        professions_toc(),
        "Blizzard_Professions ships exactly one bare TOC — no `_Mainline.toc` variant. \
         The addon is gated by `## AllowLoadGameType: mainline` in the bare TOC body, \
         not by a flavor-suffixed TOC file"
    );

    let mainline = professions_dir().join("Blizzard_Professions_Mainline.toc");
    assert!(
        !mainline.exists(),
        "There must be NO `_Mainline.toc` at {} — the bare TOC carries the mainline gate \
         via the AllowLoadGameType directive instead",
        mainline.display()
    );
}
}

retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_toc_declares_lod_mainline_game_only_addon() {
    let toc = TocFile::from_file(&professions_toc()).expect("Blizzard_Professions TOC parses");

    assert!(
        toc.is_load_on_demand(),
        "TOC must declare `## LoadOnDemand: 1` — the Professions panel is heavyweight \
         (~9000 lines across 13 Lua files + 11 XML files, ~46KB Lua) and is loaded \
         explicitly via UIParentLoadAddOn / C_AddOns.LoadAddOn('Blizzard_Professions') when the \
         player first opens a profession window"
    );
    assert!(!toc.is_load_first());
    assert!(
        !toc.is_secure_env(),
        "TOC must NOT declare `## UseSecureEnvironment:` — professions UI is non-protected"
    );

    assert!(
        !toc.is_game_type_restricted(),
        "TOC declares `## AllowLoadGameType: mainline` but `is_game_type_restricted` at \
         src/toc.rs:294-302 returns FALSE for `mainline` / `standard` (treated as the \
         unrestricted default). The flag only fires for non-mainline gates like \
         `plunderstorm` / `classic` / `wowhack`. So while the TOC IS technically \
         retail-gated in raw bytes, the simulator's restriction predicate considers \
         this a baseline-mainline addon — pinned in `toc_declares_metadata_in_raw_bytes` \
         via the `## AllowLoadGameType: mainline` substring check"
    );

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "`## AllowLoad: game` (lowercase) must enable Game screen — the panel is in-world \
         only"
    );
    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        assert!(
            !toc.allows_screen(screen),
            "`## AllowLoad: game` must EXCLUDE {screen:?} — no profession state outside \
             the game world"
        );
    }
}
}

retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_toc_declares_five_dependencies() {
    let toc = TocFile::from_file(&professions_toc()).expect("Blizzard_Professions TOC parses");

    let dependencies = toc.dependencies();
    let deps: Vec<&str> = dependencies.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        deps,
        required_deps(),
        "TOC declares ProfessionsTemplates, SharedTalentUI, Colors, \
         HelpPlate, and GameMenuEsc in published order; the unified PTR \
         TOC also declares Blizzard_ProfessionsBook"
    );

    assert!(
        toc.optional_deps().is_empty(),
        "Zero `## OptionalDeps:` — every dependency is hard-required"
    );
}
}

retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_toc_declares_two_per_character_saved_vars() {
    let toc = TocFile::from_file(&professions_toc()).expect("Blizzard_Professions TOC parses");

    let account_wide = toc.saved_variables();
    assert!(
        account_wide.is_empty(),
        "Zero account-wide `## SavedVariables:` — the parser's `saved_variables()` at \
         src/toc.rs:316-328 only collects `SavedVariables` / `SavedVariablesMachine`, \
         neither of which Blizzard_Professions declares"
    );

    let per_character = toc.saved_variables_per_character();
    let per_char: Vec<&str> = per_character.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        per_char, SAVED_VARIABLES_PER_CHARACTER,
        "TOC must declare exactly 2 `## SavedVariablesPerCharacter:` entries — \
         g_professionsSpecsSelectedTabs (last-selected spec tab per known profession, \
         keyed by skillLineID — restores the player's tab pick across reloads), and \
         g_professionsSpecsSelectedPaths (last-selected spec talent-tree path per \
         profession, used by ProfessionsSpecFrameMixin:RestoreSelectedPath to reseat \
         the path-of-investment view). Per-character (NOT per-account) because both \
         vary per alt: a player's BS spec on warrior differs from their JC spec on \
         rogue. Read via `saved_variables_per_character()` at src/toc.rs:331-340 \
         (separate accessor from `saved_variables()`)"
    );
}
}

retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_toc_declares_metadata_in_raw_bytes() {
    let raw =
        std::fs::read_to_string(professions_toc()).expect("Blizzard_Professions TOC reads utf-8");
    assert!(
        raw.contains("## Title: Blizzard Professions"),
        "TOC must declare `## Title: Blizzard Professions` — SPACE-AND-PROSE form (NOT \
         the underscored-camelcase `Blizzard_Professions` directory name) because this \
         is a player-facing panel, not a developer-facing library"
    );
    assert!(
        raw.contains("## Author: Blizzard Entertainment"),
        "TOC must declare `## Author: Blizzard Entertainment` exactly"
    );
    assert!(
        raw.contains("## LoadOnDemand: 1"),
        "TOC must declare `## LoadOnDemand: 1` exactly — eager-load would slow boot for \
         every player whether or not they ever open a profession panel"
    );
    assert!(
        raw.contains("## AllowLoad: game"),
        "TOC must declare `## AllowLoad: game` (lowercase) — case-insensitive matching \
         still routes through the Game-only screen gate"
    );
    assert!(
        raw.contains("## AllowLoadGameType: mainline"),
        "TOC must declare `## AllowLoadGameType: mainline` — retail-only gate"
    );
    let expected_deps_line: &str = if toc_layout::unified_toc_tree() {
        "## Dependencies: Blizzard_ProfessionsTemplates, Blizzard_SharedTalentUI, \
         Blizzard_Colors, Blizzard_HelpPlate, Blizzard_ProfessionsBook, Blizzard_GameMenuEsc"
    } else {
        "## Dependencies: Blizzard_ProfessionsTemplates, Blizzard_SharedTalentUI, \
         Blizzard_Colors, Blizzard_HelpPlate, Blizzard_GameMenuEsc"
    };
    assert!(
        raw.contains(expected_deps_line),
        "TOC must declare all dependencies on one comma-separated line: {expected_deps_line}"
    );
    assert!(
        raw.contains(
            "## SavedVariablesPerCharacter: g_professionsSpecsSelectedTabs, \
             g_professionsSpecsSelectedPaths"
        ),
        "TOC must declare the 2 per-character saved vars on one comma-separated line"
    );

    assert!(
        !raw.contains("## SavedVariables:"),
        "TOC must NOT declare account-wide `## SavedVariables:` — both stored values are \
         per-character"
    );
    assert!(
        !raw.contains("## OptionalDeps"),
        "TOC must NOT declare `## OptionalDeps:` — every dep is hard-required"
    );
    assert!(
        !raw.contains("## RequiredDep"),
        "TOC must NOT declare `## RequiredDep:` / `## RequiredDeps:` — uses the \
         canonical `Dependencies:` form"
    );
    assert!(
        !raw.contains("## UseSecureEnvironment"),
        "TOC must NOT declare `## UseSecureEnvironment:` — non-protected UI"
    );
    assert!(
        !raw.contains("## DefaultState"),
        "TOC must NOT declare `## DefaultState:` — defaults to enabled when omitted, \
         and a LoadOnDemand addon being disabled would make the panel unreachable"
    );
    assert!(
        !raw.contains("## Version"),
        "TOC must NOT declare `## Version:` — unversioned"
    );
}
}

retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_toc_lists_bootstrap_then_thirteen_files_in_canonical_load_order() {
    let toc = TocFile::from_file(&professions_toc()).expect("Blizzard_Professions TOC parses");
    let listed: Vec<String> = toc
        .files
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        listed,
        professions_toc_files(),
        "The TOC lists its bootstrap first, then the XML entries, the \
         registration Lua, and Localization. The unified PTR TOC lists the \
         Lua siblings of the Crafting, Frame, and OutputLog XML files and the \
         shared FrameBase XML explicitly"
    );
}
}

#[test]
fn blizzard_professions_does_not_appear_in_eager_discovery() {
    let ui = blizzard_ui_dir();

    for screen in [
        ScreenKind::Game,
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        let found = addons
            .iter()
            .any(|(name, _)| name == "Blizzard_Professions");
        assert!(
            !found,
            "Blizzard_Professions must NOT appear in eager discovery for {screen:?} — \
             `## LoadOnDemand: 1` excludes it from auto-load. discovered via explicit \
             C_AddOns.LoadAddOn('Blizzard_Professions') when the player first opens a \
             profession window"
        );
    }
}

retail_ptr_forever_toc_fixture! {
#[test]
fn blizzard_professions_appears_in_full_addon_inventory() {
    let inventory = discover_all_blizzard_addons(&blizzard_ui_dir());
    let found = inventory
        .iter()
        .any(|(name, _)| name == "Blizzard_Professions");
    assert!(
        found,
        "Blizzard_Professions must appear in `discover_all_blizzard_addons` — the \
         unfiltered inventory at src/loader/mod.rs lists every parseable Blizzard_* TOC \
         regardless of LoadOnDemand gating"
    );
}
}

prefork_full_ui_case! {
fn blizzard_professions_loads_explicitly_after_dependencies(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    let ui = blizzard_ui_dir();
    let templates_toc = ui
        .join("Blizzard_ProfessionsTemplates")
        .join("Blizzard_ProfessionsTemplates.toc");
    let shared_talent_toc = ui
        .join("Blizzard_SharedTalentUI")
        .join("Blizzard_SharedTalentUI.toc");
    load_addon(&env.loader_env(), &templates_toc)
        .expect("Blizzard_ProfessionsTemplates loads cleanly");
    load_addon(&env.loader_env(), &shared_talent_toc)
        .expect("Blizzard_SharedTalentUI loads cleanly");

    load_addon(&env.loader_env(), &professions_toc())
        .expect("Blizzard_Professions loads via Rust loader");

    let load_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| {
            message.contains("Blizzard_Professions") || message.contains("ProfessionsFrame")
        })
        .cloned()
        .collect();
    assert!(
        load_errors.is_empty(),
        "Blizzard_Professions emitted addon-specific Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );
}
}

/// The two ticks in which `OpenRecipe` changes the data source (clean-room answer 230).
#[cfg(modern_retail_api)]
fn run_data_source_change(env: &WowLuaEnv) {
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
}

#[cfg(modern_retail_api)]
prefork_full_ui_case! {
fn profession_spec_consumer_uses_supplied_skill_line_config_and_tabs(env: &WowLuaEnv) {
    let ui = blizzard_ui_dir();
    let templates_toc = ui
        .join("Blizzard_ProfessionsTemplates")
        .join("Blizzard_ProfessionsTemplates.toc");
    let shared_talent_toc = ui
        .join("Blizzard_SharedTalentUI")
        .join("Blizzard_SharedTalentUI.toc");
    load_addon(&env.loader_env(), &templates_toc)
        .expect("Blizzard_ProfessionsTemplates should load");
    load_addon(&env.loader_env(), &shared_talent_toc)
        .expect("Blizzard_SharedTalentUI should load");
    load_addon(&env.loader_env(), &professions_toc())
        .expect("Blizzard_Professions should load");

    env.exec(
        r#"
        -- Retail opens the newest expansion line that the character knows.
        local smithing, mining = 164, 186
        if WOW_PROJECT_ID == WOW_PROJECT_MAINLINE then smithing, mining = 2907, 2916 end
        A_Admin.SetProfessionSpecSkillLines({
            {skillLineID = smithing, configID = 8101, specTabIDs = {9101}},
            {
                skillLineID = mining,
                configID = 8202,
                specTabIDs = {9202},
                currency = {numAvailable = 12, currencyName = "Mining Marks"},
            },
        })
        A_Admin.SetProfessionSpecTabInfo(9101, {
            rootNodeID = 90101, name = "Blacksmithing Spec",
            description = "", rootIconID = 0, highlights = {},
        })
        A_Admin.SetProfessionSpecTabInfo(9202, {
            rootNodeID = 90202, name = "Mining Spec",
            description = "", rootIconID = 0, highlights = {},
        })

        assert(C_TradeSkillUI.OpenTradeSkill(164))
        assert(ProfessionsFrame:IsShown())
        ProfessionsFrame.TabSystem.tabs[ProfessionsFrame.specializationsTabID]:Click("LeftButton")
        assert(ProfessionsFrame.SpecPage:IsShown())
        assert(ProfessionsFrame.SpecPage.professionInfo.professionID == smithing)
        assert(C_ProfSpecs.GetDefaultSpecSkillLine() == smithing)
        assert(C_ProfSpecs.ShouldShowSpecTab())
        assert(C_ProfSpecs.SkillLineHasSpecialization(smithing))
        assert(C_ProfSpecs.GetConfigIDForSkillLine(smithing) == 8101)
        assert(C_ProfSpecs.GetSpecTabIDsForSkillLine(smithing)[1] == 9101)
        local currency = C_ProfSpecs.GetCurrencyInfoForSkillLine(smithing)
        assert(currency.numAvailable == 0 and currency.currencyName == "")
        local specTabInfo = C_ProfSpecs.GetSpecTabInfo()
        assert(specTabInfo.enabled and specTabInfo.errorReason == "")
        assert(ProfessionsFrame.SpecPage.configID == 8101)
        assert(ProfessionsFrame.SpecPage.selectedTab.traitTreeID == 9101)
        assert(ProfessionsFrame.SpecPage.tabInfo.rootNodeID == 90101)

        assert(C_TradeSkillUI.OpenTradeSkill(186))
        assert(ProfessionsFrame:IsShown())
        ProfessionsFrame.TabSystem.tabs[ProfessionsFrame.specializationsTabID]:Click("LeftButton")
        assert(ProfessionsFrame.SpecPage:IsShown())
        assert(ProfessionsFrame.SpecPage.professionInfo.professionID == mining)
        assert(C_ProfSpecs.GetDefaultSpecSkillLine() == mining)
        assert(C_ProfSpecs.GetConfigIDForSkillLine(mining) == 8202)
        assert(C_ProfSpecs.GetSpecTabIDsForSkillLine(mining)[1] == 9202)
        assert(C_ProfSpecs.SkillLineHasSpecialization(mining))
        local currency = C_ProfSpecs.GetCurrencyInfoForSkillLine(mining)
        assert(currency.numAvailable == 12 and currency.currencyName == "Mining Marks")
        local specTabInfo = C_ProfSpecs.GetSpecTabInfo()
        assert(specTabInfo.enabled and specTabInfo.errorReason == "")
        assert(ProfessionsFrame.SpecPage.configID == 8202)
        assert(ProfessionsFrame.SpecPage.selectedTab.traitTreeID == 9202)
        assert(ProfessionsFrame.SpecPage.tabInfo.rootNodeID == 90202)
        assert(C_ProfSpecs.GetTabInfo(9202).rootNodeID == 90202)
        assert(C_ProfSpecs.GetTabInfo(9999) == nil)

        -- The specialization tab of Mining is open. The window holds the response of the new
        -- data source for the list update (Blizzard_ProfessionsFrame.lua, "Defer handling").
        C_TradeSkillUI.OpenRecipe(2662)
        "#,
    )
    .expect("the ProfessionsFrame open path should render each supplied specialization");
    run_data_source_change(env);
    // Retail and PTR (clean-room answer 231 and Blizzard_ProfessionsFrame.lua of Retail): the list
    // update selects line 2477 of the recipe (:104, :199) and then shows the recipe tab (:133). The
    // tab change restores the recipe-tab filters saved for Blacksmithing (:440), and
    // Blizzard_Professions.lua:1195 selects their line 2907. So the window shows the line of those
    // filters and its first recipe. Forever has no tabs, so it keeps the line and the recipe.
    env.exec(
        r#"
        local mainline = WOW_PROJECT_ID == WOW_PROJECT_MAINLINE
        local info = ProfessionsFrame.CraftingPage.SchematicForm:GetRecipeInfo()
        assert(ProfessionsFrame.CraftingPage:IsShown())
        assert(ProfessionsFrame.professionInfo.professionID == (mainline and 2907 or 2938))
        assert(info.recipeID == (mainline and 1229598 or 2662), info.recipeID)

        -- From the recipe tab of another profession it shows the line and the recipe.
        assert(C_TradeSkillUI.OpenTradeSkill(186))
        C_TradeSkillUI.OpenRecipe(2662)
        "#,
    )
    .expect("the recipe of another profession should open from the recipe tab");
    run_data_source_change(env);
    env.exec(
        r#"
        local line = WOW_PROJECT_ID == WOW_PROJECT_MAINLINE and 2477 or 2938
        assert(ProfessionsFrame.professionInfo.professionID == line)
        assert(ProfessionsFrame.CraftingPage:IsShown())
        assert(ProfessionsFrame.CraftingPage.SchematicForm:GetRecipeInfo().recipeID == 2662)
        "#,
    )
    .expect("the original window should show the line and the recipe of the response");

    // A closed window keeps the recipe tab, so no filters select a line again
    // (Blizzard_ProfessionsFrame.lua:419).
    env.exec("C_TradeSkillUI.CloseTradeSkill() C_TradeSkillUI.OpenRecipe(2662)")
        .expect("the recipe should open from a closed window");
    run_data_source_change(env);
    env.exec(
        r#"
        local line = WOW_PROJECT_ID == WOW_PROJECT_MAINLINE and 2477 or 2938
        assert(ProfessionsFrame:IsShown())
        assert(ProfessionsFrame.professionInfo.professionID == line)
        assert(ProfessionsFrame.CraftingPage.SchematicForm:GetRecipeInfo().recipeID == 2662)
        "#,
    )
    .expect("a closed window should show the line and the recipe of the response");
}
}

#[cfg(modern_retail_api)]
prefork_full_ui_case! {
fn a_window_never_opened_applies_the_default_filters_to_an_opened_recipe(env: &WowLuaEnv) {
    let ui = blizzard_ui_dir();
    for addon in ["Blizzard_ProfessionsTemplates", "Blizzard_SharedTalentUI"] {
        let toc = ui.join(addon).join(format!("{addon}.toc"));
        load_addon(&env.loader_env(), &toc).expect("the profession dependency should load");
    }
    load_addon(&env.loader_env(), &professions_toc())
        .expect("Blizzard_Professions should load");

    env.exec("C_TradeSkillUI.OpenRecipe(2662)")
        .expect("the recipe should open");
    run_data_source_change(env);
    // Retail and PTR (clean-room answer 231): the list update selects line 2477 of the recipe
    // (Blizzard_ProfessionsFrame.lua:104, :199) and then shows the recipe tab (:133). With no saved
    // filters the tab change sets the default ones (:440), and Blizzard_Professions.lua:1155 selects
    // the newest known line 2907. Forever has no tabs, so it keeps the line and the recipe.
    env.exec(
        r#"
        local mainline = WOW_PROJECT_ID == WOW_PROJECT_MAINLINE
        assert(ProfessionsFrame:IsShown())
        assert(ProfessionsFrame.professionInfo.professionID == (mainline and 2907 or 2938))
        local info = ProfessionsFrame.CraftingPage.SchematicForm:GetRecipeInfo()
        assert(info.recipeID == (mainline and 1229598 or 2662), info.recipeID)
        "#,
    )
    .expect("the original window should show the line that its default filters select");
}
}

prefork_full_ui_case! {
fn blizzard_professions_publishes_ten_top_level_mixin_globals(env: &WowLuaEnv) {

    let ui = blizzard_ui_dir();
    let templates_toc = ui
        .join("Blizzard_ProfessionsTemplates")
        .join("Blizzard_ProfessionsTemplates.toc");
    let shared_talent_toc = ui
        .join("Blizzard_SharedTalentUI")
        .join("Blizzard_SharedTalentUI.toc");
    load_addon(&env.loader_env(), &templates_toc)
        .expect("Blizzard_ProfessionsTemplates loads cleanly");
    load_addon(&env.loader_env(), &shared_talent_toc)
        .expect("Blizzard_SharedTalentUI loads cleanly");
    load_addon(&env.loader_env(), &professions_toc()).expect("Blizzard_Professions loads cleanly");

    for name in PUBLIC_MIXIN_GLOBALS {
        let kind: String = env
            .eval(&format!("return type(_G.{name})"))
            .unwrap_or_else(|err| panic!("type(_G.{name}) probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "_G.{name} must publish as a table — Blizzard_Professions exposes its 10 \
             page-level / panel-level mixins to global scope so the XML \
             `mixin=\"...\"` attributes on top-level frames resolve. ProfessionsMixin \
             owns the ProfessionsFrame container itself; ProfessionsCraftingPageMixin / \
             ProfessionsCraftingOrderPageMixin extend ProfessionsRecipeListPanelMixin \
             from Blizzard_ProfessionsTemplates; ProfessionsCrafterOrderViewMixin owns \
             the in-progress order detail view; ProfessionsCraftingOutputLogMixin \
             extends CallbackRegistryMixin for the crafting-result feed; \
             ProfessionsRankBarMixin / ProfessionsRecipeLevelBarMixin own the skill-up \
             progress bars; ProfessionsSpecFrameMixin / ProfessionsSpecPathMixin extend \
             TalentButtonSpendMixin from Blizzard_SharedTalentUI for the spec talent \
             tree; InspectRecipeMixin owns the popup-out InspectRecipeFrame inspector"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_professions_named_non_virtual_top_level_frames_are_in_global_env(env: &WowLuaEnv) {

    let ui = blizzard_ui_dir();
    let templates_toc = ui
        .join("Blizzard_ProfessionsTemplates")
        .join("Blizzard_ProfessionsTemplates.toc");
    let shared_talent_toc = ui
        .join("Blizzard_SharedTalentUI")
        .join("Blizzard_SharedTalentUI.toc");
    load_addon(&env.loader_env(), &templates_toc)
        .expect("Blizzard_ProfessionsTemplates loads cleanly");
    load_addon(&env.loader_env(), &shared_talent_toc)
        .expect("Blizzard_SharedTalentUI loads cleanly");
    load_addon(&env.loader_env(), &professions_toc()).expect("Blizzard_Professions loads cleanly");

    for frame in NAMED_NON_VIRTUAL_TOP_LEVEL_FRAMES {
        let kind: String = env
            .eval(&format!("return type(_G.{frame})"))
            .unwrap_or_else(|err| panic!("type(_G.{frame}) probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "_G.{frame} must exist as a frame table — Blizzard_Professions defines 2 \
             named non-virtual top-level frames: ProfessionsFrame (the main panel \
             inheriting PortraitFrameTemplateNoCloseButton + TabSystemOwnerTemplate, \
             parent=UIParent, toplevel=true, hidden=true initially, registered with \
             UIPanelLayout via Blizzard_ProfessionsRegistration.lua) and \
             InspectRecipeFrame (the popup-out recipe inspector, also registered as a \
             UI panel). Both are registered with UIPanelWindows via RegisterUIPanel \
             with attributes area=left / xoffset=35 / pushable=1 / allowOtherPanels=1 \
             / checkFit=1"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_professions_registers_two_ui_panels_with_uiparent(env: &WowLuaEnv) {

    let ui = blizzard_ui_dir();
    let templates_toc = ui
        .join("Blizzard_ProfessionsTemplates")
        .join("Blizzard_ProfessionsTemplates.toc");
    let shared_talent_toc = ui
        .join("Blizzard_SharedTalentUI")
        .join("Blizzard_SharedTalentUI.toc");
    load_addon(&env.loader_env(), &templates_toc)
        .expect("Blizzard_ProfessionsTemplates loads cleanly");
    load_addon(&env.loader_env(), &shared_talent_toc)
        .expect("Blizzard_SharedTalentUI loads cleanly");
    load_addon(&env.loader_env(), &professions_toc()).expect("Blizzard_Professions loads cleanly");

    let registration_present: bool = env
        .eval(
            "return UIPanelWindows ~= nil \
                and UIPanelWindows.ProfessionsFrame ~= nil \
                and UIPanelWindows.InspectRecipeFrame ~= nil",
        )
        .expect("UIPanelWindows query succeeds");
    assert!(
        registration_present,
        "UIPanelWindows.ProfessionsFrame and UIPanelWindows.InspectRecipeFrame must be \
         populated after load — Blizzard_ProfessionsRegistration.lua calls \
         RegisterUIPanel(ProfessionsFrame, attributes) and \
         RegisterUIPanel(InspectRecipeFrame, attributes) at the end of the addon load \
         sequence (it is the LAST file in the TOC body before Localization), wiring \
         both frames into the global UI-panel manager so /script ToggleProfessionsBook \
         + UIParent push/pop logic can reach them"
    );
}
}

// The Mists/Era/Anniversary caches ship 218 addons each and Wrath ships 23;
// none contains Blizzard_Professions, so the pinned TOC facts above describe no file the
// classic loaders can read.
classic_cache_absent_toc_fixture! {
#[test]
fn blizzard_professions_toc_is_absent_from_classic_caches() {
    let dir = professions_dir();
    assert!(
        !dir.is_dir(),
        "classic profile caches must not contain Blizzard_Professions"
    );
    assert!(wow_ui_sim::loader::find_toc_file(&dir).is_none());
}
}
