#![cfg(feature = "client-mists")]

//! The Appearances tab of the Mists collections journal: its vendor files load
//! and browse the 5.5.4 wardrobe catalog.

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

fn run_panel(label: &str, lua: &str) {
    let script = format!("{OPEN_WARDROBE_LUA}{lua}");
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            &script,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{label} failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors(label, &stdout, &stderr);
}

const OPEN_WARDROBE_LUA: &str = r#"
    local function expect(value, label)
        if not value then error(label, 2) end
    end
    ToggleCollectionsJournal(5)
    expect(WardrobeCollectionFrame:IsVisible(), "the Appearances tab opens")
    local items = WardrobeCollectionFrame.ItemsCollectionFrame
    local function shownModels()
        local count = 0
        for _, model in ipairs(items.Models) do
            if model:IsShown() then count = count + 1 end
        end
        return count
    end
    local function selectSlot(slot)
        items:SetActiveSlot(
            TransmogUtil.GetTransmogLocation(slot, Enum.TransmogType.Appearance, false))
    end
"#;

#[test]
fn every_slot_lists_mists_items() {
    run_panel(
        "wardrobe slots",
        r#"
        for _, button in ipairs(items.SlotsFrame.Buttons) do
            local location = button.transmogLocation
            if button:IsShown() and not location:IsIllusion() then
                button:Click()
                expect(shownModels() == items.PAGE_SIZE, location:GetSlotName() .. " fills a page")
                local first = items.filteredVisualsList[1]
                local source = C_TransmogCollection.GetAppearanceSources(first.visualID)[1]
                expect(source and not source.name:find("^Item %d"), "the source has an item name")
            end
        end

        selectSlot("MAINHANDSLOT")
        for category = Enum.TransmogCollectionType.Wand, Enum.TransmogCollectionType.Crossbow do
            if items:IsValidWeaponCategoryForSlot(category) then
                items:SetActiveCategory(category)
                expect(#items.filteredVisualsList > 0, "weapon category " .. category)
            end
        end
        expect(items:IsValidWeaponCategoryForSlot(Enum.TransmogCollectionType.Bow), "bows")
        items.PagingFrame:NextPage()
        expect(items.PagingFrame:GetCurrentPage() == 2 and shownModels() > 0, "the second page")
        "#,
    );
}

#[test]
fn armor_follows_the_class_and_search_follows_the_item_name() {
    run_panel(
        "wardrobe search",
        r#"
        selectSlot("HEADSLOT")
        local PLATE = 4
        for _, look in ipairs(items.filteredVisualsList) do
            local info = C_TransmogCollection.GetAppearanceSourceInfo(look.sourceID)
            expect(info.itemSubclass == PLATE or info.itemSubclass == 0, "a paladin lists plate")
        end

        local all = #items.filteredVisualsList
        WardrobeCollectionFrame:SetSearch("gladiator")
        items:RefreshVisualsList()
        local found = #items.filteredVisualsList
        expect(found > 0 and found < all, "the search narrows the list")
        for _, look in ipairs(items.filteredVisualsList) do
            expect(look.name:lower():find("gladiator", 1, true), look.name)
        end
        WardrobeCollectionFrame:ClearSearch(Enum.TransmogSearchType.Items)
        items:RefreshVisualsList()
        expect(#items.filteredVisualsList == all, "the list returns")

        items.Models[1]:GetScript("OnEnter")(items.Models[1])
        expect(GameTooltip:NumLines() > 0, "a look has a tooltip")
        "#,
    );
}

#[test]
fn set_list_shows_and_searches_the_class_sets() {
    run_panel(
        "wardrobe sets",
        r#"
        WardrobeCollectionFrame.SetsTab:Click()
        local sets = WardrobeCollectionFrame.SetsCollectionFrame
        local scrollBox = sets.ListContainer.ScrollBox
        expect(sets:IsVisible(), "the Sets tab opens")
        local all = scrollBox:GetDataProvider():GetSize()

        -- TransmogSet 490 of build 5.5.4.70268.
        sets:SelectSet(490)
        expect(sets.DetailsFrame.Name:GetText() == "Battlegear of the Lightning Emperor", "set 490")
        expect(sets.DetailsFrame.itemFramesPool:GetNumActive() == 8, "one item for each slot")

        WardrobeCollectionFrame:SetSearch("lightning emperor")
        sets:OnSearchUpdate()
        local found = scrollBox:GetDataProvider():GetSize()
        expect(found == 1 and found < all, "the set search finds one base set, got " .. found)
        "#,
    );
}
