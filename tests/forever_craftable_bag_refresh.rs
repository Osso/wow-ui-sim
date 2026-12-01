#![cfg(feature = "client-wowforever")]

#[test]
fn original_recipe_row_refreshes_after_two_stock_changes() {
    let env = crate::common::forever_game_env();
    env.exec(CRAFTING).unwrap();
}

const CRAFTING: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 5, 2840, 4)
    OpenProfessionUIToSkillLine(164)
    A_Admin.AdvanceTime(0.1)
    local page = ProfessionsFrame.CraftingPage
    local function assertCount(count)
        local expected = ('[%d]'):format(count)
        assert(page.CreateAllButton:GetText():find(expected, 1, true))
        for _, row in ipairs(page.RecipeList.ScrollBox:GetFrames()) do
            if row:IsVisible() and row.Label and row.Label:GetText() == 'Copper Chain Pants' then
                assert(row.Count:IsVisible() and row.Count:GetText():find(expected, 1, true),
                    'recipe row expected '..expected..', got '..tostring(row.Count:GetText()))
                return
            end
        end
        error('visible Copper Chain Pants row missing')
    end
    assertCount(1)
    for _, sample in ipairs({{20, 5}, {8, 2}}) do
        A_Admin.AddBagItem(0, 5, 2840, sample[1])
        A_Admin.FireEvent('BAG_UPDATE', 0)
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        A_Admin.AdvanceTime(0.1)
        assertCount(sample[2])
    end
"#;
