use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = crate::common::env_with_tooltip_data();
    crate::common::collection_rows::supply_toys(&env);
    env
}

#[cfg(modern_retail_api)]
#[test]
fn c_tooltip_info_toy_by_item_id_uses_seeded_toy_state() {
    let env = env();
    let (tooltip_type, name): (i32, String) = env
        .eval(
            r#"
            local toyTip = C_TooltipInfo.GetToyByItemID(18660)
            return toyTip.type, toyTip.lines[1].leftText
            "#,
        )
        .unwrap();

    // R88h183 verified toy type 19 on Retail 70688 and Forever 70707.
    let expected_type = if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        19
    } else {
        0
    };
    assert_eq!(tooltip_type, expected_type);
    assert_eq!(name, "World Enlarger");
}

#[test]
fn toy_catalog_identity_is_consistent_across_toy_box_and_tooltip() {
    let env = env();
    env.exec(
        r#"
        local itemID, name, icon = C_ToyBox.GetToyInfo(10645)
        assert(itemID == 10645 and name == 'Gnomish Death Ray' and icon == 133002)
        local _, reflector, reflectorIcon = C_ToyBox.GetToyInfo(18639)
        assert(reflector == 'Ultra-Flash Shadow Reflector' and reflectorIcon == 133874)
        "#,
    )
    .unwrap();
    env.exec("GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE'); GameTooltip:SetToyByItemID(10645)")
        .unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    assert_eq!(state.tooltips[&id].lines[0].left_text, "Gnomish Death Ray");
}

#[test]
fn game_tooltip_set_toy_by_item_id_populates_item_lines() {
    let env = env();
    env.exec("GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE'); GameTooltip:SetToyByItemID(18660)")
        .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let tooltip = state
        .tooltips
        .get(&gt_id)
        .expect("tooltip data should exist");
    assert_eq!(tooltip.lines[0].left_text, "World Enlarger");
}

#[cfg(modern_retail_api)]
const TOY_CATALOG_NAMES: &str = r#"
    local function lines(id)
        local tip = C_TooltipInfo.GetToyByItemID(id)
        local out = {}
        for i, line in ipairs(tip.lines or {}) do out[i] = line.leftText end
        return tip, out
    end
    for _, t in ipairs({
        {id = 12640, name = 'Lionheart Helm'},
        {id = 19168, name = 'Blackguard'},
        {id = 17193, name = 'Sulfuron Hammer'},
        {id = 18705, name = 'Mature Black Dragon Sinew'},
    }) do
        local tip, out = lines(t.id)
        assert(tip.id == t.id, 'toy route identity ' .. t.id)
        assert(out[1] == t.name, 'toy name ' .. t.id .. ': ' .. tostring(out[1]))
        for i = 1, #out do
            assert(out[i] ~= 'No description available.', 'generic toy line ' .. t.id)
        end
    end
"#;

#[cfg(modern_retail_api)]
#[test]
fn c_tooltip_info_toy_route_publishes_catalog_names() {
    let env = env();
    env.exec(TOY_CATALOG_NAMES).unwrap();
}

/// The use spell of the Divining Scroll, 6310, has no text on any client. INFERRED: the client shows no empty line.
#[cfg(modern_retail_api)]
#[test]
fn a_collected_toy_without_an_effect_text_has_no_effect_line() {
    let env = env();
    env.state().borrow_mut().world.toys[0].item_id = 5456;
    env.exec(
        r#"
        local function effect(id)
            for _, line in ipairs(C_TooltipInfo.GetToyByItemID(id).lines) do
                if line.type == Enum.TooltipDataLineType.ToyEffect then return line.leftText end
            end
        end
        assert(effect(5456) == nil, effect(5456))
        assert(effect(18639):find("^Reflects Shadow spells"), effect(18639))
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn game_tooltip_set_toy_catalog_names_without_generic_line() {
    let env = env();
    env.exec(
        r#"
        for _, t in ipairs({
            {18705, 'Mature Black Dragon Sinew'},
            {17193, 'Sulfuron Hammer'},
        }) do
            local direct = assert(C_TooltipInfo.GetToyByItemID(t[1]), 'toy data ' .. t[1])
            assert(direct.id == t[1], 'toy data identity ' .. t[1])
            assert(direct.lines[1].leftText == t[2], 'toy data title ' .. t[1])
            GameTooltip:Hide()
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetToyByItemID(t[1])
            assert(GameTooltip:IsVisible(), 'toy tooltip hidden ' .. t[1])
            for i = 1, GameTooltip:NumLines() do
                local left = _G['GameTooltipTextLeft' .. i]
                if left then
                    assert(left:GetText() ~=
                        'No description available.', 'generic toy line ' .. t[1])
                end
            end
        end
        "#,
    )
    .unwrap();
}
