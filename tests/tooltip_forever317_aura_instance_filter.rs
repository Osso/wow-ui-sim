//! Forever 70707: aura-instance tooltip getters honor their filter argument.
//!
//! Original consumer: `BuffFrame.lua` `AuraButtonMixin` hover passes
//! `self:GetFilter()` ("HELPFUL"/"HARMFUL") to `SetUnitDebuffByAuraInstanceID`
//! for deadly debuffs (TOC-selected: `Blizzard_BuffFrame.toc` unconditioned
//! `BuffFrame.lua`; `Blizzard_SharedXMLGame.toc` unconditioned
//! `Tooltip\TooltipDataHandler.lua` mapping
//! `SetUnitDebuffByAuraInstanceID -> GetUnitDebuffByAuraInstanceID`).
//!
//! INFERRED pending native reply (tooltip-317): a mismatched filter must
//! not publish the other polarity's aura. Two distinct instances (one
//! helpful, one harmful) reject a constant or polarity-blind producer.
#![cfg(all(feature = "client-wowforever", feature = "optional-tests"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::state::AuraInfo;

fn aura(id: i32, name: &str, helpful: bool) -> AuraInfo {
    AuraInfo {
        name: name.into(),
        spell_id: 19750,
        icon: wow_ui_sim::lua_api::state::AuraIcon::FileId(135987),
        duration: 30.0,
        expiration_time: 30.0,
        applications: 1,
        source_unit: "player".into(),
        is_helpful: helpful,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: true,
        dispel_type: if helpful { None } else { Some("Magic".into()) },
        aura_instance_id: id,
    }
}

fn seeded_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    env.state().borrow_mut().player.buffs = vec![
        aura(91001, "Supplied Helpful Aura", true),
        aura(91002, "Supplied Harmful Aura", false),
    ];
    env
}

#[test]
fn forever317_aura_instance_tooltips_honor_polarity_filter() {
    let env = seeded_env();
    env.exec(
        r#"
        local function first(data)
            if type(data) ~= 'table' or not data.lines then return nil end
            return data.lines[1] and data.lines[1].leftText or nil
        end
        local function accessor(setter)
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:Hide()
            GameTooltip:ClearHandlerInfo()
            GameTooltip:ClearLines()
            local ok, err = pcall(setter)
            assert(ok, 'accessor must not error: ' .. tostring(err))
            return GameTooltip:GetPrimaryTooltipData()
        end

        -- Matching polarity publishes its own aura (direct getters).
        assert(first(C_TooltipInfo.GetUnitAuraByAuraInstanceID('player', 91001, 'HELPFUL'))
            == 'Supplied Helpful Aura', 'helpful instance + HELPFUL must publish')
        assert(first(C_TooltipInfo.GetUnitAuraByAuraInstanceID('player', 91002, 'HARMFUL'))
            == 'Supplied Harmful Aura', 'harmful instance + HARMFUL must publish')
        assert(first(C_TooltipInfo.GetUnitBuffByAuraInstanceID('player', 91001))
            == 'Supplied Helpful Aura', 'buff instance must publish')
        assert(first(C_TooltipInfo.GetUnitDebuffByAuraInstanceID('player', 91002))
            == 'Supplied Harmful Aura', 'debuff instance must publish')

        -- Mismatched polarity must not publish the other aura.
        assert(first(C_TooltipInfo.GetUnitAuraByAuraInstanceID('player', 91001, 'HARMFUL')) == nil,
            'helpful instance + HARMFUL must publish nothing')
        assert(first(C_TooltipInfo.GetUnitAuraByAuraInstanceID('player', 91002, 'HELPFUL')) == nil,
            'harmful instance + HELPFUL must publish nothing')
        assert(first(C_TooltipInfo.GetUnitBuffByAuraInstanceID('player', 91002)) == nil,
            'harmful instance via buff getter must publish nothing')
        assert(first(C_TooltipInfo.GetUnitDebuffByAuraInstanceID('player', 91001)) == nil,
            'helpful instance via debuff getter must publish nothing')

        -- No filter retains the polarity-blind lookup.
        assert(first(C_TooltipInfo.GetUnitAuraByAuraInstanceID('player', 91002))
            == 'Supplied Harmful Aura', 'harmful instance without filter must publish')

        -- Original BuffFrame-style accessors: deadly-debuff path passes
        -- HARMFUL; a helpful instance through it must stay empty, and the
        -- harmful instance must publish its own name on the frame.
        local miss = accessor(function()
            GameTooltip:SetUnitDebuffByAuraInstanceID('player', 91001, 'HARMFUL')
        end)
        assert(first(miss) == nil, 'debuff accessor with helpful instance must stay empty')
        local hit = accessor(function()
            GameTooltip:SetUnitDebuffByAuraInstanceID('player', 91002, 'HARMFUL')
        end)
        assert(first(hit) == 'Supplied Harmful Aura'
            and GameTooltip:GetLeftLine(1):GetText() == 'Supplied Harmful Aura',
            'debuff accessor with harmful instance must publish on the frame')
        local buff_miss = accessor(function()
            GameTooltip:SetUnitBuffByAuraInstanceID('player', 91002)
        end)
        assert(first(buff_miss) == nil, 'buff accessor with harmful instance must stay empty')
        "#,
    )
    .unwrap();
}
