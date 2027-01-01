//! Collect at the host DTO's actual Lua color-callback boundary.
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn collect_in_colors(env: &WowLuaEnv) {
    env.exec(&format!(
        "D56 = {}",
        matches!(
            wow_ui_sim::client_profile::ACTIVE,
            wow_ui_sim::client_profile::ClientProfile::Retail
                | wow_ui_sim::client_profile::ClientProfile::Ptr
        )
    ))
    .unwrap();
    env.exec(
        r#"
        colorCalls = 0
        local original = CreateColor
        CreateColor = function(...)
            colorCalls = colorCalls + 1
            collectgarbage('collect')
            return original(...)
        end
        function CheckTip(tip, name)
            assert(type(tip) == 'table' and type(tip.lines) == 'table')
            assert(tip.lines[1].leftText == name)
            assert(colorCalls > 0, 'must exercise collecting callback')
        end
    "#,
    )
    .unwrap();
}

#[test]
fn spell_parent_survives_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    collect_in_colors(&env);
    env.exec("local t = C_TooltipInfo.GetSpellByID(19750); CheckTip(t, 'Flash of Light'); assert(t.id == 19750 and t.wordWrapMinWidth == 240)").unwrap();
}

#[test]
fn action_parent_survives_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.state().borrow_mut().action_bars.insert(5, 19750);
    collect_in_colors(&env);
    env.exec(&format!("WRATH = {}", ACTIVE == ClientProfile::Wrath))
        .unwrap();
    env.exec(
        r#"
        local original = CreateColor
        HIGHLIGHT_FONT_COLOR = {r=0.25, g=0.75, b=0.5}
        -- The producer reads the white client row; Wrath reads the global.
        local highlight = WRATH and HIGHLIGHT_FONT_COLOR or {r=1, g=1, b=1}
        CreateColor = function(r, g, b, a)
            -- R81 Q3: binding is removed; collect at the remaining highlight color boundary.
            if r == highlight.r and g == highlight.g and b == highlight.b then
                return original(r, g, b, a)
            end
            return {r=r, g=g, b=b, a=a}
        end
        local t = C_TooltipInfo.GetAction(5)
        CheckTip(t, 'Flash of Light')
        for _, line in ipairs(t.lines) do
            assert(not line.leftText:find('Key bound') and line.leftText ~= 'Not bound')
        end
    "#,
    )
    .unwrap();
}

#[test]
fn unit_parent_survives_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let name = env.state().borrow().player.name.clone();
    collect_in_colors(&env);
    env.exec(&format!("local t = C_TooltipInfo.GetUnit('player'); CheckTip(t, {name:?}); assert(#t.lines == 4 and type(t.guid) == 'string')")).unwrap();
}

const CURRENCY_GC_PROBE: &str = r#"
        local t = C_TooltipInfo.GetCurrencyByID(FixtureCurrencyID, 99)
        assert(t.id == FixtureCurrencyID)
        if R84RetailCurrencyTooltip then
            assert(t.quantity == nil, 'R84 Q4: amount must not populate top-level quantity')
            local currency = C_CurrencyInfo.GetCurrencyInfo(FixtureCurrencyID)
            assert(t.lines[1].leftText == FixtureCurrencyName and not t.lines[1].wrapText,
                'R84 Q2: title is the unwrapped first row')
            local hasDescription = false
            for index = 2, #t.lines do
                local line = t.lines[index]
                if line.leftText == currency.description and line.wrapText == true then
                    hasDescription = true
                    break
                end
            end
            assert(hasDescription, 'R84 Q2: wrapped description row follows the title')
        else
            assert(t.quantity == 99)
            assert(t.lines[1].leftText == FixtureCurrencyName)
            local amount = t.lines[2] and t.lines[2].leftText:gsub('|c%x%x%x%x%x%x%x%x', ''):gsub('|r', '')
            assert(#t.lines == (FixtureAmountLine and 2 or 1) and amount == FixtureAmountLine, amount)
        end
        assert(t.lines[1].leftColor ~= nil and colorCalls > 0)
        "#;

#[test]
fn currency_parent_survives_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    collect_in_colors(&env);
    let retail_tooltip = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    let (id, name) = if matches!(ACTIVE, ClientProfile::WowForever | ClientProfile::Mists) {
        (515, "Darkmoon Prize Ticket")
    } else {
        (2245, "Valorstones")
    };
    env.exec(&format!("R84RetailCurrencyTooltip={retail_tooltip}; FixtureCurrencyID={id}; FixtureCurrencyName={name:?}")).unwrap();
    if ACTIVE == ClientProfile::Mists {
        // VERIFIED (clean room answer 110): a held currency without a maximum has a total line,
        // and the optional amount does not change it.
        env.exec("FixtureAmountLine = 'Total: 3'").unwrap();
    }
    // WM97 DQ6: the title's allocated color parent must survive collection.
    // VERIFIED — R84 Q2/Q4: Retail emits title/description rows and omits top-level
    // quantity for an amount. See docs/specs/tooltip-currency.md.
    env.exec(CURRENCY_GC_PROBE).unwrap();
}

#[test]
fn toy_parent_survives_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    collect_in_colors(&env);
    env.exec("local t = C_TooltipInfo.GetToyByItemID(18660); CheckTip(t, 'World Enlarger'); assert(t.id == 18660)").unwrap();
}

#[test]
fn aura_parent_survives_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.state().borrow_mut().player.buffs.clear();
    env.exec("A_Admin.AddBuff(21562, 'Audit Aura', 136243, 60, 1)")
        .unwrap();
    collect_in_colors(&env);
    // The name, the aura text and the time that is left.
    env.exec("local t = C_TooltipInfo.GetUnitAura('player', 1, 'HELPFUL'); CheckTip(t, 'Audit Aura'); assert(#t.lines == 3)").unwrap();
}

#[test]
fn pet_parent_survives_markup_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let id = {
        let mut state = env.state().borrow_mut();
        let pet = state.world.pets.first_mut().unwrap();
        pet.name = "|cffff0000Audit Pet|r".into();
        pet.pet_id.clone()
    };
    collect_in_colors(&env);
    env.exec(&format!("local t = C_TooltipInfo.GetCompanionPet({id:?}); CheckTip(t, D56 and '|cffff0000Audit Pet|r' or 'Audit Pet'); assert(t.id == {id:?})")).unwrap();
}

#[test]
fn achievement_parent_survives_markup_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let id = {
        let mut state = env.state().borrow_mut();
        let (&id, achievement) = state.achievements.iter_mut().next().unwrap();
        achievement.name = "|cffff0000Audit Achievement|r".into();
        id
    };
    collect_in_colors(&env);
    env.exec(&format!("CheckTip(C_TooltipInfo.GetAchievementByID({id}), D56 and '|cffff0000Audit Achievement|r' or 'Audit Achievement')")).unwrap();
}

#[test]
fn mount_parent_survives_markup_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    {
        let mut state = env.state().borrow_mut();
        let mount = state
            .world
            .mounts
            .iter_mut()
            .find(|m| m.spell_id == 23338)
            .unwrap();
        mount.spell_id = 4_000_000_001;
        mount.name = "|cffff0000Audit Mount|r".into();
    }
    collect_in_colors(&env);
    env.exec("local t = C_TooltipInfo.GetMountBySpellID(4000000001); CheckTip(t, D56 and '|cffff0000Audit Mount|r' or 'Audit Mount'); assert(t.id == 4000000001 and t.wordWrapMinWidth == 240)").unwrap();
}

#[test]
fn markup_segments_and_shapeshift_parent_survive_color_collection() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.exec("SetCVar('UberTooltips', '0')").unwrap();
    env.replace_shapeshift_forms(vec![
        markup_form(465, "Plain |cffff0000Red|r End"),
        markup_form(32223, "Plain |cff00ff00Green|r End"),
    ]);
    let modern = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
    // The colors of each form. The name has one color, or one for each segment; Forever has both. Retail,
    // PTR and Forever: one more for the empty entry of the costs and the range (answer 401). On Forever
    // the first form has a rank, which is one more.
    let colors = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => "{2, 2}",
        ClientProfile::WowForever => "{6, 5}",
        _ => "{3, 3}",
    };
    let rank = if ACTIVE == ClientProfile::WowForever {
        "'Rank 1'"
    } else {
        "nil"
    };
    env.exec(&format!(
        "local modern, colors, rank = {modern}, {colors}, {rank}\n{SHAPESHIFT_GC_PROBE}"
    ))
    .unwrap();
}

fn markup_form(spell_id: u32, name: &str) -> wow_ui_sim::lua_api::state::ShapeshiftForm {
    wow_ui_sim::lua_api::state::ShapeshiftForm {
        name: name.into(),
        texture: String::new(),
        spell_id,
        is_active: false,
        is_castable: true,
    }
}

const SHAPESHIFT_GC_PROBE: &str = r#"
    local cases = {{465, 'Red', 'ffff0000', 1, 0}, {32223, 'Green', 'ff00ff00', 0, 1}}
    local calls = 0
    hooksecurefunc('CreateColor', function()
        calls = calls + 1
        collectgarbage('collect')
    end)
    for slot, case in ipairs(cases) do
        calls = 0
        local tip = C_TooltipInfo.GetShapeshift(slot)
        assert(tip.id == case[1], 'shapeshift tooltip identity')
        local line = tip.lines[1]
        assert(line.rightText == (slot == 1 and rank or nil), 'rank of the form')
        local segments = line.leftColorSegments
        if modern then
            assert(line.leftText == 'Plain |c' .. case[3] .. case[2] .. '|r End', 'retained markup')
            assert(segments == nil and line.leftColor.a == nil, 'modern color representation')
            assert(calls == colors[slot], 'collection at the side color factory')
        else
            assert(line.leftText == 'Plain ' .. case[2] .. ' End', 'stripped markup')
            assert(#segments == 3 and calls == colors[slot], 'collection for each markup segment: ' .. #segments .. ', ' .. calls)
            assert(segments[1].text == 'Plain ' and segments[2].text == case[2] and segments[3].text == ' End')
            local r, g, b = segments[2].color:GetRGB()
            assert(r == case[4] and g == case[5] and b == 0, 'markup color')
        end
    end
"#;
