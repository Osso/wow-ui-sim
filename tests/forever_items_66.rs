#![cfg(feature = "client-wowforever")]

const CASES: &str = r#"
local cases = {
    {id=724, name='Goretusk Liver Pie', level=15, required=5, stack=20, price=25,
     icon=133952, bonding=0, spell=1248384, effect='Nutritious Food',
     desc='Restores 234 health over 21 sec.  Must remain seated while eating. If you spend at least 10 sec eating, you will become well fed and gain 3 Strength for 15 min. ',
     cooldown=ITEM_COOLDOWN_TOTAL:format(SECONDS_ABBR:format(1))},
    {id=737, name='Holy Spring Water', level=1, required=0, stack=1, price=0,
     icon=134712, bonding=1, spell=3591, effect='Blessing of the Holy Spring',
     desc='Blessing from the Holy Spring of Stranglethorn Vale.',
     cooldown=ITEM_COOLDOWN_TOTAL:format(MINUTES_ABBR:format(5))},
}
"#;

fn check_items(body: &str) {
    let env = crate::common::forever_game_env();
    env.exec(&format!(
        "{CASES}\nfor _, c in ipairs(cases) do\n{body}\nend"
    ))
    .unwrap();
}

#[test]
fn forever_items_66_get_item_info_matches_join() {
    check_items(
        r#"
        local name, link, quality, level, required, _, _, stack, _, icon, price, _, _, bonding =
            C_Item.GetItemInfo(c.id)
        assert(name == c.name and link:find('item:' .. c.id .. ':', 1, true), c.name)
        assert(quality == 1 and level == c.level and required == c.required, c.name .. ': levels')
        assert(stack == c.stack and price == c.price and bonding == c.bonding, c.name .. ': values')
        assert(icon == c.icon and C_Item.GetItemIconByID(c.id) == c.icon, c.name .. ': icon')
        assert(C_Item.GetItemNameByID(c.id) == c.name and C_Item.GetItemQualityByID(c.id) == 1)
        assert(C_Item.GetItemMaxStackSizeByID(c.id) == c.stack, c.name .. ': stack')
        local effect, spell = C_Item.GetItemSpell(c.id)
        assert(effect == c.effect and spell == c.spell, c.name .. ': item spell')
    "#,
    );
}

#[test]
fn forever_items_66_tooltips_match_join() {
    check_items(
        r#"
        local data = assert(C_TooltipInfo.GetItemByID(c.id), c.name)
        assert(data.id == c.id and data.lines[1].leftText == c.name, c.name .. ': identity')
        local level = 'Item Level ' .. c.level
        assert(data.lines[2].leftText == level, c.name .. ': level')
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetItemByID(c.id)
        assert(GameTooltip:IsVisible() and GameTooltip:NumLines() >= 2, c.name .. ': visible')
        assert(GameTooltip:GetLeftLine(1):GetText() == c.name, c.name .. ': title')
        assert(GameTooltip:GetLeftLine(2):GetText() == level, c.name .. ': visible level')
        GameTooltip:Hide()
    "#,
    );
}

#[test]
fn forever_items_66_use_lines_match_spell_description_exactly_once() {
    check_items(
        r#"
        assert(C_Spell.GetSpellDescription(c.spell) == c.desc, c.name .. ': spell description')
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetItemByID(c.id)
        local use = 'Use: ' .. c.desc .. (c.cooldown and ' ' .. c.cooldown:gsub('|4(.-):(.-);', '%2') or '')
        local count = 0
        for i = 1, GameTooltip:NumLines() do
            if GameTooltip:GetLeftLine(i):GetText() == use then count = count + 1 end
        end
        assert(count == 1, c.name .. ': Use line count ' .. count)
        GameTooltip:Hide()
    "#,
    );
}
