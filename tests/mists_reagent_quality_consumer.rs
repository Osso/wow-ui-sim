#![cfg(feature = "client-mists")]

use wow_ui_sim::c_api::c_trade_skill_quality::CraftingQualityInfo;
use wow_ui_sim::loader::{
    BlizzardAddonOverride, discover_blizzard_addon_closure_for_screen_with_overrides, load_addon,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[path = "common/blizzard_addon_closure.rs"]
mod closure;

const HELP_PLATE_OVERRIDES: &[BlizzardAddonOverride<'_>] = &[BlizzardAddonOverride {
    addon: "Blizzard_HelpPlate",
    extra_roots: &["Blizzard_SharedXMLBase"],
}];

fn load_fixture() -> (WowLuaEnv, Vec<String>, Vec<String>) {
    let ui = closure::blizzard_ui_dir();
    let env = closure::new_blizzard_addon_env(&ui);
    let addons = discover_blizzard_addon_closure_for_screen_with_overrides(
        &ui,
        ScreenKind::Game,
        &["Blizzard_AuctionHouseUI"],
        HELP_PLATE_OVERRIDES,
    );
    let (mut loaded, mut warnings) = (Vec::new(), Vec::new());
    for (name, toc_path) in addons {
        let already = env.state().borrow().addons.iter().any(|addon| {
            addon.folder_name == name && addon.is_loaded_in_environment(addon.use_secure_env)
        });
        if !already {
            let result = load_addon(&env.loader_env(), &toc_path)
                .unwrap_or_else(|error| panic!("{name} should load in closure harness: {error}"));
            warnings.extend(result.warnings);
        }
        loaded.push(name);
    }
    (env, loaded, warnings)
}

fn seed_reagent_qualities(env: &WowLuaEnv) {
    for (item, quality, icon) in [(900001, 1, "first-chat"), (900002, 2, "second-chat")] {
        env.state()
            .borrow_mut()
            .recipe_quality_inputs
            .reagent_item_quality
            .insert(
                item,
                CraftingQualityInfo {
                    quality,
                    icon_chat: icon.into(),
                    icon_quest_objective: "not-in-mists".into(),
                    ..Default::default()
                },
            );
    }
}

fn assert_fixture_ready(env: &WowLuaEnv, loaded: &[String], warnings: &[String]) {
    assert!(loaded.iter().any(|name| name == "Blizzard_AuctionHouseUI"));
    let owner = loaded
        .iter()
        .position(|name| name == "Blizzard_SharedXMLBase")
        .unwrap();
    let consumer = loaded
        .iter()
        .position(|name| name == "Blizzard_HelpPlate")
        .unwrap();
    assert!(
        owner < consumer,
        "CreateFramePool owner must load before HelpPlate consumer"
    );
    assert_no_help_plate_load_errors(env, warnings);
    let show_callable: bool = env
        .eval("return type(HelpPlate.Show) == 'function'")
        .expect("HelpPlate.Show lookup should succeed");
    assert!(
        show_callable,
        "HelpPlate.Show must be callable before reagent checks"
    );
}

fn assert_no_help_plate_load_errors(env: &WowLuaEnv, warnings: &[String]) {
    let is_help = |text: &String| text.contains("HelpPlate") || text.contains("CreateFramePool");
    let help_warnings: Vec<&String> = warnings.iter().filter(|w| is_help(w)).collect();
    assert!(
        help_warnings.is_empty(),
        "HelpPlate Lua file-load warnings:\n{}",
        help_warnings
            .iter()
            .map(|w| w.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let help_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|e| is_help(e))
        .cloned()
        .collect();
    assert!(
        help_errors.is_empty(),
        "HelpPlate Lua errors: {help_errors:?}"
    );
}

#[test]
fn auction_consumer_observes_two_supplied_reagent_qualities() {
    let (env, loaded, warnings) = load_fixture();
    assert_fixture_ready(&env, &loaded, &warnings);
    seed_reagent_qualities(&env);
    env.exec(r#"
        local update = AuctionHouseTableCellItemDisplayMixin.UpdateDisplay
        local source = debug.getinfo(update, 'S').source
        assert(source:find('Blizzard_AuctionHouseTableBuilder.lua', 1, true), source)
        local function text() return { SetText = function(self, value) self.value = value end, SetPoint = function() end } end
        local cell = { rowData = { totalQuantity = 1 }, Text = text(), ExtraInfo = text(),
            Icon = { SetTexture = function() end, Show = function() end, SetAlpha = function() end },
            HandleItemNameTruncation = function() end }
        local info = { itemName = 'Reagent', quality = 1, iconFileID = 123 }
        update(cell, { itemID = 900001 }, info)
        assert(cell.ExtraInfo.value:find('first-chat', 1, true))
        update(cell, { itemID = 900002 }, info)
        assert(cell.ExtraInfo.value:find('second-chat', 1, true))
        local q = C_TradeSkillUI.GetItemReagentQualityInfo(900001)
        assert(q.quality == 1 and q.iconQuestObjective == nil)
    "#).expect("original auction consumer must read supplied quality records");
}
