//! Cooldowns, charges, the cast queue and the costs of the client tables.
//! See `docs/specs/spell-recovery.md`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

const HELPERS: &str = r#"
    failed = 0
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("UNIT_SPELLCAST_FAILED")
    watcher:SetScript("OnEvent", function() failed = failed + 1 end)
    function cooldownOf(spell)
        if C_Spell and C_Spell.GetSpellCooldown then
            local info = C_Spell.GetSpellCooldown(spell)
            return info.startTime, info.duration
        end
        return GetSpellCooldown(spell)
    end
    function near(value, expected)
        assert(math.abs(value - expected) < 0.001, value .. " is not " .. expected)
    end
    A_Admin.SetManualClock(1000)
"#;

/// A caster with enough mana. 170 haste rating is 1 percent.
fn caster(haste_rating: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    {
        let mut sim = env.state().borrow_mut();
        sim.player.stats.haste_rating = haste_rating;
        sim.player.power_type = 0;
        sim.player.power = 100_000;
        sim.player.power_max = 100_000;
    }
    run(&env, HELPERS);
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("spell script");
}

fn casting_spell(env: &WowLuaEnv) -> Option<u32> {
    let sim = env.state().borrow();
    sim.casting.as_ref().map(|cast| cast.spell_id)
}

/// Divine Shield starts a global cooldown of 1.5 seconds. Flash of Light waits for it.
#[test]
fn a_cast_shortly_before_the_end_of_the_global_cooldown_waits() {
    let env = caster(0);
    run(
        &env,
        r#"
        CastSpellByID(642)
        A_Admin.AdvanceTime(1)
        CastSpellByID(19750)
        assert(failed == 1, "500 ms are more than the queue window")
        A_Admin.AdvanceTime(0.2)
        CastSpellByID(19750)
        assert(failed == 1, "300 ms are inside the queue window")
    "#,
    );
    tick_casting(&env);
    assert_eq!(casting_spell(&env), None, "the global cooldown is not over");
    run(&env, "A_Admin.AdvanceTime(0.35)");
    tick_casting(&env);
    assert_eq!(casting_spell(&env), Some(19750));
}

/// The original `/cancelqueuedspell` command calls this function.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_queued_cast_can_be_cancelled() {
    let env = caster(0);
    run(
        &env,
        r#"
        CastSpellByID(642)
        A_Admin.AdvanceTime(1.2)
        CastSpellByID(19750)
        SpellCancelQueuedSpell()
        A_Admin.AdvanceTime(0.35)
    "#,
    );
    tick_casting(&env);
    assert_eq!(casting_spell(&env), None);
}

#[test]
fn haste_changes_the_global_cooldown_of_the_client() {
    let env = caster(3400);
    run(&env, "CastSpellByID(642)");
    let seconds = if cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        1.5
    } else {
        1.25
    };
    run(
        &env,
        &format!("near(select(2, cooldownOf(19750)), {seconds})"),
    );
}

/// The spell has the category of the global cooldown, but no time.
#[test]
fn a_spell_without_a_global_cooldown_time_waits_for_a_running_one() {
    let env = caster(0);
    let spell = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        51640
    } else if cfg!(feature = "client-wowforever") {
        12809
    } else {
        96
    };
    run(&env, "CastSpellByID(642)");
    run(&env, &format!("near(select(2, cooldownOf({spell})), 1.5)"));
}

/// Judgment has one charge of 11 seconds.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_recovery_of_a_single_charge_is_the_cooldown() {
    let env = caster(0);
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        CastSpellByID(275779)
        local start, duration = cooldownOf(275779)
        near(start, 1000)
        near(duration, 11)
        A_Admin.AdvanceTime(5)
        CastSpellByID(275779)
        assert(failed == 1, "no charge is left")
        A_Admin.AdvanceTime(6.1)
        assert(select(2, cooldownOf(275779)) == 0)
    "#,
    );
}

/// Crusader Strike has two charges of 6 seconds.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_spell_has_no_cooldown_until_all_charges_are_spent() {
    let env = caster(0);
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        CastSpellByID(35395)
        A_Admin.AdvanceTime(2)
        assert(select(2, cooldownOf(35395)) == 0, "one charge is left")
        CastSpellByID(35395)
        assert(failed == 0)
        local start, duration = cooldownOf(35395)
        near(start, 1000)
        near(duration, 6)
        A_Admin.AdvanceTime(2)
        CastSpellByID(35395)
        assert(failed == 1, "both charges are spent")
        A_Admin.AdvanceTime(2.1)
        assert(select(2, cooldownOf(35395)) == 0, "the first charge is back")
        CastSpellByID(35395)
        start, duration = cooldownOf(35395)
        near(start, 1006)
        near(duration, 6)
    "#,
    );
}

/// Heroic Strike costs 150 units of the table, or 300 on Mists.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn a_rage_cost_is_in_displayed_points() {
    let env = caster(0);
    let rage = if cfg!(feature = "client-mists") {
        30
    } else {
        15
    };
    run(
        &env,
        &format!(
            r#"
            local cost = C_Spell.GetSpellPowerCost(78)[1]
            assert(cost.type == 1 and cost.cost == {rage} and cost.minCost == {rage}, cost.cost)
            "#
        ),
    );
}

/// Heart Strike costs 10 percent of the maximum health with one aura, 3 percent with another.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_health_cost_is_a_percentage_of_the_maximum_health() {
    let env = caster(0);
    env.state().borrow_mut().player.health_max = 1000;
    run(
        &env,
        r#"
        local costs = {}
        for _, cost in ipairs(C_Spell.GetSpellPowerCost(206930)) do
            if cost.type == -2 then costs[#costs + 1] = cost.cost end
        end
        assert(#costs == 2 and costs[1] == 100 and costs[2] == 30, table.concat(costs, ","))
    "#,
    );
}

/// The function exists since 4.3.0.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_base_cooldown_has_no_haste() {
    let env = caster(3400);
    run(
        &env,
        r#"
        local cooldown, global = GetSpellBaseCooldown(642)
        assert(cooldown == 300000 and global == 1500, tostring(cooldown))
        assert(select('#', GetSpellBaseCooldown(999999999)) == 0)
    "#,
    );
}
