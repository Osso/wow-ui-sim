//! The end of a content setter of `GameTooltip`, and the setters without data: clean room answer
//! 345, part 1. VERIFIED on Mists, INFERRED on Era and Anniversary.
//! See `docs/specs/classic-tooltip-setters.md`.
#![cfg(classic_client_api)]

use crate::common::env_with_tooltip_data;

const HELPERS: &str = r#"
    Tip = GameTooltip
    Steps = {}
    for _, script in ipairs({ "OnTooltipCleared", "OnTooltipSetItem", "OnTooltipSetSpell",
            "OnTooltipSetUnit", "OnShow", "OnHide" }) do
        Tip:HookScript(script, function(self)
            local where = self:IsShown() and "shown" or "hidden"
            Steps[#Steps + 1] = script .. " " .. where .. " " .. self:NumLines()
        end)
    end
    -- The scripts that ran, without the number of rows if `script` has none.
    function Expect(what, ...)
        local expected = { ... }
        local text = what .. ": " .. table.concat(Steps, ", ")
        assert(#Steps == #expected, text)
        for index, step in ipairs(expected) do
            assert(Steps[index]:sub(1, #step) == step, text)
        end
        Steps = {}
    end
    -- SetOwner with the same owner does not hide a shown tooltip (answer 343).
    function Own()
        Tip:Hide()
        Tip:SetOwner(UIParent, "ANCHOR_NONE")
        Steps = {}
    end
    function Fails(message, ...)
        local ok, text = pcall(...)
        assert(not ok and text:find(message, 1, true), tostring(text))
    end
    Setters = {
        OnTooltipSetItem = function() return Tip:SetItemByID(6948) end,
        OnTooltipSetSpell = function() return Tip:SetSpellByID(8690) end,
        OnTooltipSetUnit = function() return Tip:SetUnit("player") end,
    }
"#;

fn check(script: &str) {
    let env = env_with_tooltip_data();
    env.exec(HELPERS).expect("helpers");
    env.exec(script).unwrap();
}

#[test]
fn the_script_runs_on_a_hidden_tooltip_and_on_show_runs_once() {
    check(
        r#"
        for script, set in pairs(Setters) do
            Own()
            set()
            Expect(script, script .. " hidden", "OnShow shown")
            assert(Tip:IsShown() and Tip:NumLines() > 0)
            set()
            Expect(script .. " again", "OnTooltipCleared shown 0", script .. " shown")
        end
        "#,
    );
}

#[test]
fn without_an_owner_the_new_rows_go_and_the_tooltip_stays_hidden() {
    check(
        r#"
        for script, set in pairs(Setters) do
            Tip:Hide()
            Steps = {}
            set()
            Expect(script, script .. " hidden", "OnTooltipCleared hidden 0")
            assert(not Tip:IsShown() and Tip:NumLines() == 0)
        end
        "#,
    );
}

#[test]
fn an_item_without_data_shows_the_retrieving_row() {
    check(
        r#"
        for what, set in pairs({
            id = function() assert(Tip:SetItemByID(999999999) == false) end,
            link = function() assert(select('#', Tip:SetHyperlink("item:999999999")) == 0) end,
        }) do
            Own()
            set()
            Expect(what, "OnTooltipSetItem hidden 1", "OnShow shown 1")
            assert(GameTooltipTextLeft1:GetText() == RETRIEVING_ITEM_INFO)
            assert(Tip:GetItem() == nil)
        end
        "#,
    );
}

#[test]
fn an_unknown_spell_clears_and_hides() {
    check(
        r#"
        Own()
        Tip:SetText("Old text")
        Steps = {}
        assert(Tip:SetSpellByID(999999999) == false)
        Expect("unknown spell", "OnTooltipCleared shown 0", "OnHide hidden 0")
        assert(not Tip:IsShown() and Tip:GetOwner() == nil)
        "#,
    );
}

#[test]
fn a_unit_without_a_guid_and_a_link_without_a_record_change_nothing() {
    check(
        r#"
        Own()
        Tip:SetText("Old text")
        Steps = {}
        assert(Tip:SetUnit("nonexistent") == false)
        for _, link in ipairs({ "item:0", "item:-5", "spell:0", "currency:0", "mount:0" }) do
            Tip:SetHyperlink(link)
        end
        Expect("no record")
        assert(Tip:IsShown() and GameTooltipTextLeft1:GetText() == "Old text")
        "#,
    );
}

#[test]
fn the_link_of_the_shown_item_hides_the_tooltip() {
    check(
        r#"
        Own()
        Tip:SetHyperlink("item:6948")
        Tip:SetHyperlink("item:12640")
        assert(Tip:IsShown() and Tip:GetItem() == GetItemInfo(12640))
        Tip:SetHyperlink("item:12640")
        assert(not Tip:IsShown() and Tip:GetOwner() == nil)

        -- The content alone is not enough: a hidden tooltip shows the item.
        Own()
        Tip:SetHyperlink("item:12640")
        assert(Tip:IsShown())
        "#,
    );
}

#[test]
fn the_results_and_the_usage_errors() {
    check(
        r#"
        Own()
        assert(Tip:SetItemByID("6948") == false and Tip:GetItem() == GetItemInfo(6948))
        assert(Tip:SetSpellByID("8690") == true)
        assert(Tip:SetUnit("player") == true)

        Fails("Usage: GameTooltip:SetItemByID(ID)", Tip.SetItemByID, Tip)
        Fails("Usage: GameTooltip:SetItemByID(ID)", Tip.SetItemByID, Tip, "Hearthstone")
        for _, id in ipairs({ "Hearthstone", -1 }) do
            Fails("Invalid spell ID in GameTooltip:SetSpellByID", Tip.SetSpellByID, Tip, id)
        end
        Fails("Invalid spell ID in GameTooltip:SetSpellByID", Tip.SetSpellByID, Tip)
        Fails('Usage: GameTooltip:SetUnit("unit"[, hideStatus])', Tip.SetUnit, Tip)
        Fails("Usage: GameTooltip:SetHyperlink(link)", Tip.SetHyperlink, Tip)
        "#,
    );
}
