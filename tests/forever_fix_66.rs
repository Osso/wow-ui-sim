#![cfg(feature = "client-wowforever")]

const CHECK: &str = r#"
    local function check(spell, cast, aura)
        local name = assert(C_Spell.GetSpellName(spell))
        local description = C_Spell.GetSpellDescription(spell)
        assert(description == cast, name .. ': ' .. tostring(description))
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetSpellByID(spell)
        assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == name, name)
        local found = false
        for i = 2, GameTooltip:NumLines() do
            local line = GameTooltip:GetLeftLine(i):GetText()
            assert(line ~= aura, name .. ': aura text in cast tooltip')
            -- The tooltip chooses the word, the getter keeps the code.
            if cast and line == cast:gsub('|4hour:hrs;', 'hour') then found = true end
        end
        assert(cast == nil or found, name .. ': missing cast line')
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(spell, name, 135987, 30, 1, 'player')
        local id = assert(C_UnitAuras.GetUnitAuraBySpellID('player', spell)).auraInstanceID
        GameTooltip:SetUnitBuff('player', 1)
        assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(2):GetText() == aura, name .. ': index')
        GameTooltip:ClearLines()
        GameTooltip:SetUnitBuffByAuraInstanceID('player', id)
        assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(2):GetText() == aura, name .. ': instance')
    end
"#;

fn replay(cases: &str) {
    let env = crate::common::forever_game_env();
    env.exec(&format!("{CHECK}\n{cases}")).unwrap();
}

#[test]
fn forever_fix66_breathing_and_cenarion_cast_and_aura_text() {
    replay(
        r#"
        local breath = 'Allows the target to breathe underwater for 10 min.'
        check(131, breath, 'Waterbreathing.')
        check(5697, breath, 'Underwater Breathing.')
        check(30754, nil, 'Increases Cenarion Circle reputation gained from killing monsters by 25%.')
    "#,
    );
}

#[test]
fn forever_fix66_prayer_cast_and_buff_tooltips() {
    replay(
        r#"
        local prefix = 'Power infuses all party and raid members, increasing their '
        check(27681, prefix .. 'Spirit by 40 for 1 |4hour:hrs;.', 'Increases Spirit by 40.')
        check(27683, prefix .. 'Shadow resistance by 60 for 20 min.', 'Increases Shadow Resistance by 60.')
    "#,
    );
}

#[test]
fn forever_fix66_greater_might_shows_the_amount_of_its_row() {
    replay(
        r#"
        local cast = 'Gives all members of the raid or group that share the same class with the target the Greater Blessing of Might, increasing melee attack power by %d for 1 |4hour:hrs;.  Players may only have one Blessing on them per Paladin at any one time.'
        for spell, amount in pairs({[25782] = 112, [25916] = 133}) do
            check(spell, cast:format(amount), 'Increases melee attack power by ' .. amount .. '.')
        end
    "#,
    );
}
