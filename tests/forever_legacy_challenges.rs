#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_challenges_search_selects_matching_categories() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(SEARCH_CHALLENGES).unwrap();
    });
}

const SEARCH_CHALLENGES: &str = r#"
    LegacySystemFrame:ShowChallenges()
    local page = LegacySystemFrame.ChallengesPage
    local categories = page.CategoryList
    assert(page:IsVisible())
    assert(categories:OpenToCategory(15580, true), 'initial Paladin category is missing')
    assert(categories:OpenToCategory(15588, true), 'initial Blacksmithing category is missing')
    for _, input in ipairs({{'Novice Paladin',15580,15588}, {'Journeyman Blacksmith',15588,15580}}) do
        categories.SearchBox:SetText(input[1])
        assert(categories:OpenToCategory(input[2], true), 'matching category is missing: '..input[1])
        assert(categories:OpenToCategory(input[3], false) == nil, 'nonmatching category remains: '..input[1])
        local data = page.DetailPane.ScrollBox:GetDataProvider()
        assert(data and data:GetSize() > 0, 'no visible challenge cards for '..input[1])
    end
"#;
