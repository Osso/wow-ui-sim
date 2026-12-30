//! WM98 modern data getters retain eligible costs; historical frame notes are not an oracle.
#![cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_6_2_0_difficulty_identifiers(env: &WowLuaEnv) {
    env.exec(r#"
        assert(DifficultyUtil.ID.DungeonMythic == 23)
        assert(DifficultyUtil.ID.DungeonTimewalker == 24)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn patch_6_2_0_spell_link_retains_eligible_cost(env: &WowLuaEnv) {
    supply_spell_cost(env);
    env.exec(SPELL_LINK_DATA_PROBE).unwrap();
    // Blizzard_GameTooltip/Mainline/GameTooltip.lua:951 supplies the setters and GetSpell.
    env.exec(SPELL_LINK_COST_PROBE).unwrap();
}
}

#[test]
fn patch_6_2_0_spell_link_data_retains_eligible_cost_bare() {
    let env = WowLuaEnv::new().unwrap();
    supply_spell_cost(&env);
    env.exec(SPELL_LINK_DATA_PROBE).unwrap();
}

fn supply_spell_cost(env: &WowLuaEnv) {
    // UNKNOWN R81 Q2 helper output: supply host text, not a guessed cost.
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(19750)
        .or_default()
        .cost = Some("host MANA cost".into());
}

const SPELL_LINK_DATA_PROBE: &str = r#"
        local directData = C_TooltipInfo.GetSpellByID(19750)
        local linkedData = C_TooltipInfo.GetHyperlink('spell:19750')
        assert(#directData.lines == #linkedData.lines)
        local cost = false
        for index, line in ipairs(directData.lines) do
            -- The description of a link is without the power of the player.
            if line.type ~= Enum.TooltipDataLineType.SpellDescription then
                assert(line.leftText == linkedData.lines[index].leftText)
            end
            cost = cost or line.leftText:find('MANA') ~= nil
        end
        assert(cost, 'spell cost line')
    "#;

const SPELL_LINK_COST_PROBE: &str = r#"
        local tooltip = CreateFrame('GameTooltip', 'P620Tooltip', UIParent, 'GameTooltipTemplate')
        tooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        local function textLines()
            local lines = {}
            for i = 1, tooltip:NumLines() do
                lines[#lines + 1] = tooltip:GetLeftLine(i):GetText()
            end
            return table.concat(lines, '\n')
        end
        tooltip:SetSpellByID(19750)
        local direct = textLines()
        assert(direct:find('MANA'), 'direct spell cost: ' .. direct)
        for _, link in ipairs({'spell:19750', '|Hspell:19750|h[Flash of Light]|h'}) do
            tooltip:SetHyperlink(link)
            local linked = textLines()
            assert(linked:find('Flash of Light'), 'linked spell title: ' .. linked)
            assert(linked:find('MANA'), 'linked spell cost: ' .. linked)
            local name, id = tooltip:GetSpell()
            assert(name == 'Flash of Light' and id == 19750)
        end
        tooltip:SetSpellByID(19750)
        assert(textLines():find('MANA'), textLines())
    "#;
