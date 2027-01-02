//! Tests for `C_Heirloom` probes backed by `WorldState.heirlooms`:
//!
//! - `C_Heirloom.GetHeirloomInfo(itemID)` — 10 retail return values.
//! - `C_Heirloom.GetHeirloomItemIDFromDisplayedIndex(index)` — 1-based
//!   lookup, `0` out of range. Replaces the dead
//!   `GetHeirloomItemIDFromDisplayedSlot` stub entry.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    crate::common::collection_rows::supply_heirlooms(&env);
    env
}

#[test]
fn get_heirloom_info_returns_seeded_row_fields() {
    let env = env();
    let (name, equip_loc, is_pvp, texture, upgrade_level, source, search_filtered): (
        String,
        String,
        bool,
        i32,
        i32,
        String,
        bool,
    ) = env
        .eval(
            r#"
            local name, equipLoc, isPvP, texture, upgrade, source, filtered =
                C_Heirloom.GetHeirloomInfo(12640)
            return name, equipLoc, isPvP, texture, upgrade, source, filtered
            "#,
        )
        .unwrap();

    assert_eq!(name, "Lionheart Helm");
    assert_eq!(equip_loc, "INVTYPE_HEAD");
    assert!(!is_pvp);
    assert_eq!(texture, 133138);
    assert_eq!(upgrade_level, 6);
    assert_eq!(source, "Vendor");
    assert!(!search_filtered);
}

#[test]
fn get_heirloom_info_effective_min_max_levels_match_seed() {
    let env = env();
    let (effective_level, min_level, max_level): (i32, i32, i32) = env
        .eval(
            r#"
            local _, _, _, _, _, _, _, effective, minL, maxL =
                C_Heirloom.GetHeirloomInfo(12640)
            return effective, minL, maxL
            "#,
        )
        .unwrap();
    assert_eq!(effective_level, 50);
    assert_eq!(min_level, 1);
    assert_eq!(max_level, 50);
}

#[test]
fn get_heirloom_info_returns_nil_for_unknown_item() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Heirloom.GetHeirloomInfo(999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn get_heirloom_item_id_from_displayed_index_returns_seeded_item() {
    let env = env();
    let first: i32 = env
        .eval("return C_Heirloom.GetHeirloomItemIDFromDisplayedIndex(1)")
        .unwrap();
    assert_eq!(first, 12640, "first seeded heirloom is the Lionheart Helm");
}

#[test]
fn get_heirloom_item_id_returns_zero_out_of_range() {
    let env = env();
    let (zero, negative, big): (i32, i32, i32) = env
        .eval(
            r#"
            return C_Heirloom.GetHeirloomItemIDFromDisplayedIndex(0),
                   C_Heirloom.GetHeirloomItemIDFromDisplayedIndex(-1),
                   C_Heirloom.GetHeirloomItemIDFromDisplayedIndex(9999)
            "#,
        )
        .unwrap();
    assert_eq!(zero, 0, "zero index is out of range (1-based)");
    assert_eq!(negative, 0);
    assert_eq!(big, 0);
}

#[test]
fn set_heirloom_by_item_id_populates_game_tooltip() {
    let env = crate::common::env_with_tooltip_data();
    crate::common::collection_rows::supply_heirlooms(&env);
    let result: String = env
        .eval(
            r#"
            GameTooltip:ClearLines()
            GameTooltip:SetHeirloomByItemID(12640)
            if GameTooltip:NumLines() == 0 then
                return "missing lines"
            end
            local left = GameTooltip:GetLeftLine(1)
            return left and left:GetText() or "missing first line"
            "#,
        )
        .unwrap();

    assert_eq!(result, "Lionheart Helm");
}

/// Retail and PTR have heirloom upgrades. See `docs/specs/heirloom-upgrades.md`.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_heirloom_tooltip_shows_the_upgrades_that_the_player_has() {
    const HELM: u32 = 122_245;
    let env = crate::common::env_with_tooltip_data();
    crate::common::collection_rows::supply_heirlooms(&env);
    {
        let world = &mut env.state().borrow_mut().world;
        world.heirlooms[0].item_id = HELM;
        world.heirlooms[0].upgrade_level = 2;
        world.collected_heirlooms.insert(HELM);
    }
    env.exec(
        r#"
        local HELM, HEARTHSTONE = 122245, 6948
        local function expectLevel(data, level, place)
            local text = HEIRLOOM_UPGRADE_TOOLTIP_FORMAT:format(level, 6)
            local line = data.lines[3]
            assert(line.leftText == text, place .. ": " .. tostring(line.leftText))
            assert(line.type == 0 and data.lines[2].itemLevel, place)
        end
        expectLevel(C_TooltipInfo.GetHeirloomByItemID(HELM), 2, "journal")
        expectLevel(C_TooltipInfo.GetHyperlink(C_Heirloom.GetHeirloomLink(HELM)), 2, "link")
        expectLevel(C_TooltipInfo.GetItemByID(HELM), 0, "item without bonus lists")
        local color = C_TooltipInfo.GetItemByID(HELM).lines[1].leftColor:GenerateHexColor()
        assert(color == "ff00ccff", color)
        A_Admin.ClearBags()
        C_Heirloom.CreateHeirloom(HELM)
        expectLevel(C_TooltipInfo.GetBagItem(0, 1), 2, "created copy")
        A_Admin.UncollectHeirloom(HELM)
        expectLevel(C_TooltipInfo.GetHeirloomByItemID(HELM), 0, "not collected")
        for _, line in ipairs(C_TooltipInfo.GetItemByID(HEARTHSTONE).lines) do
            assert(not line.leftText:find("Heirloom Upgrade", 1, true))
        end
    "#,
    )
    .unwrap();
}

#[test]
fn create_heirloom_adds_collected_item_to_bag() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            A_Admin.ClearBags()
            C_Heirloom.CreateHeirloom(12640)
            local info = C_Container.GetContainerItemInfo(0, 1)
            if not info then return "missing item" end
            if info.itemID ~= 12640 then return "itemID=" .. tostring(info.itemID) end
            if info.stackCount ~= 1 then return "stack=" .. tostring(info.stackCount) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn create_heirloom_ignores_uncollected_item() {
    let env = env();
    let is_empty: bool = env
        .eval(
            r#"
            A_Admin.ClearBags()
            A_Admin.UncollectHeirloom(12640)
            C_Heirloom.CreateHeirloom(12640)
            return C_Container.GetContainerItemInfo(0, 1) == nil
            "#,
        )
        .unwrap();
    assert!(
        is_empty,
        "uncollected heirlooms should not create a bag copy"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn owned_heirloom_journal_hover_uses_collected_item_identity() {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(include_str!("fixtures/heirloom_journal_hover.lua"))
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn heirloom_filters_control_displayed_rows_and_reset() {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(r#"
        C_AddOns.LoadAddOn('Blizzard_Collections'); assert(C_AddOns.IsAddOnLoaded('Blizzard_Collections'))
        local H,I=C_Heirloom,C_HeirloomInfo
        local first,second=H.GetHeirloomItemIDFromDisplayedIndex(1),H.GetHeirloomItemIDFromDisplayedIndex(2)
        assert(first>0 and second>0 and first~=second)
        A_Admin.SetHeirloomItemSources(string.format('{"%d":1,"%d":2}',first,second))
        local count=H.GetNumDisplayedHeirlooms()
        assert(I.IsUsingDefaultFilters() and I.AreAllCollectionFiltersChecked() and I.AreAllSourceFiltersChecked())
        I.SetAllCollectionFilters(false); assert(H.GetNumDisplayedHeirlooms()==0 and not I.AreAllCollectionFiltersChecked() and not I.IsUsingDefaultFilters())
        I.SetAllCollectionFilters(true); assert(H.GetNumDisplayedHeirlooms()==count and I.AreAllCollectionFiltersChecked())
        H.SetHeirloomSourceFilter(1,false); assert(H.GetHeirloomItemIDFromDisplayedIndex(1)==second and not I.AreAllSourceFiltersChecked())
        I.SetAllSourceFilters(false); assert(H.GetNumDisplayedHeirlooms()==count-2)
        I.SetDefaultFilters(); assert(I.IsUsingDefaultFilters() and H.GetNumDisplayedHeirlooms()==count)
    "#).unwrap();
    #[cfg(feature="client-retail")]
    env.exec(r#"
        local dropdown=HeirloomsJournal.FilterDropdown
        C_HeirloomInfo.SetAllCollectionFilters(false)
        dropdown:ValidateResetState(); assert(dropdown.ResetButton:IsShown())
        dropdown.ResetButton:Click(); assert(C_HeirloomInfo.IsUsingDefaultFilters() and not dropdown.ResetButton:IsShown())
    "#).unwrap();
}

/// The full list has a fixed order and does not follow the filters.
#[cfg(collections_api)]
#[test]
fn heirloom_ids_sort_by_class_subclass_and_name() {
    env()
        .exec(
            r#"
            local H = C_Heirloom
            local ids = H.GetHeirloomItemIDs()
            assert(#ids > 2 and #ids == H.GetNumHeirlooms(), #ids)
            local function key(id)
                local _, _, _, _, _, class, subclass = C_Item.GetItemInfoInstant(id)
                if class == 4 then subclass = 12 - subclass end
                return class * 100 + subclass, (H.GetHeirloomInfo(id))
            end
            for index = 2, #ids do
                local kind, name = key(ids[index - 1])
                local nextKind, nextName = key(ids[index])
                assert(kind < nextKind or kind == nextKind and name <= nextName, nextName)
            end
            H.SetCollectedHeirloomFilter(false)
            H.SetUncollectedHeirloomFilter(false)
            assert(#H.GetHeirloomItemIDs() == #ids)
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_heirloom_order_and_sources_come_from_the_item_data() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local H = C_Heirloom
            -- Axe, staff, dagger; then plate, leather, cloth.
            assert(table.concat(H.GetHeirloomItemIDs(), " ")
                == "42943 42947 42944 48685 42949 42984 48691")
            assert(H.IsHeirloomSourceValid(1) == true and H.IsHeirloomSourceValid("1") == true)
            assert(H.IsHeirloomSourceValid(2) == false)
            for _, source in ipairs({0, -1, "a", {}}) do
                local ok, message = pcall(H.IsHeirloomSourceValid, source)
                assert(not ok and message:find("Usage: IsHeirloomSourceValid(source)", 1, true))
            end
            "#,
        )
        .unwrap();
}

#[cfg(collections_api)]
#[test]
fn heirloom_help_shows_while_the_player_owns_a_listed_heirloom() {
    let env = env();
    let shows = || -> bool {
        env.eval("return C_Heirloom.ShouldShowHeirloomHelp()")
            .unwrap()
    };
    let listed = env.state().borrow().world.heirlooms[0].item_id;
    env.state().borrow_mut().world.collected_heirlooms = [listed].into();
    assert!(shows());
    env.state().borrow_mut().world.collected_heirlooms = [listed + 1_000_000].into();
    assert!(!shows());
}
