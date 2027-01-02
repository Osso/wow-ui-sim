//! `UnitAttackSpeed` gives the delay of the weapons of the player.
#![cfg(feature = "retail-12-0-5")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::EquippedItem;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create attack speed environment");
    env.exec(
        r#"
        function AssertAttackSpeed(unit, main, offhand, restricted)
            local function check(...)
                assert(select('#', ...) == 2, 'two results')
                local gotMain, gotOffhand = ...
                assert(issecretvalue(gotMain) == restricted, 'main secrecy')
                assert(secretunwrap(gotMain) == main, 'main value')
                if offhand == nil then
                    assert(gotOffhand == nil and not issecretvalue(gotOffhand), 'plain nil off-hand')
                else
                    assert(issecretvalue(gotOffhand) == restricted, 'off-hand secrecy')
                    assert(secretunwrap(gotOffhand) == offhand, 'off-hand value')
                end
            end
            check(UnitAttackSpeed(unit))
        end
        "#,
    )
    .expect("install assertion");
    env
}

/// A one-hand mace with a delay of 2.6 seconds.
const MACE: u32 = 2848;

fn equip_maces(env: &WowLuaEnv, slots: &[i32]) {
    let mut state = env.state().borrow_mut();
    state.player.stats.haste_rating = 0;
    state.player.equipped_items.clear();
    for &slot in slots {
        let mace = EquippedItem::new(MACE);
        state.player.equipped_items.insert(slot, mace);
    }
}

#[test]
fn the_player_has_the_delay_of_each_weapon() {
    let env = env();
    equip_maces(&env, &[16, 17]);
    env.exec("AssertAttackSpeed('player', 2.6, 2.6, false)")
        .expect("two maces");
    equip_maces(&env, &[17]);
    env.exec("AssertAttackSpeed('player', 2, 2.6, false)")
        .expect("no weapon in the main hand");
}

#[test]
fn haste_shortens_the_time_between_two_hits() {
    let env = env();
    equip_maces(&env, &[16]);
    env.state().borrow_mut().player.stats.haste_rating = 500;
    env.exec(
        r#"
        local haste = secretunwrap(GetHaste())
        assert(haste > 0, "the rating gives haste")
        local speed = UnitAttackSpeed("player")
        assert(math.abs(speed - 2.6 / (1 + haste / 100)) < 0.0001, tostring(speed))
        "#,
    )
    .expect("haste");
}

#[test]
fn missing_offhand_is_a_plain_nil_second_result() {
    let env = env();
    equip_maces(&env, &[16]);
    env.exec("AssertAttackSpeed('player', 2.6, nil, false)")
        .expect("no off-hand");
    env.state().borrow_mut().unit_stats_restricted = true;
    env.exec("AssertAttackSpeed('player', 2.6, nil, true)")
        .expect("restricted main, plain nil off-hand");
}

#[test]
fn other_units_do_not_read_player_inputs() {
    let env = env();
    equip_maces(&env, &[16, 17]);
    env.exec("AssertAttackSpeed('party1', 0, nil, false)")
        .expect("no party member without a group");
    env.state().borrow_mut().party_group_active = true;
    env.exec(
        r#"
        AssertAttackSpeed('party1', 2, nil, false)
        assert(not UnitExists('missing-unit'), 'fixture unit must be unknown')
        AssertAttackSpeed('missing-unit', 0, nil, false)
        "#,
    )
    .expect("party synthetic speed and unknown-unit zero");
}

#[test]
fn restriction_toggle_and_tainted_callers_keep_values_private() {
    let env = env();
    equip_maces(&env, &[16, 17]);
    for restricted in [false, true, false] {
        env.state().borrow_mut().unit_stats_restricted = restricted;
        env.exec(&format!(
            "AssertAttackSpeed('player', 2.6, 2.6, {restricted})"
        ))
        .expect("toggle preserves values");
    }
    env.state().borrow_mut().unit_stats_restricted = true;
    env.exec(
        r#"
        local function probe()
            local function check(...)
                assert(select('#', ...) == 2)
                for index = 1, 2 do
                    local value = select(index, ...)
                    assert(issecretvalue(value) and not canaccessvalue(value))
                    assert(not pcall(secretunwrap, value))
                    assert(not pcall(function() return value + 1 end))
                end
            end
            check(UnitAttackSpeed('player'))
            assert(debug.getstacktaint() == 'AttackSpeedProbe')
        end
        debug.setobjecttaint(probe, 'AttackSpeedProbe')
        assert(securecall(pcall, probe))
        assert(debug.getstacktaint() == nil)
        AssertAttackSpeed('player', 2.6, 2.6, true)
        "#,
    )
    .expect("opaque to tainted callers");
}
