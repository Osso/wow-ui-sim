//! Override bindings: each owner frame has its own set, and `isPriority` ranks owners.
//!
//! See `docs/specs/override-bindings.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Two owner frames, and `F9` bound to a click of `Base`.
fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    create_buttons(&env);
    env.exec("SetBindingClick('F9', 'Base'); SaveBindings(1)")
        .expect("bind F9 and save it");
    env
}

fn create_buttons(env: &WowLuaEnv) {
    env.exec(
        r#"
        clicked = {}
        for _, name in ipairs({ "Base", "First", "Second" }) do
            local button = CreateFrame("Button", name, UIParent)
            button:SetScript("OnClick", function(self)
                table.insert(clicked, self:GetName())
            end)
        end
        ownerA = CreateFrame("Frame")
        ownerB = CreateFrame("Frame")
        "#,
    )
    .expect("create buttons and owners");
}

fn reload(env: &mut WowLuaEnv) {
    env.exec("ReloadUI()").expect("request the reload");
    assert!(env.service_reload(&mut None).expect("reload"));
    create_buttons(env);
}

/// Press `F9`; return the clicked button and the reported override action.
fn press(env: &WowLuaEnv) -> (String, String) {
    env.send_key_press("F9", None).expect("press F9");
    env.eval(
        r#"
        local seen = table.concat(clicked, ",")
        clicked = {}
        return seen, GetBindingAction("F9", true)
        "#,
    )
    .expect("read the click log")
}

fn click_of(button: &str) -> (String, String) {
    (button.to_string(), format!("CLICK {button}:LeftButton"))
}

#[test]
fn clear_removes_only_the_overrides_of_that_owner() {
    let env = env();
    env.exec(
        r#"
        SetOverrideBindingClick(ownerA, false, "F9", "First")
        SetOverrideBindingClick(ownerB, false, "F9", "Second")
        "#,
    )
    .unwrap();
    assert_eq!(press(&env), click_of("Second"));

    env.exec("ClearOverrideBindings(ownerB)").unwrap();
    assert_eq!(press(&env), click_of("First"));

    env.exec("ClearOverrideBindings(ownerA)").unwrap();
    assert_eq!(press(&env), click_of("Base"));
}

#[test]
fn priority_override_beats_a_later_normal_override() {
    let env = env();
    env.exec(
        r#"
        SetOverrideBindingClick(ownerA, true, "F9", "First")
        SetOverrideBindingClick(ownerB, false, "F9", "Second")
        "#,
    )
    .unwrap();
    assert_eq!(press(&env), click_of("First"));

    env.exec(r#"SetOverrideBindingClick(ownerB, true, "F9", "Second")"#)
        .unwrap();
    assert_eq!(press(&env), click_of("Second"));

    env.exec("ClearOverrideBindings(ownerB)").unwrap();
    assert_eq!(press(&env), click_of("First"));
}

#[test]
fn an_owner_replaces_and_removes_only_its_own_override() {
    let env = env();
    env.exec(
        r#"
        SetOverrideBindingClick(ownerA, false, "F9", "First")
        SetOverrideBindingClick(ownerB, false, "F9", "Second")
        SetOverrideBindingClick(ownerA, false, "F9", "First")
        "#,
    )
    .unwrap();
    assert_eq!(press(&env), click_of("First"), "last set wins");

    // `HANDLE:ClearBinding` passes isPriority true for any override of the owner.
    env.exec(r#"SetOverrideBinding(ownerA, true, "F9", nil)"#)
        .unwrap();
    assert_eq!(press(&env), click_of("Second"));

    env.exec(r#"SetOverrideBinding(ownerB, false, "F9", "")"#)
        .unwrap();
    assert_eq!(press(&env), click_of("Base"));
}

#[test]
fn every_override_setter_belongs_to_its_owner() {
    let setters = [
        (r#"SetOverrideBinding(ownerA, false, "F9", "JUMP")"#, "JUMP"),
        (
            r#"SetOverrideBindingClick(ownerA, false, "F9", "First")"#,
            "CLICK First:LeftButton",
        ),
        (
            r#"SetOverrideBindingSpell(ownerA, false, "F9", "Fireball")"#,
            "SPELL Fireball",
        ),
        (
            r#"SetOverrideBindingItem(ownerA, false, "F9", "Hearthstone")"#,
            "ITEM Hearthstone",
        ),
        (
            r#"SetOverrideBindingMacro(ownerA, false, "F9", "Greet")"#,
            "MACRO Greet",
        ),
    ];
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    for (setter, expected) in setters {
        env.exec(&format!("{setter}; ClearOverrideBindings(ownerB)"))
            .unwrap();
        let kept: String = env.eval("return GetBindingAction('F9', true)").unwrap();
        assert_eq!(kept, expected, "{setter}");

        env.exec("ClearOverrideBindings(ownerA)").unwrap();
        assert_eq!(press(&env), click_of("Base"), "{setter}");
    }
}

/// VERIFIED (request 185). Before it, an override key was reported and a masked key was not.
#[test]
fn get_binding_key_reads_the_normal_bindings_only() {
    let env = env();
    env.exec(
        r#"
        SetOverrideBindingClick(ownerA, false, "F10", "First")
        SetOverrideBindingClick(ownerA, true, "F9", "Second")
        assert(GetBindingKey("CLICK First:LeftButton") == nil, "an override key")
        assert(GetBindingKey("CLICK Second:LeftButton") == nil, "a masking override key")
        assert(GetBindingKey("CLICK Base:LeftButton") == "F9", "the masked normal key")
        assert(GetBindingAction("F9") == "CLICK Base:LeftButton")
        assert(GetBindingAction("F9", true) == "CLICK Second:LeftButton")
        "#,
    )
    .unwrap();
    assert_eq!(press(&env), click_of("Second"), "the override still wins");
}

/// VERIFIED on Retail and Mists (request 182 part B); Wrath treats each command as declared.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_override_of_an_undeclared_command_masks_the_key_and_runs_nothing() {
    let env = env();
    env.exec(
        r#"
        assert(select('#', SetOverrideBinding(ownerA, false, "F9", "ABSENT")) == 0)
        assert(GetBindingAction("F9") == "CLICK Base:LeftButton")
        assert(GetBindingKey("ABSENT") == nil)
        "#,
    )
    .unwrap();
    assert_eq!(press(&env), (String::new(), String::new()));
    // SHIFT-F9 has nothing, so the lookup goes on to F9, where the override still wins.
    env.send_key_down("LSHIFT", None).expect("hold SHIFT");
    assert_eq!(press(&env), (String::new(), String::new()));

    // Without the override, SHIFT-F9 falls back to F9.
    env.exec("ClearOverrideBindings(ownerA)").unwrap();
    assert_eq!(press(&env), click_of("Base"));
}

/// VERIFIED (request 185): the lookup goes on with fewer modifiers. This spec said "nothing".
#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_undeclared_override_of_a_modified_chord_lets_the_plain_key_run() {
    let env = env();
    env.exec(
        r#"
        SetBindingClick("SHIFT-F9", "First")
        SetOverrideBinding(ownerA, false, "SHIFT-F9", "ABSENT")
        "#,
    )
    .unwrap();
    env.send_key_down("LSHIFT", None).expect("hold SHIFT");

    assert_eq!(
        press(&env),
        click_of("Base"),
        "not First, under the override"
    );
}

#[test]
fn the_override_setters_return_no_value() {
    let env = env();
    env.exec(
        r#"
        local results = {
            select('#', SetOverrideBinding(ownerA, false, "F9", "JUMP")),
            select('#', SetOverrideBinding(ownerA, false, "F9")),
            select('#', SetOverrideBindingClick(ownerA, false, "F9", "First")),
            select('#', SetOverrideBindingSpell(ownerA, false, "F9", "Fireball")),
            select('#', SetOverrideBindingItem(ownerA, false, "F9", 6948)),
            select('#', SetOverrideBindingMacro(ownerA, false, "F9", 1)),
        }
        assert(table.concat(results) == "000000", table.concat(results))
        "#,
    )
    .unwrap();
}

/// Action bar addons rewrite their overrides from `UPDATE_BINDINGS`, so the
/// override functions must not fire that event again.
#[test]
fn override_changes_do_not_fire_update_bindings() {
    let env = env();
    env.exec(
        r#"
        updates = 0
        ownerA:RegisterEvent("UPDATE_BINDINGS")
        ownerA:SetScript("OnEvent", function(self)
            updates = updates + 1
            ClearOverrideBindings(self)
            SetOverrideBindingClick(self, false, "F9", "First")
        end)
        SetBinding("F10", "JUMP")
        "#,
    )
    .unwrap();

    assert_eq!(env.eval::<f64>("return updates").unwrap(), 1.0);
    assert_eq!(press(&env), click_of("First"));
}

#[test]
fn spell_item_and_macro_setters_store_numbers_as_lua_text() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec("owner = CreateFrame('Frame', nil, UIParent)")
        .unwrap();
    for (call, action) in [
        (
            "SetOverrideBindingSpell(owner, false, 'F9', 123)",
            "SPELL 123",
        ),
        (
            "SetOverrideBindingItem(owner, false, 'F9', 6948)",
            "ITEM 6948",
        ),
        ("SetOverrideBindingMacro(owner, false, 'F9', 1)", "MACRO 1"),
        (
            "SetOverrideBindingSpell(owner, false, 'F9', 0.1 + 0.2)",
            "SPELL 0.3",
        ),
    ] {
        env.exec(call).unwrap();
        let stored: String = env.eval("return GetBindingAction('F9', true)").unwrap();
        assert_eq!(stored, action, "{call}");
    }

    env.exec("ClearOverrideBindings(owner); SetBindingSpell('F9', 0.1 + 0.2)")
        .unwrap();
    let stored: String = env.eval("return GetBindingAction('F9')").unwrap();
    assert_eq!(stored, "SPELL 0.3");
}

/// VERIFIED (request 182 part C, Retail and Mists; INFERRED for the other clients): the
/// client empties the override table on a reload.
#[test]
fn reload_removes_overrides_and_keeps_the_normal_binding() {
    let mut env = env();
    env.exec(r#"SetOverrideBindingClick(ownerA, true, "F9", "First")"#)
        .unwrap();
    assert_eq!(press(&env), click_of("First"));

    reload(&mut env);

    assert_eq!(press(&env), click_of("Base"));
}

#[test]
fn a_key_held_over_a_reload_has_no_release_in_the_new_environment() {
    let mut env = env();
    env.send_key_down("F9", None).expect("hold F9");

    reload(&mut env);
    env.send_key_up("F9");

    assert_eq!(env.eval::<i32>("return #clicked").unwrap(), 0);
    assert_eq!(press(&env), click_of("Base"), "the next press works");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_mouselook_override_works_only_while_mouse_look_is_active() {
    let env = env();
    env.exec(r#"SetMouselookOverrideBinding("F9", "CLICK First:LeftButton")"#)
        .unwrap();
    assert_eq!(press(&env), click_of("Base"));

    env.exec("MouselookStart()").unwrap();
    env.send_key_press("F9", None).unwrap();
    env.exec(r#"assert(table.concat(clicked, ",") == "First"); clicked = {}"#)
        .unwrap();
    env.exec(r#"SetMouselookOverrideBinding("F9", nil)"#)
        .unwrap();
    assert_eq!(press(&env), click_of("Base"));

    env.exec("MouselookStop()").unwrap();
    assert_eq!(press(&env), click_of("Base"));
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_mouselook_override_needs_a_key_and_sends_no_event() {
    env()
        .exec(
            r##"
            local events = 0
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("UPDATE_BINDINGS")
            listener:SetScript("OnEvent", function() events = events + 1 end)
            assert(select("#", SetMouselookOverrideBinding("F9", "JUMP")) == 0)
            assert(select("#", SetMouselookOverrideBinding("F10")) == 0)
            assert(events == 0)
            for _, key in ipairs({ false, {} }) do
                local ok, message = pcall(SetMouselookOverrideBinding, key, "JUMP")
                local usage = 'Usage: SetMouselookOverrideBinding("key", "binding" or nil)'
                assert(not ok and message:find(usage, 1, true), message)
            end
            "##,
        )
        .unwrap();
}
