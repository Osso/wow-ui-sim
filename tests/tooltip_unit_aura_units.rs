//! `GameTooltip:SetUnitBuff` and `SetUnitDebuff` show the aura of the given unit on each client.

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{AuraIcon, AuraInfo};

fn aura(id: i32, name: &str, is_helpful: bool, from_player: bool) -> AuraInfo {
    AuraInfo {
        name: name.into(),
        spell_id: 19750,
        icon: AuraIcon::FileId(135987),
        duration: 30.0,
        expiration_time: 30.0,
        applications: 1,
        source_unit: if from_player { "player" } else { "target" }.into(),
        is_helpful,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: from_player,
        dispel_type: None,
        aura_instance_id: id,
    }
}

fn env() -> WowLuaEnv {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec("A_Admin.SetTarget('Aura Target', 80, 1, true)")
        .unwrap();
    let mut removable = aura(93004, "Target Own Debuff", false, true);
    removable.is_raid = true;
    {
        let mut state = env.state().borrow_mut();
        state.player.buffs = vec![
            aura(91001, "Player Buff", true, true),
            aura(91002, "Player Debuff", false, false),
        ];
        state.target_auras = vec![
            aura(93001, "Target Buff", true, false),
            aura(93002, "Target Own Buff", true, true),
            aura(93003, "Target Debuff", false, false),
            removable,
        ];
    }
    env
}

/// The first line after `GameTooltip:METHOD(ARGUMENTS)`, or `none` without a line.
fn title(env: &WowLuaEnv, call: &str) -> String {
    env.eval(&format!(
        "GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE'); GameTooltip:ClearLines(); \
         GameTooltip:{call}; \
         return GameTooltip:NumLines() > 0 and GameTooltipTextLeft1:GetText() or 'none'"
    ))
    .unwrap()
}

fn assert_titles(cases: &[(&str, &str)]) {
    let env = env();
    for (call, expected) in cases {
        assert_eq!(title(&env, call), *expected, "{call}");
    }
}

#[test]
fn the_index_selects_among_the_auras_of_the_unit() {
    assert_titles(&[
        ("SetUnitBuff('player', 1)", "Player Buff"),
        ("SetUnitDebuff('player', 1)", "Player Debuff"),
        ("SetUnitBuff('target', 1)", "Target Buff"),
        ("SetUnitBuff('target', 2)", "Target Own Buff"),
        ("SetUnitDebuff('target', 1)", "Target Debuff"),
        ("SetUnitDebuff('target', 2)", "Target Own Debuff"),
        ("SetUnitDebuff('target', 3)", "none"),
    ]);
}

#[test]
fn the_filter_restricts_the_auras_before_the_index() {
    assert_titles(&[
        (
            "SetUnitBuff('target', 1, 'HELPFUL|PLAYER')",
            "Target Own Buff",
        ),
        (
            "SetUnitDebuff('target', 1, 'HARMFUL|PLAYER')",
            "Target Own Debuff",
        ),
        ("SetUnitDebuff('target', 2, 'HARMFUL|PLAYER')", "none"),
        (
            "SetUnitAura('target', 1, 'HARMFUL|PLAYER')",
            "Target Own Debuff",
        ),
        // The stock target frames of Mists and Wrath pass RAID alone.
        ("SetUnitDebuff('target', 1, 'RAID')", "Target Own Debuff"),
    ]);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_instance_id_selects_among_the_auras_of_the_unit() {
    assert_titles(&[
        (
            "SetUnitBuffByAuraInstanceID('target', 93002)",
            "Target Own Buff",
        ),
        (
            "SetUnitDebuffByAuraInstanceID('target', 93003)",
            "Target Debuff",
        ),
        (
            "SetUnitAuraByAuraInstanceID('target', 93004)",
            "Target Own Debuff",
        ),
        (
            "SetUnitDebuffByAuraInstanceID('player', 91002)",
            "Player Debuff",
        ),
        ("SetUnitDebuffByAuraInstanceID('target', 91002)", "none"),
        ("SetUnitBuffByAuraInstanceID('target', 93003)", "none"),
    ]);
}
