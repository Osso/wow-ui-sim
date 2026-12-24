//! The events of a change of the known spells or of the class, on the clients whose book
//! follows `known_spells`. See `docs/specs/spell-usability.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// The learned event of 8690, Hearthstone, which is in General, the first tab.
const LEARNED: (&str, &str) = if cfg!(feature = "client-wrath") {
    ("LEARNED_SPELL_IN_TAB", "LEARNED_SPELL_IN_TAB:1")
} else {
    (
        "LEARNED_SPELL_IN_SKILL_LINE",
        "LEARNED_SPELL_IN_SKILL_LINE:8690:1:false",
    )
};

/// `trace(expected)` compares and clears the events since the last call.
fn watch(env: &WowLuaEnv, learned_event: &str) {
    env.exec(&format!(
        r##"
        local seen = {{}}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SPELLS_CHANGED")
        frame:RegisterEvent("{learned_event}")
        frame:SetScript("OnEvent", function(_, event, ...)
            local parts = {{ event }}
            for index = 1, select("#", ...) do
                table.insert(parts, tostring((select(index, ...))))
            end
            table.insert(seen, table.concat(parts, ":"))
        end)
        function trace(expected)
            local found = table.concat(seen, ",")
            assert(found == expected, found)
            seen = {{}}
        end
        "##
    ))
    .expect("event watch");
}

#[test]
fn learning_and_unlearning_a_spell_send_the_spellbook_events() {
    let env = WowLuaEnv::new().expect("create env");
    env.exec("A_Admin.UnlearnSpell(8690)")
        .expect("unlearn before the watch");
    let (event, payload) = LEARNED;
    watch(&env, event);
    env.exec(&format!(
        r#"
        A_Admin.LearnSpell(8690)
        trace("{payload},SPELLS_CHANGED")
        A_Admin.LearnSpell(8690)
        trace("")
        A_Admin.UnlearnSpell(8690)
        trace("SPELLS_CHANGED")
        A_Admin.UnlearnSpell(8690)
        trace("")
        "#
    ))
    .expect("spellbook events");
}

/// Forever also refreshes its bars on a class change.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_forever_class_change_sends_spells_changed_once() {
    let env = WowLuaEnv::new().expect("create env");
    watch(&env, LEARNED.0);
    env.exec(r#"A_Admin.SetPlayerClass(8) trace("SPELLS_CHANGED")"#)
        .expect("class change");
}
