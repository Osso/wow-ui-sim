//! One usability rule for spells and action slots. See `docs/specs/spell-usability.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Hammer of Justice (853) costs mana on every client. Fireball (133) is a mage spell.
const HELPERS: &str = r#"
    A_Admin.SetManualClock(1000)
    A_Admin.SetPlayerPower(100000, 100000, 0)
    A_Admin.SetActionSlot(1, 853)
    A_Admin.SetActionSlot(2, 133)
    local function pair(usable, short, label, u, p)
        assert(u == usable and p == short, label .. ": " .. tostring(u) .. ", " .. tostring(p))
    end
    function expectSpell(spell, slot, usable, short)
        pair(usable, short, "spell query", C_Spell.IsSpellUsable(spell))
        pair(usable, short, "action query", C_ActionBar.IsUsableAction(slot))
    end
    -- The spell query has no membership check; the action query has one.
    function expectNotKnown(spell, slot, short)
        pair(not short, short, "spell query", C_Spell.IsSpellUsable(spell))
        pair(false, false, "action query", C_ActionBar.IsUsableAction(slot))
    end
    function cooldownDuration(spell)
        return C_Spell.GetSpellCooldown(spell).duration
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, HELPERS);
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("usability script");
}

#[test]
fn power_decides_the_result_of_an_eligible_spell() {
    run(
        &env(),
        r#"
        expectSpell(853, 1, true, false)
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectSpell(853, 1, false, true)
        A_Admin.SetPlayerPower(100000, 100000, 0)
        expectSpell(853, 1, true, false)
    "#,
    );
}

#[test]
fn an_action_of_an_unknown_spell_is_unusable_but_the_spell_query_checks_power() {
    run(
        &env(),
        r#"
        expectNotKnown(133, 2, false)
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectNotKnown(133, 2, true)
        A_Admin.SetPlayerPower(100000, 100000, 0)
        A_Admin.LearnSpell(133)
        expectSpell(133, 2, true, false)
    "#,
    );
}

#[test]
fn a_running_spell_cooldown_does_not_change_the_result() {
    run(
        &env(),
        r#"
        A_Admin.SetSpellCooldown(853, 30)
        assert(cooldownDuration(853) > 0, "the cooldown runs")
        expectSpell(853, 1, true, false)
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectSpell(853, 1, false, true)
    "#,
    );
}

#[test]
fn a_running_global_cooldown_does_not_change_the_result() {
    run(
        &env(),
        r#"
        CastSpellByID(642)
        assert(cooldownDuration(853) > 0, "the global cooldown runs")
        expectSpell(853, 1, true, false)
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectSpell(853, 1, false, true)
    "#,
    );
}

/// The legacy global of the Classic clients.
#[cfg(not(modern_retail_api))]
#[test]
fn the_legacy_spell_query_has_the_same_three_results() {
    run(
        &env(),
        r#"
        local function expectLegacy(spell, usable, short)
            local u, p = IsUsableSpell(spell)
            assert(u == usable and p == short, spell .. ": " .. tostring(u) .. ", " .. tostring(p))
        end
        A_Admin.SetSpellCooldown(853, 30)
        expectLegacy(853, true, false)
        expectLegacy(133, true, false)
        expectLegacy(999999999, false, false) -- no spell data
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectLegacy(853, false, true)
        expectLegacy(133, false, true)
    "#,
    );
}

/// Only Wrath has the global in the client. On the other clients a deprecated stock add-on makes it.
#[cfg(feature = "client-wrath")]
#[test]
fn the_legacy_action_query_follows_the_namespace_query() {
    run(
        &env(),
        r#"
        local u, p = IsUsableAction(1)
        assert(u == true and p == false)
        A_Admin.SetPlayerPower(0, 100000, 0)
        u, p = IsUsableAction(1)
        assert(u == false and p == true)
    "#,
    );
}

/// The clients with a supplied spell replacement.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn a_known_replacement_makes_the_action_of_an_unknown_spell_usable() {
    run(
        &env(),
        r#"
        expectNotKnown(133, 2, false)
        A_Admin.SetSpellOverride(133, 853)
        expectSpell(133, 2, true, false)
    "#,
    );
}

#[cfg(modern_retail_api)]
#[test]
fn a_missing_reagent_makes_a_spell_unusable() {
    run(
        &env(),
        r#"
        A_Admin.SetSpellReagent(853, 19751, 2)
        A_Admin.SetReagentCount(19751, 1)
        expectSpell(853, 1, false, false)
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectSpell(853, 1, false, false)
        A_Admin.SetReagentCount(19751, 2)
        expectSpell(853, 1, false, true)
    "#,
    );
}

/// Backstab (53) needs a dagger. A Worn Dagger (2092) makes it usable, and a sword does not.
#[test]
fn a_spell_needs_a_worn_item_of_its_types() {
    run(
        &env(),
        r#"
        A_Admin.SetPlayerClass(4)
        -- On Retail only Subtlety has the spell in its book.
        if C_SpecializationInfo and GetNumSpecializations and GetNumSpecializations() == 3 then
            A_Admin.SetSpec(3)
        end
        A_Admin.LearnSpell(53)
        A_Admin.SetActionSlot(1, 53)
        A_Admin.SetPlayerPower(100000, 100000, 3)
        A_Admin.SetTarget("Practice target", 20, 1, true)
        local events = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:RegisterEvent("UNIT_SPELLCAST_FAILED")
        frame:RegisterEvent("UNIT_SPELLCAST_SUCCEEDED")
        frame:SetScript("OnEvent", function(_, event, _, message)
            events[#events + 1] = event == "UI_ERROR_MESSAGE" and message or event
        end)
        local function cast()
            events = {}
            CastSpellByID(53)
            return table.concat(events, ",")
        end
        A_Admin.EquipItem(16, 25) -- Worn Shortsword
        A_Admin.UnequipItem(17) -- The second dagger of the class
        expectSpell(53, 1, false, false)
        local refused = SPELL_FAILED_EQUIPPED_ITEM_CLASS:format("Daggers") .. ",UNIT_SPELLCAST_FAILED"
        local result = cast()
        assert(result == refused, result)
        A_Admin.EquipItem(16, 2092)
        expectSpell(53, 1, true, false)
        result = cast()
        assert(result == "UNIT_SPELLCAST_SUCCEEDED", result)
    "#,
    );
}

/// Each spell of the seeded main bar must read usable with full power, now or in a form of the class.
const SEEDED_BAR: &str = r#"
    local function usableInAForm(slot, powerType)
        for form = 1, GetNumShapeshiftForms() do
            A_Admin.SetGCD(0)
            CastShapeshiftForm(form)
            A_Admin.SetPlayerPower(100000, 100000, powerType)
            if C_ActionBar.IsUsableAction(slot) then return true end
        end
        return false
    end
    function seededBar(powerType)
        A_Admin.SetPlayerPower(100000, 100000, powerType)
        local spells = {}
        for slot = 1, 12 do
            local kind, id = GetActionInfo(slot)
            if kind then
                assert(kind == "spell", "slot " .. slot .. " holds a " .. kind)
                local usable, short = C_ActionBar.IsUsableAction(slot)
                assert(not short and (usable or usableInAForm(slot, powerType)),
                    "slot " .. slot .. ": spell " .. id .. " is not usable")
                spells[#spells + 1] = id
            end
        end
        assert(#spells >= 2, "the seeded bar holds " .. #spells .. " spells")
        return table.concat(spells, ",")
    end
"#;

#[test]
fn the_seeded_bar_holds_usable_spells_of_the_class() {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, SEEDED_BAR);
    run(
        &env,
        r#"
        local paladin = seededBar(0)
        A_Admin.SetPlayerClass(1)
        assert(seededBar(1) ~= paladin, "the warrior has a bar of its own")
        A_Admin.SetPlayerClass(2)
        assert(seededBar(0) == paladin, "the paladin bar returns")
    "#,
    );
}

/// The bar has the class spells that the worn weapons of the specialization permit: no Shield of the
/// Righteous with the greatsword of Retribution. Avenger's Shield is a talent, and the default player
/// has bought none.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_seeded_bar_follows_the_specialization_of_the_paladin() {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, SEEDED_BAR);
    run(
        &env,
        r#"
        local protection = seededBar(0)
        assert(protection:find("53600", 1, true), protection)
        A_Admin.SetSpec(1)
        assert(seededBar(0) == protection, "Holy has a shield too")
        A_Admin.SetSpec(3)
        assert(not seededBar(0):find("53600", 1, true), "Retribution has no shield")
        A_Admin.SetSpec(2)
        assert(seededBar(0) == protection, "the Protection bar returns")
    "#,
    );
}

#[test]
fn a_bar_that_the_user_changed_stays_and_its_unknown_spell_is_unusable() {
    run(
        &env(),
        r#"
        A_Admin.SetPlayerClass(1)
        assert(select(2, GetActionInfo(1)) == 853 and select(2, GetActionInfo(2)) == 133)
        expectNotKnown(133, 2, false)
    "#,
    );
}

#[test]
fn a_class_change_announces_each_changed_slot_once_and_no_other() {
    // No helpers: a bar that the user changed is not seeded again.
    run(
        &WowLuaEnv::new().expect("create env"),
        r#"
        A_Admin.SetPlayerClass(1)
        local announced = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('ACTIONBAR_SLOT_CHANGED')
        watcher:SetScript('OnEvent', function(_, _, slot)
            announced[slot] = (announced[slot] or 0) + 1
        end)
        local before = {}
        for slot = 1, 180 do before[slot] = select(2, GetActionInfo(slot)) end
        A_Admin.SetPlayerClass(8)
        local changes = 0
        for slot = 1, 180 do
            local changed = before[slot] ~= select(2, GetActionInfo(slot))
            assert((announced[slot] or 0) == (changed and 1 or 0), "slot " .. slot)
            changes = changes + (changed and 1 or 0)
        end
        assert(changes > 0, "the mage bar differs from the warrior bar")
        announced = {}
        A_Admin.SetPlayerClass(8)
        assert(next(announced) == nil, "the same class changes no slot")
    "#,
    );
}

/// Records the events from the next refresh on. The 3.3.5 client sends the action bar event
/// only, so `expectEvents` drops the other names there.
const EVENT_HELPERS: &str = r#"
    A_Admin.AdvanceTime(0) -- the first refresh reports the usable slots of the start
    log, changes = {}, {}
    local watcher = CreateFrame('Frame')
    for _, name in ipairs({'UNIT_POWER_UPDATE', 'UNIT_POWER_FREQUENT', 'ACTION_USABLE_CHANGED',
        'ACTIONBAR_UPDATE_USABLE', 'SPELL_UPDATE_USABLE'}) do
        watcher:RegisterEvent(name)
    end
    watcher:SetScript('OnEvent', function(_, event, payload)
        log[#log + 1] = event
        if event ~= 'ACTION_USABLE_CHANGED' then return end
        for _, row in ipairs(payload) do
            assert(changes[row.slot] == nil, 'slot ' .. row.slot .. ' is listed twice')
            changes[row.slot] = tostring(row.usable) .. ',' .. tostring(row.noMana)
        end
    end)
    function refresh() A_Admin.AdvanceTime(0) end
    function expectEvents(...)
        local expected = {}
        for _, name in ipairs({...}) do
            if not IS_WRATH or name == 'ACTIONBAR_UPDATE_USABLE' then
                expected[#expected + 1] = name
            end
        end
        local got = table.concat(log, ' ')
        assert(got == table.concat(expected, ' '), 'events: ' .. got)
        log = {}
    end
    function expectChange(slot, result)
        if not IS_WRATH then
            assert(changes[slot] == result, 'slot ' .. slot .. ': ' .. tostring(changes[slot]))
        end
        changes = {}
    end
"#;

fn event_env() -> WowLuaEnv {
    let env = env();
    let wrath = cfg!(feature = "client-wrath");
    run(&env, &format!("IS_WRATH = {wrath}"));
    run(&env, EVENT_HELPERS);
    env
}

#[test]
fn a_power_change_that_makes_an_action_unusable_or_usable_is_announced() {
    run(
        &event_env(),
        r#"
        A_Admin.SetPlayerPower(0, 100000, 0)
        expectEvents('UNIT_POWER_UPDATE', 'UNIT_POWER_FREQUENT')
        refresh()
        expectEvents('ACTION_USABLE_CHANGED', 'ACTIONBAR_UPDATE_USABLE', 'SPELL_UPDATE_USABLE')
        expectChange(1, 'false,true')
        A_Admin.SetPlayerPower(100000, 100000, 0)
        refresh()
        expectEvents('UNIT_POWER_UPDATE', 'UNIT_POWER_FREQUENT',
            'ACTION_USABLE_CHANGED', 'ACTIONBAR_UPDATE_USABLE', 'SPELL_UPDATE_USABLE')
        expectChange(1, 'true,false')
        refresh()
        expectEvents()
    "#,
    );
}

/// `ActionButton.lua:418` colours a gamepad button from this event only.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_power_change_is_announced_for_a_gamepad_slot() {
    let env = env();
    run(
        &env,
        "A_Admin.SetActionSlot(181, (select(2, GetActionInfo(1)))) IS_WRATH = false",
    );
    run(&env, EVENT_HELPERS);
    run(
        &env,
        r#"
        A_Admin.SetPlayerPower(0, 100000, 0)
        refresh()
        expectChange(181, 'false,true')
        A_Admin.SetPlayerPower(100000, 100000, 0)
        refresh()
        expectChange(181, 'true,false')
    "#,
    );
}

#[test]
fn a_power_change_without_a_new_result_announces_the_spells_only() {
    run(
        &event_env(),
        r#"
        A_Admin.SetPlayerPower(99999, 100000, 0)
        refresh()
        expectEvents('UNIT_POWER_UPDATE', 'UNIT_POWER_FREQUENT', 'SPELL_UPDATE_USABLE')
    "#,
    );
}

#[test]
fn two_changes_before_one_refresh_make_one_batch() {
    run(
        &event_env(),
        r#"
        A_Admin.SetPlayerPower(50000, 100000, 0)
        A_Admin.SetPlayerPower(0, 100000, 0)
        refresh()
        expectEvents('UNIT_POWER_UPDATE', 'UNIT_POWER_FREQUENT',
            'UNIT_POWER_UPDATE', 'UNIT_POWER_FREQUENT',
            'ACTION_USABLE_CHANGED', 'ACTIONBAR_UPDATE_USABLE', 'SPELL_UPDATE_USABLE')
        expectChange(1, 'false,true')
    "#,
    );
}

#[test]
fn an_equal_power_value_sends_nothing() {
    run(
        &event_env(),
        r#"
        A_Admin.SetPlayerPower(100000, 100000, 0)
        refresh()
        expectEvents()
    "#,
    );
}

#[test]
fn a_learned_spell_is_announced_at_the_next_refresh() {
    run(
        &event_env(),
        r#"
        A_Admin.LearnSpell(133)
        expectEvents()
        refresh()
        expectEvents('ACTION_USABLE_CHANGED', 'ACTIONBAR_UPDATE_USABLE', 'SPELL_UPDATE_USABLE')
        expectChange(2, 'true,false')
    "#,
    );
}

/// Sentinel, node 81497 of the Protection tree, is a spell of the active config and of no loadout.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_loadout_change_that_takes_a_spell_is_announced_at_the_next_refresh() {
    let env = event_env();
    run(&env, "A_Admin.ResetTalents()");
    crate::common::save_loadout(&env, "Without Sentinel");
    run(
        &env,
        r#"
        A_Admin.SetTalentRank(81497, 1)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        A_Admin.SetActionSlot(2, 389539)
        refresh()
        log, changes = {}, {}
        local loadouts = C_ClassTalents.GetConfigIDsBySpecID(66)
        assert(C_ClassTalents.LoadConfig(loadouts[1], true) == Enum.LoadConfigResult.LoadInProgress)
        refresh()
        assert(C_SpellBook.IsSpellKnown(389539) == false)
        expectChange(2, 'false,false')
    "#,
    );
}
