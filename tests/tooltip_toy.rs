use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn c_tooltip_info_toy_by_item_id_uses_seeded_toy_state() {
    let env = env();
    let (tooltip_type, name): (i32, String) = env
        .eval(
            r#"
            local toyTip = C_TooltipInfo.GetToyByItemID(166779)
            return toyTip.type, toyTip.lines[1].leftText
            "#,
        )
        .unwrap();

    // R88h183 verified toy type 19 on Retail 70688 and Forever 70707.
    let expected_type = if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        19
    } else {
        0
    };
    assert_eq!(tooltip_type, expected_type);
    assert_eq!(name, "Transmorpher Beacon");
}

#[test]
fn toy_catalog_identity_is_consistent_across_toy_box_and_tooltip() {
    let env = env();
    env.exec(
        r#"
        local itemID, name, icon = C_ToyBox.GetToyInfo(86575)
        assert(itemID == 86575 and name == 'Chalice of Secrets' and icon == 305294)
        local _, piccolo, piccoloIcon = C_ToyBox.GetToyInfo(13379)
        assert(piccolo == 'Piccolo of the Flaming Fire' and piccoloIcon == 133942)
        "#,
    )
    .unwrap();
    env.exec("GameTooltip:SetToyByItemID(86575)").unwrap();
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    assert_eq!(state.tooltips[&id].lines[0].left_text, "Chalice of Secrets");
}

#[test]
fn game_tooltip_set_toy_by_item_id_populates_item_lines() {
    let env = env();
    env.exec("GameTooltip:SetToyByItemID(166779)").unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let tooltip = state
        .tooltips
        .get(&gt_id)
        .expect("tooltip data should exist");
    assert_eq!(tooltip.lines[0].left_text, "Transmorpher Beacon");
}

const TOY_CATALOG_NAMES: &str = r#"
    local function lines(id)
        local tip = C_TooltipInfo.GetToyByItemID(id)
        local out = {}
        for i, line in ipairs(tip.lines or {}) do out[i] = line.leftText end
        return tip, out
    end
    for _, t in ipairs({
        {id = 116771, name = 'Solar Spirehawk'},
        {id = 122708, name = "Primal Combatant's Medallion of Adaptation"},
        {id = 34472, name = 'Shard of Contempt'},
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

#[test]
fn c_tooltip_info_toy_route_publishes_catalog_names() {
    let env = env();
    env.exec(TOY_CATALOG_NAMES).unwrap();
}

#[test]
fn game_tooltip_set_toy_catalog_names_without_generic_line() {
    let env = env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        for _, t in ipairs({
            {18705, 'Mature Black Dragon Sinew'},
            {34472, 'Shard of Contempt'},
        }) do
            local direct = assert(C_TooltipInfo.GetToyByItemID(t[1]), 'toy data ' .. t[1])
            assert(direct.id == t[1], 'toy data identity ' .. t[1])
            assert(direct.lines[1].leftText == t[2], 'toy data title ' .. t[1])
            GameTooltip:Hide()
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
