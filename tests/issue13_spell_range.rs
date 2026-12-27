//! Issue 13 range behavior through the public Lua APIs. Wrath has no `C_Spell`.
#![cfg(not(feature = "client-wrath"))]
use wow_ui_sim::lua_api::WowLuaEnv;

/// Hammer of Justice (853) is known and its spell range events are read.
const EVENT_HELPERS: &str = r#"
    enable = C_Spell.EnableSpellRangeCheck
    range = A_Admin.SetSpellInRange
    local received = {}
    local watcher = CreateFrame('Frame')
    watcher:RegisterEvent('SPELL_RANGE_CHECK_UPDATE')
    watcher:SetScript('OnEvent', function(_, _, spell, inRange, checksRange)
        table.insert(received, table.concat({ spell, tostring(inRange), tostring(checksRange) }, ':'))
    end)
    -- The events since the last call, each as 'spell:isInRange:checksRange'.
    function expectEvents(expected)
        local actual = table.concat(received, ',')
        assert(actual == expected, "expected '" .. expected .. "', got '" .. actual .. "'")
        received = {}
    end
    A_Admin.LearnSpell(853)
"#;

/// Run `lua`, then one world update.
fn tick(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap();
    env.fire_on_update(0.01).unwrap();
}

fn event_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(EVENT_HELPERS).unwrap();
    env
}

#[test]
fn c_spell_range_valid_and_invalid_inputs() {
    let env = WowLuaEnv::new().unwrap();
    // A name finds a known spell.
    env.state().borrow_mut().known_spells.insert(100);
    env.exec(
        r#"
        -- A harmful spell cannot have the player (clean room answer 328, A2).
        assert(C_Spell.IsSpellInRange(100, 'player') == nil)
        assert(C_Spell.IsSpellInRange(99999999, 'player') == nil)
        assert(C_Spell.IsSpellInRange(100, 'nonexistent') == nil)
        assert(C_Spell.IsSpellInRange(100) == nil)
        A_Admin.SetTarget('Range target', 80, 1, true)
        assert(C_Spell.IsSpellInRange(100) == true)
        assert(C_Spell.IsSpellInRange('Charge', 'target') == true)
    "#,
    )
    .unwrap();
}

/// VERIFIED on Retail and Mists (clean room answer 299), INFERRED on the other clients: a spell that neither the player
/// nor the pet knows has no range answer, also with a valid unit.
#[test]
fn c_spell_range_needs_a_known_spell() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Each of these spells is harmful, so it has no range answer for the player.
        local function expect(spell, value)
            local result = C_Spell.IsSpellInRange(spell, 'target')
            assert(result == value, spell .. ": " .. tostring(result))
            assert(C_Spell.IsSpellInRange(spell, 'player') == nil, spell .. " player")
        end
        A_Admin.SetTarget('Range target', 80, 1, true)
        -- Fireball is a mage spell. The name of an unknown spell finds nothing.
        expect(133, nil)
        expect('Fireball', nil)
        A_Admin.LearnSpell(133)
        expect(133, true)
        expect('Fireball', true)
        -- A spell of the pet list.
        expect(17253, nil)
        A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
        A_Admin.SetPetSpells([=[[{"spellId": 17253, "name": "Bite", "icon": 132278}]]=])
        expect(17253, true)
    "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn the_replacement_of_a_book_spell_has_a_range() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetTarget('Range target', 80, 1, true)
        assert(C_Spell.IsSpellInRange(116, 'target') == nil)
        A_Admin.LearnSpell(19750)
        A_Admin.SetSpellBookOverrideObservation(19750, 116)
        assert(C_Spell.IsSpellInRange(116, 'target') == true)
    "#,
    )
    .unwrap();
}

/// Without a unit: VERIFIED on Retail, Mists, PTR and Forever (clean room answer 328, A); INFERRED on
/// Era and Anniversary, and for the event.
#[test]
fn the_self_cast_key_selects_the_unit_of_the_spell_query_and_event() {
    let env = WowLuaEnv::new().unwrap();
    tick(
        &env,
        r#"
        local query = C_Spell.IsSpellInRange
        A_Admin.SetPartySize(1)
        SetModifiedClick('SELFCAST', 'ALT')
        A_Admin.LearnSpell(19750)
        A_Admin.SetSpellInRange(19750, 'player', true)
        C_CVar.SetCVar('autoSelfCast', '1')
        TargetUnit('enemy1')
        assert(query(19750) == nil, 'the setting has no part')
        TargetUnit('party1')
        A_Admin.SetSpellInRange(19750, 'target', false)
        assert(query(19750) == false, 'the friendly target')
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('SPELL_RANGE_CHECK_UPDATE')
        watcher:SetScript('OnEvent', function(_, _, ...) lastEvent = { ... } end)
        C_Spell.EnableSpellRangeCheck(19750, true)
        A_Admin.SetAltKeyDown(true)
        assert(query(19750) == true, 'the key')
        assert(query(19750, 'target') == false, 'the named unit')
        "#,
    );
    env.exec("assert(lastEvent[1] == 19750 and lastEvent[2] == true and lastEvent[3] == true)")
        .unwrap();
}

/// The query, the event and the replacement of a spell use the check of the actions.
#[cfg(modern_retail_api)]
#[test]
fn the_spell_range_event_uses_the_replacement_and_the_target() {
    let env = event_env();
    tick(
        &env,
        r#"
        TargetUnit('enemy1')
        A_Admin.SetSpellInRange(853, 'player', true)
        C_Spell.EnableSpellRangeCheck(853, true)
        "#,
    );
    tick(
        &env,
        "expectEvents('853:false:false') A_Admin.SetSpellInRange(853, 'target', true)",
    );
    tick(&env, "expectEvents('853:true:true') TargetUnit('player')");
    tick(&env, "expectEvents('853:true:false') TargetUnit('enemy1')");
    tick(
        &env,
        r#"
        expectEvents('853:true:true')
        A_Admin.SetSpellInRange(133, 'target', false)
        A_Admin.SetSpellOverrideObservation(853, 0, true, 0, 133)
        assert(C_Spell.IsSpellInRange(853, 'target') == false)
        "#,
    );
    env.exec("expectEvents('853:false:true')").unwrap();
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 329, E), INFERRED on Era and
/// Anniversary: the next update makes the first check and always sends it, a second enable sends
/// nothing, and a lost check keeps the old range. INFERRED: an enable after the last disable is new.
#[test]
fn the_first_spell_check_sends_and_a_lost_check_keeps_the_old_range() {
    let env = event_env();
    tick(&env, "enable(853, true) expectEvents('')");
    tick(
        &env,
        "expectEvents('853:false:false') TargetUnit('enemy1') range(853, 'target', true)",
    );
    tick(&env, "expectEvents('853:true:true') enable(853, true)");
    tick(&env, "expectEvents('') ClearTarget()");
    tick(
        &env,
        "expectEvents('853:true:false') enable(853, false) enable(853, false)",
    );
    tick(&env, "expectEvents('') enable(853, true)");
    tick(&env, "expectEvents('853:false:false')");
    env.exec("expectEvents('')").unwrap();
}

/// VERIFIED on Retail, PTR, Forever and Mists: the registrations are counted, also below 0, and go
/// away at 0 (clean room answer 329, E). INFERRED on Era and Anniversary. The event for an entry that
/// `enable(false)` made: VERIFIED on Retail only (answer 328, C1).
#[test]
fn a_spell_range_registration_is_counted() {
    let env = event_env();
    tick(
        &env,
        "TargetUnit('enemy1') range(853, 'target', true) enable(853, true) enable(853, true)",
    );
    tick(
        &env,
        "expectEvents('853:true:true') enable(853, false) range(853, 'target', false)",
    );
    tick(
        &env,
        "expectEvents('853:false:true') enable(853, false) range(853, 'target', true)",
    );
    tick(&env, "expectEvents('') enable(853, false)");
    tick(
        &env,
        "expectEvents('853:true:true') range(853, 'target', false)",
    );
    tick(
        &env,
        "expectEvents('853:false:true') enable(853, true) range(853, 'target', true)",
    );
    env.exec("expectEvents('')").unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_reporter_buff_name_and_range() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local name = C_Spell.GetSpellName(10157)
        assert(name == 'Arcane Intellect', 'Forever rank name')
        assert(C_Spell.GetSpellInfo(10157).name == name, 'spell info name')
        A_Admin.LearnSpell(10157)
        assert(C_SpellBook.IsSpellKnown(10157), 'learned spell')
        A_Admin.SetTarget('Range target', 60, 1, true)
        assert(C_Spell.IsSpellInRange(name, 'target') == nil, 'a helpful spell and an enemy')
        assert(C_Spell.IsSpellInRange(name, 'player') == true, 'name range')
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_missing_spell_data_reports_generation_command() {
    if std::env::var_os("WOW_SIM_TEST_MISSING_FOREVER_SPELLS").is_some() {
        let error = match WowLuaEnv::new() {
            Ok(_) => panic!("missing Forever spell file must fail"),
            Err(error) => error.to_string(),
        };
        assert!(
            error.contains("wow-cli casc sync-forever-spells"),
            "{error}"
        );
        return;
    }
    let cache = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "issue13_spell_range::forever_missing_spell_data_reports_generation_command",
            "--exact",
            "--nocapture",
        ])
        .env("WOW_SIM_TEST_MISSING_FOREVER_SPELLS", "1")
        .env("XDG_CACHE_HOME", cache.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
