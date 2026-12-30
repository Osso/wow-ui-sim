#![cfg(modern_retail_api)]
//! R80 Q2: ordinary item-mod amounts remain UNKNOWN; do not emit estimated stats.
#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

#[test]
fn item_r80_original_consumers_omit_unsupplied_stat_amounts() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    env.exec(
        r#"
        local function check(data)
            assert(data and data.id == 17193, 'selected item')
            for _, line in ipairs(data.lines) do
                assert(not string.match(line.leftText or '', '^%+%d+ '),
                    'R80 Q2: ordinary item stats have no verified amount producer')
            end
        end
        check(C_TooltipInfo.GetItemByID(17193))
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        -- The Classic tooltip keeps no data: read its lines there.
        local function checkTooltip(getter)
            if GameTooltip.GetPrimaryTooltipData then
                check(GameTooltip:GetPrimaryTooltipData())
                assert(GameTooltip:GetPrimaryTooltipInfo().getterName == getter)
                return
            end
            assert(GameTooltip:NumLines() > 0, getter)
            for line = 1, GameTooltip:NumLines() do
                local text = _G['GameTooltipTextLeft' .. line]:GetText() or ''
                assert(not text:match('^%+%d+ '), getter .. ' ' .. text)
            end
        end
        GameTooltip:SetItemByID(17193)
        checkTooltip('GetItemByID')
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE') -- the link of the shown item hides it
        GameTooltip:SetHyperlink('item:17193')
        checkTooltip('GetHyperlink')
        "#,
    )
    .unwrap();
}

#[test]
fn item_r80_original_consumers_use_final_host_amounts_and_metadata() {
    use wow_ui_sim::c_api::item_tooltip::{ItemTooltipInput, ItemTooltipStat};
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    let level = wow_ui_sim::items::get_item(17193).unwrap().item_level;
    // Era and Anniversary have `breakUpLargeNumbers` off; Wrath has no such setting.
    let plain_digits = cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    let large = if plain_digits { "+1234" } else { "+1,234" };
    for (amount, shown) in [(1_234, large), (-9, "-9")] {
        env.state().borrow_mut().item_tooltip_inputs.insert(
            (17193, level),
            ItemTooltipInput {
                stats: vec![ItemTooltipStat {
                    label: "Strength".into(),
                    amount,
                }],
                guid: Some("Item-1-00000080".into()),
                hyperlink: Some("item:17193".into()),
                override_item_level: Some(700),
                is_corrupted_item: Some(true),
                is_azerite_empowered_item: Some(false),
                is_azerite_item: Some(true),
            },
        );
        env.exec(&format!(r#"
            local expected = '{shown} Strength'
            local function check(data)
                assert(data.id == 17193)
                assert(data.guid == 'Item-1-00000080' and data.hyperlink == 'item:17193')
                assert(data.overrideItemLevel == 700)
                assert(data.isCorruptedItem == true and data.isAzeriteEmpoweredItem == false and data.isAzeriteItem == true)
                local line
                for _, entry in ipairs(data.lines) do
                    if entry.leftText == expected then line = entry end
                end
                assert(line, 'host amount, not level/class estimate')
                assert(line.wrapText == nil, 'R80 Q1: unwrapped lines omit wrapText')
                assert(line.rightText == nil and line.rightColor == nil)
                assert(line.guid == nil and line.isCorruptedItem == nil, 'metadata is top-level')
            end
            check(C_TooltipInfo.GetItemByID(17193))
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetItemByID(17193)
            local function checkTooltip()
                if GameTooltip.GetPrimaryTooltipData then
                    check(GameTooltip:GetPrimaryTooltipData())
                end
                local found = false
                for index = 1, GameTooltip:NumLines() do
                    found = found or _G['GameTooltipTextLeft' .. index]:GetText() == expected
                end
                assert(found, 'stat line')
            end
            checkTooltip()
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetHyperlink('item:17193')
            checkTooltip()
        "#)).unwrap();
    }
    env.state().borrow_mut().item_tooltip_inputs.clear();
    env.exec(
        r#"
        local data = C_TooltipInfo.GetItemByID(17193)
        assert(data.guid == nil and data.isCorruptedItem == nil and data.overrideItemLevel == nil)
        for _,line in ipairs(data.lines) do assert(line.leftText ~= '-9 Strength') end
    "#,
    )
    .unwrap();
}
