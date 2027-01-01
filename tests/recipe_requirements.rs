//! Spec: `docs/specs/recipe-requirements.md`. The profession windows show what a recipe needs,
//! whose recipes they list, and the cooldown.

use crate::common::panel_fixtures::started_panel_env;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SpellCooldownState;

const CHAIN_PANTS: u32 = 2662;

fn start_cooldown(env: &WowLuaEnv) {
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    let cooldown = SpellCooldownState {
        start: 100.0,
        duration: 7200.0,
    };
    let mut sim = env.state().borrow_mut();
    sim.spell_cooldowns.insert(CHAIN_PANTS, cooldown);
}

#[cfg(modern_retail_api)]
#[test]
fn the_recipe_page_names_the_anvil_and_the_hammer() {
    let env = started_panel_env();
    env.exec(
        r#"
        OpenProfessionUIToSkillLine(164)
        local page = ProfessionsFrame.CraftingPage
        page:SelectRecipe(C_TradeSkillUI.GetRecipeInfo(2662))
        local text = page.SchematicForm.RequiredTools:GetText()
        assert(text and text:find("Anvil") and text:find("Blacksmith Hammer"), tostring(text))

        local function met()
            local rows = C_TradeSkillUI.GetRecipeRequirements(2662)
            assert(#rows == 2 and rows[1].type == Enum.RecipeRequirementType.SpellFocus)
            assert(rows[2].type == Enum.RecipeRequirementType.Totem)
            return rows[1].met, rows[2].met
        end
        A_Admin.ClearBags()
        local anvil, hammer = met()
        assert(anvil and not hammer, "a focus is near, the hammer is not carried")
        A_Admin.SetSpellFocusNearby("Anvil", false)
        assert(not met(), "the anvil is far")
        A_Admin.SetSpellFocusNearby("Anvil", true)
        assert(met())
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_recipe_with_quality_tiers_lists_its_products() {
    let env = started_panel_env();
    env.exec(
        r#"
        local items = C_TradeSkillUI.GetRecipeQualityItemIDs(450216)
        assert(table.concat(items, ",") == "222417,222418,222419")
        assert(C_TradeSkillUI.GetRecipeQualityItemIDs(2662) == nil)
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn the_window_title_names_the_owner_of_a_linked_profession() {
    let env = started_panel_env();
    env.exec(
        r#"
        assert(A_Admin.OpenTradeSkillFrom(164, "linked", "Thrall"))
        local title = ProfessionsFrame:GetTitleText():GetText()
        assert(title:find("[Thrall]", 1, true), title)
        assert(not ProfessionsFrame.CraftingPage.CreateButton:IsShown())
        C_TradeSkillUI.CloseTradeSkill()
        assert(not C_TradeSkillUI.IsTradeSkillLinked())

        A_Admin.OpenTradeSkillFrom(164, "runeforging")
        assert(C_TradeSkillUI.IsRuneforging() and not C_TradeSkillUI.IsTradeSkillLinked())
        A_Admin.OpenTradeSkillFrom(164, "guildMember")
        assert(C_TradeSkillUI.IsTradeSkillGuildMember() and not C_TradeSkillUI.IsRuneforging())
        C_TradeSkillUI.OpenTradeSkill(164)
        assert(not C_TradeSkillUI.IsTradeSkillGuildMember())
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
#[test]
fn the_trade_skill_window_shows_the_cooldown_and_a_linked_profession() {
    let env = started_panel_env();
    start_cooldown(&env);
    env.exec(&format!("VANILLA = {}", cfg!(vanilla_client_api)))
        .unwrap();
    env.exec(
        r#"
        local function select()
            for index = 1, GetNumTradeSkills() do
                if GetTradeSkillInfo(index) == "Copper Chain Pants" then
                    TradeSkillFrame_SetSelection(index)
                    return index
                end
            end
            error("no row")
        end
        A_Admin.OpenTradeSkillFrom(164, "player")
        local index = select()
        local remaining = GetTradeSkillCooldown(index) -- a 32-bit float: 7200.0005
        assert(math.abs(remaining - 7200) < 0.01, tostring(remaining))
        local expected = UIParent:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        expected:SetText(COOLDOWN_REMAINING .. " " .. SecondsToTime(7200))
        local shown = TradeSkillSkillCooldown:GetText()
        assert(shown == expected:GetText(), tostring(shown))
        A_Admin.SetSpellFocusNearby("Anvil", false)
        local name, near = GetTradeSkillTools(index)
        assert(name == "Anvil" and not near)
        CloseTradeSkill()

        A_Admin.OpenTradeSkillFrom(164, "linked", "Thrall")
        select()
        -- The Vanilla window does not read `IsTradeSkillLinked`.
        if not VANILLA then assert(not TradeSkillCreateButton:IsShown()) end
        local linked, owner = IsTradeSkillLinked()
        assert(linked and owner == "Thrall")
        CloseTradeSkill()
        assert(not IsTradeSkillLinked())
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn the_recipe_page_shows_the_cooldown() {
    let env = started_panel_env();
    start_cooldown(&env);
    env.exec("C_AddOns.LoadAddOn('Blizzard_ProfessionsTemplates'); assert(Professions.IsRecipeOnCooldown(2662))")
        .unwrap();
}
