//! Selected Forever Camelot constructors and original spellbook consumers.
#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::c_api::outfit_entry::OutfitEntry;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `C_TransmogOutfitInfo.IsTransmogEnabled` reads game rule 109.
fn set_transmog_rule(env: &WowLuaEnv, enabled: bool) {
    env.exec(&format!(
        "A_Admin.SetGameRule('TransmogEnabled', {enabled})"
    ))
    .unwrap();
}

fn entries(ids: &[i64]) -> Vec<OutfitEntry> {
    ids.iter()
        .map(|&id| OutfitEntry {
            outfit_id: id,
            name: format!("Supplied outfit {id}"),
            situation_categories: vec![format!("supplied-{id}"), "second".into()],
            icon: 135771 + id,
            is_event_outfit: id == 81,
            is_disabled: id == 23,
            player_facing_outfit_index: id + 10,
        })
        .collect()
}

fn supply(env: &WowLuaEnv, ids: Option<&[i64]>) {
    let mut state = env.state().borrow_mut();
    state.transmog_outfit_catalog.entries = ids.map(entries).unwrap_or_default();
}

fn unset(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.transmog_outfit_catalog.entries.clear();
}

fn supply_in_gamepad_style(env: &WowLuaEnv) {
    supply(env, Some(&[23, 81]));
    crate::common::start_in_gamepad_style(env);
}

fn load_original(enabled: bool) -> WowLuaEnv {
    load_original_with_setup(enabled, supply_in_gamepad_style)
}

fn load_original_without_outfits(enabled: bool) -> WowLuaEnv {
    load_original_with_setup(enabled, |_| {})
}

fn load_original_with_admin_outfits(enabled: bool) -> WowLuaEnv {
    let env = load_original_with_setup(enabled, |env| {
        env.exec(
            r#"
            A_Admin.SetUnlockedOutfitSlots(2, 2)
            C_TransmogOutfitInfo.AddNewOutfit('Copper', 123)
            C_TransmogOutfitInfo.AddNewOutfit('Silver', 456)
            "#,
        )
        .expect("create test outfits through the public API before loading Player Spells");
    });
    load_blizzard_addon_closure_into_env(
        &env,
        &blizzard_ui_dir(),
        &["Blizzard_ClickBindingUI"],
        &[],
    );
    env
}

fn load_original_with_setup(enabled: bool, prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    load_original_with_rule(Some(enabled), prepare)
}

fn load_original_with_rule(enabled: Option<bool>, prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    if let Some(enabled) = enabled {
        set_transmog_rule(&env, enabled);
    }
    prepare(&env);
    crate::common::panel_fixtures::load_panel_addons(&env);
    // The client loads the action bar controller at the start, the spellbook on demand.
    for root in ["Blizzard_ActionBarController", "Blizzard_PlayerSpells"] {
        load_blizzard_addon_closure_into_env(&env, &ui, &[root], &[]);
    }
    eprintln!(
        "unfiltered load diagnostics: {:?}",
        env.state().borrow().lua_errors
    );
    env.exec(
        r#"
        Book = PlayerSpellsFrame.SpellBookFrame
        assert(Book.CreateCategoryMixins == SpellBookFrameMixin.CreateCategoryMixins)
    "#,
    )
    .expect("selected Camelot implementation and XML instance");
    env
}

fn construct(env: &WowLuaEnv) {
    env.exec(r#"
        Book:CreateCategoryMixins()
        Category = Book.categoryMixins[#Book.categoryMixins]
        assert(Category.IsAvailable == SpellBookTransmogCategoryMixin.IsAvailable)
        assert(Category.PopulateSpellGroupsIndiciesByRange == SpellBookTransmogCategoryMixin.PopulateSpellGroupsIndiciesByRange)
        assert(Category.spellBookFrame == Book)
    "#).expect("original constructor creates transmog category");
}

fn observe(env: &WowLuaEnv, expected: bool) {
    assert_eq!(
        env.eval::<bool>("return Category:IsAvailable()").unwrap(),
        expected
    );
    env.exec(
        "Book:UpdateAllSpellData(false); Category = Book.categoryMixins[#Book.categoryMixins]",
    )
    .unwrap();
    let shown: bool = env
        .eval("return Book.CategoryTabSystem:IsTabShown(Category:GetTabID())")
        .unwrap();
    assert_eq!(
        shown, expected,
        "original refresh projects availability to tab visibility"
    );
}

fn exercise_availability(initial: bool) {
    let first = load_original(initial);
    assert_eq!(
        first
            .eval::<bool>("return SpellBookTransmogCategoryMixin:IsAvailable()")
            .unwrap(),
        initial
    );
    construct(&first);
    let second = load_original(!initial);
    construct(&second);
    exercise_availability_changes(&first, &second, initial);
    exercise_outfit_availability(&first, &second, initial);
}

fn exercise_availability_changes(first: &WowLuaEnv, second: &WowLuaEnv, initial: bool) {
    for enabled in [initial, !initial, initial] {
        set_transmog_rule(first, enabled);
        observe(first, enabled);
        observe(second, !initial);
    }
    set_transmog_rule(first, true);
}

fn exercise_outfit_availability(first: &WowLuaEnv, second: &WowLuaEnv, initial: bool) {
    for ids in [Some(&[][..]), None, Some(&[47][..])] {
        supply(first, ids);
        observe(first, ids.is_some_and(|ids| !ids.is_empty()));
    }
    unset(first);
    observe(first, false);
    supply(first, Some(&[23]));
    observe(first, true);
    observe(second, !initial);
    first
        .exec("Book:UpdateAllSpellData(false)")
        .expect("original refresh reaches category availability");
}

#[test]
fn outfits_are_unavailable_in_the_keyboard_style() {
    let env = load_original_with_setup(true, |env| supply(env, Some(&[23, 81])));
    construct(&env);
    observe(&env, false);
}

#[test]
fn availability_enabled_first_transitions_and_isolation() {
    exercise_availability(true);
}

#[test]
fn availability_disabled_first_transitions_and_prerequisites() {
    exercise_availability(false);
}

fn assert_groups(env: &WowLuaEnv, expected: &[i64]) {
    env.exec("Category:PopulateSpellGroupsIndiciesByRange()")
        .unwrap();
    assert_group_indices(env, expected);
}

fn assert_group_indices(env: &WowLuaEnv, expected: &[i64]) {
    let indices: String = env
        .eval("return table.concat(Category.spellGroups[1].orderedSpellBookItemSlotIndices, ',')")
        .unwrap();
    let expected = std::iter::once(100000)
        .chain(expected.iter().map(|id| 100000 + id))
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(indices, expected);
    env.exec(
        r#"
        local group = Category.spellGroups[1]
        local count = 0
        for key, value in pairs(group.spellBookItemSlotIndices) do
            assert(value == true)
            count = count + 1
            assert(tContains(group.orderedSpellBookItemSlotIndices, key))
        end
        assert(count == #group.orderedSpellBookItemSlotIndices)
    "#,
    )
    .unwrap();
}

#[test]
fn player_spells_toggle_accepts_no_outfits_and_two_created_outfits() {
    assert_empty_catalog_opens_player_spells();
    assert_two_created_outfits_reach_spell_book();
}

fn assert_empty_catalog_opens_player_spells() {
    let empty = load_original_without_outfits(true);
    let result_count: i32 = empty
        .eval("return select('#', C_TransmogOutfitInfo.GetOutfitsInfo())")
        .expect("an empty Forever outfit catalog returns no values");
    assert_eq!(result_count, 0);
    crate::common::panel_fixtures::clear_recorded_lua_errors(&empty);
    empty
        .exec("PlayerSpellsUtil.ToggleClassTalentFrame()")
        .expect("Player Spells opens with no supplied outfits");
    assert!(
        empty.state().borrow().lua_errors.is_empty(),
        "opening Player Spells with no outfits must record no OnLoad error: {:?}",
        empty.state().borrow().lua_errors
    );
}

fn assert_two_created_outfits_reach_spell_book() {
    let populated = load_original_with_admin_outfits(true);
    crate::common::panel_fixtures::clear_recorded_lua_errors(&populated);
    populated
        .exec("PlayerSpellsUtil.ToggleClassTalentFrame(); PlayerSpellsUtil.ToggleSpellBookFrame()")
        .expect("open Player Spells and switch to its Spell Book tab");
    populated
        .exec(
            "Category = PlayerSpellsFrame.SpellBookFrame.categoryMixins[#PlayerSpellsFrame.SpellBookFrame.categoryMixins]",
        )
        .expect("read the category created by the open Player Spells panel");
    assert_group_indices(&populated, &[1, 2]);
    let actual: (String, i32, String, i32) = populated
        .eval(
            r#"
            local outfits = C_TransmogOutfitInfo.GetOutfitsInfo()
            return outfits[1].name, outfits[1].icon, outfits[2].name, outfits[2].icon
            "#,
        )
        .expect("the original panel consumer can read both outfit records");
    assert_eq!(actual, ("Copper".into(), 123, "Silver".into(), 456));
    let errors = populated.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "Player Spells recorded Lua errors: {errors:?}"
    );
}

#[test]
fn outfit_projection_original_sparse_groups_and_isolation() {
    let first = load_original(true);
    construct(&first);
    assert_groups(&first, &[23, 81]);
    let second = load_original(false);
    construct(&second);
    assert_initial_outfit_snapshot(&first);
    supply(&first, Some(&[47]));
    assert_groups(&first, &[47]);
    assert_groups(&second, &[23, 81]);
    assert_empty_and_unset_outfit_states(&first);
}

fn assert_initial_outfit_snapshot(env: &WowLuaEnv) {
    env.exec(
        r#"
        local a = C_TransmogOutfitInfo.GetOutfitsInfo()
        assert(select('#', C_TransmogOutfitInfo.GetOutfitsInfo()) == 1)
        assert(#a == 2 and a[1].outfitID == 23 and a[2].outfitID == 81)
        assert(a[1].name == 'Supplied outfit 23' and a[1].icon == 135794)
        assert(a[1].isDisabled and not a[1].isEventOutfit)
        assert(a[2].isEventOutfit and not a[2].isDisabled)
        assert(a[1].playerFacingOutfitIndex == 33)
        assert(a[1].situationCategories[1] == 'supplied-23')
        assert(a[1].situationCategories[2] == 'second')
        a[1].outfitID = 999
        a[1].situationCategories[1] = 'changed'
        a[2] = nil
        local b = C_TransmogOutfitInfo.GetOutfitsInfo()
        assert(#b == 2 and b[1].outfitID == 23)
        assert(b[1].situationCategories[1] == 'supplied-23')
    "#,
    )
    .unwrap();
}

fn assert_empty_and_unset_outfit_states(env: &WowLuaEnv) {
    supply(env, Some(&[]));
    assert_groups(env, &[]);
    env.exec("assert(select('#', C_TransmogOutfitInfo.GetOutfitsInfo()) == 0)")
        .unwrap();
    supply(env, None);
    assert_groups(env, &[]);
    env.exec("assert(select('#', C_TransmogOutfitInfo.GetOutfitsInfo()) == 0)")
        .unwrap();
    unset(env);
    env.exec("Category:PopulateSpellGroupsIndiciesByRange()")
        .expect("an unset outfit catalog behaves as an empty list");
    let group_count: i32 = env.eval("return #Category.spellGroups").unwrap();
    assert_eq!(group_count, 1);
    let indices: i32 = env
        .eval("return #Category.spellGroups[1].orderedSpellBookItemSlotIndices")
        .unwrap();
    assert_eq!(indices, 1);
    supply(env, Some(&[81, 23]));
    assert_groups(env, &[81, 23]);
}

/// Clean room 403: the rule and the CVar must both be on.
#[test]
fn transmog_needs_rule_109_and_its_cvar() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local enabled = C_TransmogOutfitInfo.IsTransmogEnabled
        assert(enabled() == true, 'the start rules have rule 109')
        A_Admin.SetGameRule('TransmogEnabled', nil)
        assert(enabled() == false, 'without the rule')
        C_CVar.RegisterCVar('transmogEnableSystem', '1')
        assert(enabled() == false, 'the CVar does not replace the rule')
        A_Admin.SetGameRule('TransmogEnabled', true)
        assert(enabled() == true)
        C_CVar.SetCVar('transmogEnableSystem', '0')
        assert(enabled() == false, 'the CVar turns transmog off')
        "#,
    )
    .unwrap();
}

/// Without rule 109 no outfit action runs.
#[test]
fn outfit_actions_stop_without_rule_109() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local outfits = C_TransmogOutfitInfo
        local function add(name)
            local before = #(outfits.GetOutfitsInfo() or {})
            outfits.AddNewOutfit(name, 132089)
            return #(outfits.GetOutfitsInfo() or {}) - before
        end
        assert(add('On') == 1, 'with the rule')
        A_Admin.SetGameRule('TransmogEnabled', nil)
        assert(add('Off') == 0, 'without the rule')
        for _, name in ipairs({'AddNewOutfit', 'CommitOutfitInfo', 'CommitAndApplyAllPending', 'CommitPendingSituations', 'ChangeDisplayedOutfit',
                'ChangeToOutfit', 'ChangeViewedOutfit', 'ClearDisplayedOutfit', 'ClearOutfit',
                'SetOutfitToSet', 'SetOutfitToOutfit', 'SetPendingTransmogSheatheCategory',
                'SetSecondarySlotState', 'GetPendingTransmogCost', 'GetViewedOutfitSlotInfo'}) do
            assert(select('#', outfits[name](1, 1, 1)) == 0, name)
        end
        A_Admin.SetGameRule('TransmogEnabled', true)
        assert(add('On again') == 1, 'with the rule again')
        "#,
    )
    .unwrap();
}

#[test]
fn default_availability_opens_spellbook_and_refreshes_outfit_tab() {
    let env = load_original_with_rule(None, supply_in_gamepad_style);
    load_blizzard_addon_closure_into_env(
        &env,
        &blizzard_ui_dir(),
        &["Blizzard_ClickBindingUI"],
        &[],
    );
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec("PlayerSpellsUtil.ToggleSpellBookFrame(); assert(Book:IsVisible()); Category = Book.categoryMixins[#Book.categoryMixins]").unwrap();
    observe(&env, true);
    set_transmog_rule(&env, false);
    observe(&env, false);
    set_transmog_rule(&env, true);
    observe(&env, true);
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}
