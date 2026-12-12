#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;

const CASES: &str = r#"
local CASES = {
    {
        id = 724, name = "Goretusk Liver Pie", itemSpell = "Nutritious Food",
        level = 15, required = 5, quality = 1, bonding = 0, stack = 20,
        sellPrice = 25, icon = 133952,
        text = "Item Level 15",
    },
    {
        id = 737, name = "Holy Spring Water",
        itemSpell = "Blessing of the Holy Spring",
        level = 1, required = 0, quality = 1, bonding = 1, stack = 1,
        sellPrice = 0, icon = 134712,
        text = "Item Level 1",
    },
}
"#;

const ITEM_QUERY: &str = r#"
local function checkItemInfo(c)
    local name, link, quality, level, required = C_Item.GetItemInfo(c.id)
    local stack, _, icon = select(8, C_Item.GetItemInfo(c.id))
    local sellPrice, _, _, bonding = select(11, C_Item.GetItemInfo(c.id))
    assert(name == c.name, "item name for " .. c.id)
    assert(link and link:find("item:" .. c.id, 1, true), "link for " .. c.id)
    assert(quality == c.quality, "quality for " .. c.id)
    assert(level == c.level, "level for " .. c.id)
    assert(required == c.required, "required level for " .. c.id)
    assert(stack == c.stack, "stack for " .. c.id)
    assert(icon == c.icon, "icon in GetItemInfo for " .. c.id)
    assert(sellPrice == c.sellPrice, "vendor price for " .. c.id)
    assert(bonding == c.bonding, "bonding for " .. c.id)
    assert(C_Item.GetItemIconByID(c.id) == c.icon, "icon by ID for " .. c.id)
    assert(C_Item.GetItemNameByID(c.id) == c.name, "name by ID for " .. c.id)
    assert(C_Item.GetItemQualityByID(c.id) == c.quality,
        "quality by ID for " .. c.id)
    assert(C_Item.GetItemMaxStackSizeByID(c.id) == c.stack,
        "max stack by ID for " .. c.id)
end
"#;

const TOOLTIP_QUERY: &str = r#"
local function hasText(data, text)
    for _, line in ipairs(data.lines) do
        if line.leftText == text then return true end
    end
    return false
end
local function checkTooltip(c)
    local data = C_TooltipInfo.GetItemByID(c.id)
    assert(data and data.id == c.id, "tooltip id for " .. c.id)
    assert(data.lines and #data.lines > 0, "tooltip lines for " .. c.id)
    assert(data.lines[1].leftText == c.name, "tooltip name for " .. c.id)
    assert(hasText(data, c.text), "tooltip level for " .. c.id)
    GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
    assert(GameTooltip:SetItemByID(c.id), "SetItemByID for " .. c.id)
    assert(GameTooltip:IsVisible(), "visible tooltip for " .. c.id)
    assert(GameTooltip:NumLines() > 0, "visible lines for " .. c.id)
    assert(GameTooltip:GetLeftLine(1):GetText() == c.name,
        "visible name for " .. c.id)
    GameTooltip:Hide()
end
"#;

const SPELL_DISTINCTION: &str = r#"
local function checkSpell(c)
    local itemName = C_Item.GetItemInfo(c.id)
    local spellName, spellID = C_Item.GetItemSpell(c.id)
    assert(spellName == c.itemSpell, "item spell name for " .. c.id)
    assert(type(spellID) == "number" and spellID > 0,
        "item spell ID for " .. c.id)
    assert(spellName ~= itemName, "spell name differs from item for " .. c.id)
    assert(C_Spell.GetSpellName(spellID) == spellName,
        "spell lookup for " .. c.id)
end
"#;

fn check_items(script: &str) {
    let env = forever_game_env();
    env.exec(&format!(
        "{CASES}\n{script}\nfor _, c in ipairs(CASES) do checkItemInfo(c) end"
    ))
    .unwrap();
}

fn check_tooltips(script: &str) {
    let env = forever_game_env();
    env.exec(&format!(
        "{CASES}\n{script}\nfor _, c in ipairs(CASES) do checkTooltip(c) end"
    ))
    .unwrap();
}

fn check_spells(script: &str) {
    let env = forever_game_env();
    env.exec(&format!(
        "{CASES}\n{script}\nfor _, c in ipairs(CASES) do checkSpell(c) end"
    ))
    .unwrap();
}

#[test]
fn forever_items_66_get_item_info_matches_join() {
    check_items(ITEM_QUERY);
}

#[test]
fn forever_items_66_tooltips_match_join() {
    check_tooltips(TOOLTIP_QUERY);
}

#[test]
fn forever_items_66_spell_names_differ_from_item_names() {
    check_spells(SPELL_DISTINCTION);
}
