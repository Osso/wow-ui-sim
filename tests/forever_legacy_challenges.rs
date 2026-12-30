#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_challenges_search_selects_matching_categories() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(OPEN_CHALLENGES).unwrap();
        for (query, shown, hidden) in [
            ("Novice Paladin", 15580, 15588),
            ("Journeyman Blacksmith", 15588, 15580),
        ] {
            env.exec(&format!(
                "LegacySystemFrame.ChallengesPage.CategoryList.SearchBox:SetText({query:?})"
            ))
            .unwrap();
            env.fire_on_update(0.016).unwrap(); // OnTextChanged filters the list
            env.exec(&format!("AssertMatchingChallenges({shown}, {hidden})"))
                .unwrap();
        }
    });
}

const OPEN_CHALLENGES: &str = r#"
    LegacySystemFrame:ShowChallenges()
    local page = LegacySystemFrame.ChallengesPage
    local categories = page.CategoryList
    assert(page:IsVisible())
    assert(categories:OpenToCategory(15580, true), 'initial Paladin category is missing')
    assert(categories:OpenToCategory(15588, true), 'initial Blacksmithing category is missing')
    function AssertMatchingChallenges(shown, hidden)
        local query = categories.SearchBox:GetText()
        assert(categories:OpenToCategory(shown, true), 'matching category is missing: '..query)
        assert(categories:OpenToCategory(hidden, false) == nil, 'nonmatching category remains: '..query)
        local data = page.DetailPane.ScrollBox:GetDataProvider()
        assert(data and data:GetSize() > 0, 'no visible challenge cards for '..query)
        local found = false
        for _, card in ipairs(page.DetailPane.ScrollBox:GetFrames()) do
            if card:IsVisible() and card.Label:GetText() == query then
                assert(card.Shield.Points:GetText() == '1', 'legacy point reward must be visible')
                found = true
            end
        end
        assert(found, 'visible challenge title missing: '..query)
    end
"#;
