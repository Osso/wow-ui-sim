//! Forever 70707: fractional numeric tooltip arguments truncate toward zero.
//!
//! INFERRED pending native reply (tooltip-317): the established tooltip
//! index readers subtract one then truncate without an integral test
//! (`tooltip-buyback-item-index`, `tooltip-totem-*`); the legacy
//! `FromStack` integer readers reject fractional values instead. Original
//! consumers never pass fractions, so this pins the producer contract each
//! accessor below already exposes to Lua through `TooltipDataHandler`.
//!
//! Distinct inputs per getter reject a constant-result producer.
#![cfg(all(feature = "client-wowforever", feature = "optional-tests"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

#[test]
fn forever317_fractional_numeric_args_truncate_toward_zero() {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        local function first(data)
            assert(type(data) == 'table' and data.lines and data.lines[1],
                'expected a populated tooltip')
            return data.lines[1].leftText
        end
        local function via_accessor(setter, expected, label)
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            local ok, err = pcall(setter)
            assert(ok, label .. ' accessor must not error: ' .. tostring(err))
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(first(data) == expected,
                label .. ' accessor must publish ' .. expected)
            assert(GameTooltip:GetLeftLine(1):GetText() == expected,
                label .. ' accessor line must reach the frame')
        end

        -- GetBagItem: slots 1 and 2 hold distinct seeded items.
        assert(first(C_TooltipInfo.GetBagItem(0, 1)) == 'Hearthstone')
        assert(first(C_TooltipInfo.GetBagItem(0, 2)) == 'Refreshing Spring Water')
        assert(first(C_TooltipInfo.GetBagItem(0.9, 1.9)) == 'Hearthstone',
            'bag 0.9/slot 1.9 must truncate to bag 0 slot 1')
        assert(first(C_TooltipInfo.GetBagItem(0, 2.9)) == 'Refreshing Spring Water',
            'slot 2.9 must truncate to slot 2')
        via_accessor(function() GameTooltip:SetBagItem(0, 1.9) end,
            'Hearthstone', 'SetBagItem')

        -- GetSpellByID: fractional spell IDs select the truncated spell.
        assert(first(C_TooltipInfo.GetSpellByID(19750)) == 'Flash of Light')
        assert(first(C_TooltipInfo.GetSpellByID(6673)) == 'Battle Shout')
        assert(first(C_TooltipInfo.GetSpellByID(19750.9)) == 'Flash of Light',
            'spell 19750.9 must truncate to 19750')
        via_accessor(function() GameTooltip:SetSpellByID(6673.9) end,
            'Battle Shout', 'SetSpellByID')

        -- GetAction: slots 1 and 2 hold distinct spells.
        assert(first(C_TooltipInfo.GetAction(1)) == 'Flash of Light')
        assert(first(C_TooltipInfo.GetAction(2)) == "Avenger's Shield")
        assert(first(C_TooltipInfo.GetAction(1.9)) == 'Flash of Light',
            'action 1.9 must truncate to slot 1')
        via_accessor(function() GameTooltip:SetAction(2.9) end,
            "Avenger's Shield", 'SetAction')

        -- GetSpellBookItem: slots 1 and 2 hold distinct spells.
        assert(first(C_TooltipInfo.GetSpellBookItem(1, 0)) == 'Auto Attack')
        assert(first(C_TooltipInfo.GetSpellBookItem(2, 0)) == 'Hearthstone')
        assert(first(C_TooltipInfo.GetSpellBookItem(1.9, 0)) == 'Auto Attack',
            'spellbook 1.9 must truncate to slot 1')
        via_accessor(function() GameTooltip:SetSpellBookItem(2.9, 0) end,
            'Hearthstone', 'SetSpellBookItem')

        -- GetInventoryItem: slot 1 is populated in the forever fixture.
        local inv1 = C_TooltipInfo.GetInventoryItem('player', 1)
        assert(type(inv1) == 'table' and inv1.lines[1]
            and inv1.lines[1].leftText == first(C_TooltipInfo.GetInventoryItem('player', 1.9)),
            'inventory slot 1.9 must truncate to slot 1')
        via_accessor(function() GameTooltip:SetInventoryItem('player', 1.9) end,
            inv1.lines[1].leftText, 'SetInventoryItem')

        -- GetTalent: definition IDs map to distinct spells.
        assert(first(C_TooltipInfo.GetTalent(134816)) == 'Holy Power')
        assert(first(C_TooltipInfo.GetTalent(134817)) == 'Sanctified Light')
        assert(first(C_TooltipInfo.GetTalent(134816.9)) == 'Holy Power',
            'talent 134816.9 must truncate to 134816')
        via_accessor(function() GameTooltip:SetTalent(134817.9) end,
            'Sanctified Light', 'SetTalent')

        -- GetShapeshift: forms 1 and 2 are distinct.
        assert(first(C_TooltipInfo.GetShapeshift(1)) == 'Devotion Aura')
        assert(first(C_TooltipInfo.GetShapeshift(2)) == 'Retribution Aura')
        assert(first(C_TooltipInfo.GetShapeshift(1.9)) == 'Devotion Aura',
            'shapeshift 1.9 must truncate to form 1')
        via_accessor(function() GameTooltip:SetShapeshift(2.9) end,
            'Retribution Aura', 'SetShapeshift')

        -- GetUnitBuff index truncates.
        assert(first(C_TooltipInfo.GetUnitBuff('player', 1, 'HELPFUL'))
            == first(C_TooltipInfo.GetUnitBuff('player', 1.9, 'HELPFUL')),
            'buff index 1.9 must truncate to index 1')
        via_accessor(function() GameTooltip:SetUnitBuff('player', 1.9, 'HELPFUL') end,
            first(C_TooltipInfo.GetUnitBuff('player', 1, 'HELPFUL')), 'SetUnitBuff')
        "#,
    )
    .unwrap();
}
