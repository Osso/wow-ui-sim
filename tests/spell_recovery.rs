//! Cooldowns, charges, the cast queue and the costs of the client tables.
//! See `docs/specs/spell-recovery.md`.

#[cfg(not(feature = "client-wrath"))]
use wow_ui_sim::c_api::charge_state::SpellChargeState;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

const HELPERS: &str = r#"
    failed = 0
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("UNIT_SPELLCAST_FAILED")
    watcher:SetScript("OnEvent", function() failed = failed + 1 end)
    function cooldownOf(spell)
        local info = C_Spell.GetSpellCooldown(spell)
        return info.startTime, info.duration
    end
    function near(value, expected)
        assert(math.abs(value - expected) < 0.001, value .. " is not " .. expected)
    end
    A_Admin.SetManualClock(1000)
"#;

/// 20 percent haste at the start level.
const HASTE_RATING: i32 = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => 212,
    ClientProfile::WowForever => 200,
    _ => 3400,
};

/// A caster with enough mana.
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
    let env = caster(HASTE_RATING);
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

/// Fireball at a base mana of 20000 and of 30000. Era, Anniversary and Forever have a flat cost.
fn fireball_costs() -> (i32, i32) {
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (200, 300)
    } else if cfg!(feature = "client-mists") {
        (800, 1200)
    } else if cfg!(feature = "client-wrath") {
        (1600, 2400)
    } else {
        (30, 30)
    }
}

/// Fireball. VERIFIED on Retail, Mists and Forever (clean room answer 323): the percentage is of the
/// base mana.
#[test]
fn a_cost_in_percent_is_a_part_of_the_base_mana() {
    let (of_20000, of_30000) = fireball_costs();
    run(
        &caster(0),
        &format!(
            r#"
            local function cost() return C_Spell.GetSpellPowerCost(133)[1].cost end
            local ofTheClass = cost()
            A_Admin.SetBaseMana(20000)
            assert(cost() == {of_20000}, cost())
            A_Admin.SetPlayerPower({of_20000} - 1, 50000, 0)
            assert(cost() == {of_20000}, "the maximum does not change the cost")
            assert(select(2, C_Spell.IsSpellUsable(133)) == true)
            A_Admin.SetPlayerPower({of_20000}, 50000, 0)
            assert(select(2, C_Spell.IsSpellUsable(133)) == false)
            A_Admin.SetBaseMana(30000)
            assert(cost() == {of_30000}, cost())
            assert(not pcall(A_Admin.SetBaseMana, -1))
            A_Admin.SetPlayerPower(100000, 100000, 0)
            A_Admin.SetBaseMana()
            assert(cost() == ofTheClass, cost())
            "#
        ),
    );
}

/// The scenario of the app gives its level 90 character full mana. A warrior has no base mana, so
/// his unused mana pool does not change.
#[cfg(feature = "client-retail")]
#[test]
fn the_shipped_character_has_his_base_mana() {
    let env = WowLuaEnv::new().expect("create env");
    env.state().borrow_mut().populate_shipped_scenario();
    {
        let sim = env.state().borrow();
        assert_eq!((sim.player.power, sim.player.power_max), (250_000, 250_000));
    }

    let env = WowLuaEnv::new().expect("create env");
    let mana_before = (
        env.state().borrow().player.power,
        env.state().borrow().player.power_max,
    );
    run(&env, "A_Admin.SetPlayerClass(1)");
    env.state().borrow_mut().populate_shipped_scenario();
    let sim = env.state().borrow();
    let mana = &sim.player.secondary_powers[&0];
    assert_eq!((mana.current, mana.max), mana_before);
    assert_eq!((sim.player.power_type, sim.player.power_max), (1, 100));
}

/// VERIFIED on Retail and Forever (clean room answer 326, C): the list has no health cost.
/// Heart Strike costs a rune, gives runic power and costs health with an aura.
#[test]
fn the_costs_of_a_spell_leave_out_health_on_the_clients_of_retail() {
    let shared = cfg!(modern_retail_api);
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        run(
            &caster(0),
            r#"
            local costs = C_Spell.GetSpellPowerCost(206930)
            assert(#costs == 2 and costs[1].type == 5 and costs[2].type == 6)
            "#,
        );
    }
    // Life Tap has a health cost only.
    let life_tap = format!(
        r#"
        local costs = C_Spell.GetSpellPowerCost(1454)
        if {shared} then
            assert(costs == nil)
        else
            assert(#costs == 1 and costs[1].type == -2)
        end
        "#
    );
    run(&caster(0), &life_tap);
}

/// Word of Mass Recall (OLD) is a spell of each client. It has no row in the cooldown tables, which
/// have each spell with a cooldown.
#[test]
fn a_spell_without_a_cooldown_row_has_no_global_cooldown() {
    assert_eq!(wow_ui_sim::spell_recovery::global_cooldown_ms(3), None);
    assert_eq!(
        wow_ui_sim::spell_recovery::global_cooldown_ms(642),
        Some(1500)
    );
}

/// VERIFIED on Retail and Mists (clean room answer 299): these queries ask whether the client has
/// the spell, not whether the player knows it. Fireball (133) is a mage spell.
#[test]
fn a_spell_that_the_player_does_not_know_has_a_cooldown_and_a_usability() {
    run(
        &caster(0),
        r#"
        local function expect(usable, short, duration)
            local u, s = C_Spell.IsSpellUsable(133)
            assert(u == usable and s == short, tostring(u) .. ", " .. tostring(s))
            local info = C_Spell.GetSpellCooldown(133)
            near(info.duration, duration)
            assert(info.isEnabled and info.modRate == 1 and info.isActive == (duration > 0))
        end
        expect(true, false, 0)
        A_Admin.SetPlayerPower(0, 100000, 0)
        expect(false, true, 0)
        A_Admin.SetGCD(1.5)
        expect(false, true, 1.5)
        A_Admin.SetPlayerPower(100000, 100000, 0)
        expect(true, false, 1.5)
        -- Word of Mass Recall (OLD) does not wait for the global cooldown.
        assert(C_Spell.GetSpellCooldown(3).duration == 0)
        -- A spell that the client does not have.
        assert(select('#', C_Spell.GetSpellCooldown(999999999)) == 0)
        local usable, short = C_Spell.IsSpellUsable(999999999)
        assert(usable == false and short == false)
    "#,
    );
}

#[cfg(spell_display_api)]
#[test]
fn a_spell_that_the_player_does_not_know_has_a_cooldown_duration() {
    run(
        &caster(0),
        r#"
        local function total(spell)
            return C_Spell.GetSpellCooldownDuration(spell):GetTotalDuration()
        end
        assert(total(133) == 0, "an empty object, not nil")
        A_Admin.SetGCD(1.5)
        near(total(133), 1.5)
        assert(total(3) == 0)
        assert(select('#', C_Spell.GetSpellCooldownDuration(999999999)) == 0)
        -- No charges, and no such spell.
        assert(select('#', C_Spell.GetSpellChargeDuration(133)) == 0)
        assert(select('#', C_Spell.GetSpellChargeDuration(999999999)) == 0)
    "#,
    );
}

/// The function exists since 4.3.0.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_base_cooldown_has_no_haste() {
    let env = caster(HASTE_RATING);
    run(
        &env,
        r#"
        local cooldown, global = GetSpellBaseCooldown(642)
        assert(cooldown == 300000 and global == 1500, tostring(cooldown))
        assert(select('#', GetSpellBaseCooldown(999999999)) == 0)
        -- Portal: Stormwind.
        cooldown, global = GetSpellBaseCooldown(10059)
        assert(cooldown == 60000 and global == 1500, tostring(cooldown))
        -- Word of Mass Recall (OLD) exists without a cooldown.
        cooldown, global = GetSpellBaseCooldown(3)
        assert(cooldown == 0 and global == 0, tostring(cooldown))
    "#,
    );
}

/// Healing Potion has the category cooldown, and Word of Mass Recall (OLD) has none. These
/// clients do not have Ebon Might.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn the_base_cooldown_is_that_of_the_spells_of_the_client() {
    let potion = if cfg!(feature = "client-mists") {
        60_000
    } else {
        10_000
    };
    run(
        &caster(0),
        &format!(
            r#"
            local function values(spell) return ("%d,%d"):format(GetSpellBaseCooldown(spell)) end
            assert(values(439) == "{potion},0", values(439))
            assert(values(3) == "0,0", values(3))
            assert(select('#', GetSpellBaseCooldown(395296)) == 0)
        "#
        ),
    );
}

/// A spell with two charges on action 17, and the recovery of one charge in seconds: Crusader
/// Strike, or Conflagrate on Mists.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
const TWO_CHARGES: (u32, f64) = if cfg!(feature = "client-mists") {
    (17962, 12.0)
} else {
    (35395, 6.0)
};

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
const CHARGE_HELPERS: &str = r#"
    updates = 0
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("SPELL_UPDATE_CHARGES")
    watcher:SetScript("OnEvent", function()
        updates = updates + 1
        seen = C_Spell.GetSpellCharges(SPELL).currentCharges
    end)
    function expectCharges(count, start)
        for _, info in ipairs({C_Spell.GetSpellCharges(SPELL), C_ActionBar.GetActionCharges(17)}) do
            assert(info.currentCharges == count and info.maxCharges == 2, info.currentCharges)
            near(info.cooldownStartTime, start)
            near(info.cooldownDuration, SECONDS)
            assert(info.chargeModRate == 1 and info.isActive == (count < 2))
        end
        assert(C_ActionBar.GetActionDisplayCount(17) == tostring(count))
        if C_Spell.GetSpellDisplayCount then
            assert(C_Spell.GetSpellDisplayCount(SPELL) == tostring(count))
        end
    end
"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
fn caster_with_two_charges() -> WowLuaEnv {
    let env = caster(0);
    let (spell, seconds) = TWO_CHARGES;
    env.state().borrow_mut().action_bars.insert(17, spell);
    run(&env, &format!("SPELL, SECONDS = {spell}, {seconds}"));
    run(&env, "A_Admin.LearnSpell(SPELL)");
    run(&env, CHARGE_HELPERS);
    env
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn casts_spend_the_displayed_charges_until_the_cast_is_refused() {
    let env = caster_with_two_charges();
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        expectCharges(2, 0)
        CastSpellByID(SPELL)
        expectCharges(1, 1000)
        assert(updates == 1 and seen == 1, "the event follows the new count")
        A_Admin.AdvanceTime(2)
        CastSpellByID(SPELL)
        expectCharges(0, 1000)
        assert(updates == 2 and seen == 0)
        local start, duration = cooldownOf(SPELL)
        near(start, 1000)
        near(duration, SECONDS)
        A_Admin.AdvanceTime(2)
        CastSpellByID(SPELL)
        assert(failed == 1 and updates == 2, "no charge is left")
        expectCharges(0, 1000)
    "#,
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn charges_come_back_one_after_the_other_with_an_event() {
    let env = caster_with_two_charges();
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        CastSpellByID(SPELL)
        A_Admin.AdvanceTime(2)
        CastSpellByID(SPELL)
        updates = 0
        A_Admin.AdvanceTime(SECONDS - 1.9)
        expectCharges(1, 1000 + SECONDS)
    "#,
    );
    tick_casting(&env);
    tick_casting(&env);
    run(
        &env,
        r#"
        assert(updates == 1 and seen == 1, "one event for one charge")
        A_Admin.AdvanceTime(SECONDS)
        expectCharges(2, 0)
    "#,
    );
    tick_casting(&env);
    run(&env, "assert(updates == 2 and seen == 2)");
}

/// Judgment. The button of a spell with a maximum of 1 has no number.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_single_charge_is_spent_without_a_number_on_the_button() {
    let env = caster(0);
    env.state().borrow_mut().action_bars.insert(17, 275779);
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        CastSpellByID(275779)
        local info = C_Spell.GetSpellCharges(275779)
        assert(info.currentCharges == 0 and info.maxCharges == 1)
        near(info.cooldownStartTime, 1000)
        assert(info.isActive == false, "active needs a maximum of more than 1")
        assert(C_ActionBar.GetActionDisplayCount(17) == "")
        assert(C_Spell.GetSpellDisplayCount(275779) == "")
    "#,
    );
}

/// Conflagrate and its Fire and Brimstone form have the same charge category.
#[cfg(feature = "client-mists")]
#[test]
fn the_spells_of_a_charge_category_share_the_charges() {
    let env = caster(0);
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        A_Admin.LearnSpell(17962)
        CastSpellByID(17962)
        assert(C_Spell.GetSpellCharges(108685).currentCharges == 1)
        local current, maximum, start, duration, rate = GetSpellCharges(108685)
        assert(current == 1 and maximum == 2 and rate == 1)
        near(start, 1000)
        near(duration, 12)
    "#,
    );
}

/// No table gives Divine Shield charges.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_spell_without_a_charge_category_has_no_charges() {
    let env = caster(0);
    run(
        &env,
        r#"
        local updates = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("SPELL_UPDATE_CHARGES")
        watcher:SetScript("OnEvent", function() updates = updates + 1 end)
        assert(select('#', C_Spell.GetSpellCharges(642)) == 0, "no value, not nil")
        CastSpellByID(642)
        assert(C_Spell.GetSpellCharges(642) == nil and updates == 0)
    "#,
    );
}

/// Retail, Mists and Forever give this table for an action without a charge category.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_action_without_a_charge_category_has_a_table_of_zeros() {
    let env = caster(0);
    env.state().borrow_mut().action_bars.insert(17, 642);
    run(
        &env,
        r#"
        assert(select('#', C_ActionBar.GetActionCharges(17)) == 1)
        local info = C_ActionBar.GetActionCharges(17)
        assert(info.currentCharges == 0 and info.maxCharges == 0)
        assert(info.cooldownStartTime == 0 and info.cooldownDuration == 0)
        assert(info.chargeModRate == 1 and info.isActive == false)
    "#,
    );
}

/// Each slot of the bars gives one table. VERIFIED on Retail (clean room answer 159).
#[cfg(not(feature = "client-wrath"))]
#[test]
fn action_charges_have_a_table_for_each_slot_and_no_value_outside_the_bars() {
    let last = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        408
    } else {
        228
    };
    let env = caster(0);
    run(&env, &format!("LAST = {last}"));
    {
        let mut sim = env.state().borrow_mut();
        sim.action_bars.remove(&last);
        sim.action_bars.remove(&1);
    }
    run(
        &env,
        r#"
        for _, slot in ipairs({1, LAST}) do
            assert(select('#', C_ActionBar.GetActionCharges(slot)) == 1)
            local info = C_ActionBar.GetActionCharges(slot)
            assert(info.maxCharges == 0 and info.currentCharges == 0)
            assert(info.chargeModRate == 1 and info.isActive == false)
        end
        assert(select('#', C_ActionBar.GetActionCharges(0)) == 0)
        assert(select('#', C_ActionBar.GetActionCharges(LAST + 1)) == 0)
    "#,
    );
}

/// The ID and the name of a spell that a macro can name.
#[cfg(not(feature = "client-wrath"))]
fn known_spell(env: &WowLuaEnv) -> (u32, String) {
    if cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        // The highest known rank; Mists has no ranks and does not know the spell at the start.
        let spell = if cfg!(feature = "client-mists") {
            19750
        } else {
            19943
        };
        run(env, &format!("A_Admin.LearnSpell({spell})"));
        return (spell, "Flash of Light".into());
    }
    env.eval(
        r#"
        local info = C_SpellBook.GetSpellBookItemInfo(1, Enum.SpellBookSpellBank.Player)
        return info.spellID, C_Spell.GetSpellName(info.spellID)
    "#,
    )
    .expect("the first spell of the book")
}

#[cfg(not(feature = "client-wrath"))]
fn give_charges(env: &WowLuaEnv, spell: u32, charges: u32) {
    let charge = SpellChargeState {
        current_charges: charges,
        max_charges: charges,
        recharge_start: 0.0,
        recharge_duration: 10.0,
        charge_mod_rate: 1.0,
    };
    env.state().borrow_mut().spell_charges.insert(spell, charge);
}

#[cfg(not(feature = "client-wrath"))]
fn place_macros(env: &WowLuaEnv, first_slot: u32, bodies: &[&str]) {
    let mut sim = env.state().borrow_mut();
    sim.macros = bodies
        .iter()
        .map(|&body| wow_ui_sim::lua_api::state::MacroInfo {
            name: "Placed".into(),
            icon: "134400".into(),
            body: body.into(),
            ..Default::default()
        })
        .collect();
    for id in 1..=bodies.len() as u32 {
        sim.action_macros.insert(first_slot + id - 1, id);
    }
}

/// Slots 201 to 204: an item and a macro with 3 charges, a macro with 2, a macro without a spell.
/// Hearthstone casts spell 8690. The item of a macro comes before its spell.
#[cfg(not(feature = "client-wrath"))]
fn caster_with_item_and_macro_actions() -> WowLuaEnv {
    use wow_ui_sim::lua_api::state::CollectionAction;

    const HEARTHSTONE: u32 = 6948;
    let env = caster(0);
    let (spell, name) = known_spell(&env);
    give_charges(&env, 8690, 3);
    give_charges(&env, spell, 2);
    {
        let mut sim = env.state().borrow_mut();
        for slot in 201..=204 {
            sim.action_bars.remove(&slot);
        }
        sim.action_collections
            .insert(201, CollectionAction::Item(HEARTHSTONE));
    }
    let cast = format!("/cast {name}");
    place_macros(&env, 202, &["/use Hearthstone", &cast, "/dance"]);
    env
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn action_charges_of_items_and_macros_use_their_spell() {
    let env = caster_with_item_and_macro_actions();
    run(
        &env,
        r#"
        for slot, maximum in pairs({[201] = 3, [202] = 3, [203] = 2, [204] = 0}) do
            local info = C_ActionBar.GetActionCharges(slot)
            assert(info.maxCharges == maximum, slot .. ": " .. info.maxCharges)
        end
    "#,
    );
}

/// The macro slot has the charges of the spell that its macro casts, before and after a use.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn a_macro_slot_has_the_charges_of_its_spell() {
    let env = caster_with_two_charges();
    let name: String = env
        .eval("A_Admin.LearnSpell(SPELL); return C_Spell.GetSpellName(SPELL)")
        .expect("the spell of the macro");
    place_macros(&env, 202, &[&format!("/cast {name}")]);
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        local function expectMacroCharges(count, start)
            local info = C_ActionBar.GetActionCharges(202)
            assert(info.currentCharges == count and info.maxCharges == 2, info.currentCharges)
            near(info.cooldownStartTime, start)
            near(info.cooldownDuration, SECONDS)
        end
        expectMacroCharges(2, 0)
        UseAction(202)
        expectMacroCharges(1, 1000)
    "#,
    );
}

/// A spell with all charges gives a zero duration object, an action without charges gives nil.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn action_charge_durations_of_items_and_macros_use_their_spell() {
    let env = caster_with_item_and_macro_actions();
    run(
        &env,
        r#"
        for slot = 201, 203 do
            assert(C_ActionBar.GetActionChargeDuration(slot) ~= nil, slot)
        end
        assert(C_ActionBar.GetActionChargeDuration(204) == nil)
    "#,
    );
}

/// The book query gives no value, as `C_Spell.GetSpellCharges`.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_book_spell_without_a_charge_category_gives_no_value() {
    let env = caster(0);
    run(
        &env,
        r#"
        local book = Enum.SpellBookSpellBank.Player
        local spell = C_SpellBook.GetSpellBookItemInfo(5, book).spellID
        assert(spell and C_Spell.GetSpellCharges(spell) == nil, "control: no charges")
        assert(select('#', C_SpellBook.GetSpellBookItemCharges(5, book)) == 0)
        assert(select('#', C_SpellBook.GetSpellBookItemCharges(0, book)) == 0, "slot 0")
        assert(select('#', C_SpellBook.GetSpellBookItemCharges(99999, book)) == 0, "past the end")
    "#,
    );
}

/// The host gives Divine Shield charges. The cast and the time change them.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_cast_spends_a_supplied_charge() {
    let env = caster(0);
    env.state().borrow_mut().spell_charges.insert(
        642,
        SpellChargeState {
            current_charges: 2,
            max_charges: 3,
            recharge_start: 990.0,
            recharge_duration: 20.0,
            charge_mod_rate: 1.0,
        },
    );
    run(
        &env,
        r#"
        CastSpellByID(642)
        local info = C_Spell.GetSpellCharges(642)
        assert(info.currentCharges == 1 and info.maxCharges == 3)
        near(info.cooldownStartTime, 990)
        A_Admin.AdvanceTime(15)
        info = C_Spell.GetSpellCharges(642)
        assert(info.currentCharges == 2)
        near(info.cooldownStartTime, 1010)
    "#,
    );
}

/// The global of the Classic clients gives the fields of `C_Spell.GetSpellCharges`.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn the_global_query_reads_the_same_charges() {
    let env = caster(0);
    run(&env, "assert(select('#', GetSpellCharges(642)) == 0)");
    env.state().borrow_mut().spell_charges.insert(
        642,
        SpellChargeState {
            current_charges: 2,
            max_charges: 3,
            recharge_start: 990.0,
            recharge_duration: 20.0,
            charge_mod_rate: 1.0,
        },
    );
    run(
        &env,
        r#"
        CastSpellByID(642)
        local current, maximum, start, duration, rate = GetSpellCharges(642)
        assert(current == 1 and maximum == 3 and rate == 1)
        near(start, 990)
        near(duration, 20)
    "#,
    );
}

/// VERIFIED native: the global takes one recovery from an end time of 0 in unsigned milliseconds.
#[cfg(feature = "client-mists")]
#[test]
fn the_mists_global_wraps_the_start_of_a_full_spell() {
    let env = caster(0);
    env.state().borrow_mut().spell_charges.insert(
        642,
        SpellChargeState {
            current_charges: 1,
            max_charges: 1,
            recharge_start: 0.0,
            recharge_duration: 30.0,
            charge_mod_rate: 1.0,
        },
    );
    run(
        &env,
        r#"
        assert(select('#', GetSpellCharges(642)) == 5, "no Boolean")
        near(select(3, GetSpellCharges(642)), 4294937.296)
        local info = C_Spell.GetSpellCharges(642)
        assert(info.cooldownStartTime == 0 and info.cooldownDuration == 30)
        assert(info.isActive == false)
    "#,
    );
}

/// `heard` holds the cooldown events, `payload` the arguments of the last `SPELL_UPDATE_COOLDOWN`.
const EVENT_HELPERS: &str = r#"
    heard = {}
    local watcher = CreateFrame("Frame")
    for _, event in ipairs({
        "ACTIONBAR_UPDATE_COOLDOWN", "SPELL_UPDATE_CHARGES", "SPELL_UPDATE_COOLDOWN",
    }) do
        watcher:RegisterEvent(event)
    end
    watcher:SetScript("OnEvent", function(_, event, ...)
        heard[#heard + 1] = event
        if event == "SPELL_UPDATE_COOLDOWN" then
            payload = {n = select('#', ...), ...}
        end
    end)
    function expectEvents(...)
        local expected = table.concat({...}, ",")
        local actual = table.concat(heard, ",")
        assert(actual == expected, actual)
        heard = {}
    end
"#;

/// Divine Shield starts its cooldown and the global cooldown.
#[test]
fn a_cast_without_charges_sends_one_action_bar_event() {
    let env = caster(0);
    run(&env, EVENT_HELPERS);
    run(
        &env,
        r#"
        CastSpellByID(642)
        expectEvents("ACTIONBAR_UPDATE_COOLDOWN", "SPELL_UPDATE_COOLDOWN")
        A_Admin.AdvanceTime(400)
    "#,
    );
    tick_casting(&env);
    run(&env, "expectEvents()");
}

/// Flash of Light has a cast time and only the global cooldown.
#[test]
fn a_timed_cast_sends_the_cooldown_events_at_its_start_only() {
    let env = caster(0);
    run(&env, EVENT_HELPERS);
    run(
        &env,
        r#"
        CastSpellByID(19750)
        expectEvents("ACTIONBAR_UPDATE_COOLDOWN", "SPELL_UPDATE_COOLDOWN")
        A_Admin.AdvanceTime(10)
    "#,
    );
    tick_casting(&env);
    assert_eq!(casting_spell(&env), None);
    run(&env, "expectEvents()");
}

/// The fifth value is only in the documentation of the Retail clients and Forever.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_cooldown_event_names_the_spell_and_its_categories() {
    let env = caster(0);
    run(&env, EVENT_HELPERS);
    let count = if cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        4
    } else {
        5
    };
    let category = if cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )) {
        37
    } else {
        0
    };
    run(
        &env,
        &format!(
            r#"
            CastSpellByID(642)
            assert(payload.n == {count}, payload.n)
            assert(payload[1] == 642 and payload[2] == nil and payload[5] == nil)
            assert(payload[3] == {category} and payload[4] == 133)
            "#
        ),
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn charge_events_are_in_the_order_of_the_client() {
    let env = caster_with_two_charges();
    run(&env, EVENT_HELPERS);
    run(
        &env,
        r#"
        TargetUnit("enemy1")
        CastSpellByID(SPELL)
        expectEvents("ACTIONBAR_UPDATE_COOLDOWN", "SPELL_UPDATE_CHARGES", "SPELL_UPDATE_COOLDOWN")
        assert(payload[1] == SPELL)
        A_Admin.AdvanceTime(2)
        CastSpellByID(SPELL)
        heard = {}
        A_Admin.AdvanceTime(3 * SECONDS)
    "#,
    );
    tick_casting(&env);
    run(
        &env,
        r#"
        expectEvents("ACTIONBAR_UPDATE_COOLDOWN", "SPELL_UPDATE_CHARGES", "SPELL_UPDATE_COOLDOWN")
        expectCharges(2, 0)
        for index = 1, payload.n do
            assert(payload[index] == nil, "a restored charge names no spell")
        end
        assert(payload.n >= 4)
    "#,
    );
}
