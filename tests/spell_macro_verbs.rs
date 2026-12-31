//! Integration tests for `src/lua_api/globals/spell_macro_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{CursorInfo, MacroInfo};

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn macro_name_lookup_tracks_create_rename_delete_and_slot_reuse() {
    let env = env();
    env.exec(
        r#"
        assert(GetMacroIndexByName("DrinkBot") == 0)
        local first = CreateMacro("DrinkBot", "icon", "/use water")
        local second = CreateMacro("SnackBot", "icon", "/use food")
        assert(first == 1 and second == 2)
        assert(GetMacroIndexByName("DrinkBot") == first)
        assert(GetMacroIndexByName("drinkbot") == 0)
        EditMacro("DrinkBot", "DrinkBot Water", nil, "/use better water")
        assert(GetMacroIndexByName("DrinkBot") == 0)
        assert(GetMacroIndexByName("DrinkBot Water") == first)
        DeleteMacro("DrinkBot Water")
        assert(GetMacroIndexByName("DrinkBot Water") == 0)
        assert(GetMacroIndexByName("SnackBot") == first)
        assert(GetMacroIndexByName("") == 0)
        assert(CreateMacro("RefillBot", "icon", "/use water") == second)
        assert(GetMacroIndexByName("RefillBot") == second)
        assert(GetMacroIndexByName("MissingBot") == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn macro_name_lookup_preserves_account_and_character_slots() {
    let env = env();
    if cfg!(feature = "client-wrath") {
        env.exec("MAX_ACCOUNT_SLOTS_IN_TEST = 36").unwrap();
    }
    env.exec(
        r#"
        local character = CreateMacro("Character Drink", "icon", "/use water", true)
        -- Wrath Blizzard_MacroUI.lua:1 has 36 account slots, other clients have 120.
        assert(character == (MAX_ACCOUNT_SLOTS_IN_TEST or 120) + 1)
        assert(GetMacroIndexByName("Character Drink") == character)
        assert(GetMacroIndexByName("") == 0)
        local account = CreateMacro("Account Drink", "icon", "/use water", false)
        assert(account == 1)
        assert(GetMacroIndexByName("Account Drink") == account)
        EditMacro(character, "Character Refill", nil, "/use better water")
        assert(GetMacroIndexByName("Character Drink") == 0)
        assert(GetMacroIndexByName("Character Refill") == character)
        DeleteMacro(account)
        assert(GetMacroIndexByName("Account Drink") == 0)
        assert(GetMacroIndexByName("Character Refill") == character)
        DeleteMacro(character)
        assert(GetMacroIndexByName("Character Refill") == 0)
        "#,
    )
    .unwrap();
}

/// Clean room answer 159: VERIFIED on Mists and Forever, the delete order also on Retail.
#[test]
fn macro_changes_send_the_list_event_and_the_bound_slots_in_native_order() {
    use crate::common::event_log;

    let env = env();
    event_log::install(&env);
    let expect = |lua: &str, expected: &[&str]| {
        event_log::take(&env);
        env.exec(lua).unwrap();
        assert_eq!(event_log::take(&env), expected, "{lua}");
    };
    expect(
        r#"CreateMacro("Bound", "icon", "/dance")"#,
        &["UPDATE_MACROS"],
    );
    {
        let mut sim = env.state().borrow_mut();
        sim.action_macros.clear();
        sim.action_macros.extend([(5, 1), (3, 1), (4, 2)]);
    }
    expect(
        r#"EditMacro("Bound", "Edited")"#,
        &[
            "UPDATE_MACROS",
            "ACTIONBAR_SLOT_CHANGED|3",
            "ACTIONBAR_SLOT_CHANGED|5",
        ],
    );
    expect(
        r#"DeleteMacro("Edited")"#,
        &[
            "ACTIONBAR_SLOT_CHANGED|3",
            "ACTIONBAR_SLOT_CHANGED|5",
            "UPDATE_MACROS",
        ],
    );
    expect("DeleteMacro(1)", &[]);
}

// ── PickupSpell ───────────────────────────────────────────────────────────────

#[test]
fn pickup_spell_sets_cursor_to_spell_variant() {
    let env = env();
    env.exec("C_Spell.PickupSpell(12345)").unwrap();
    assert!(matches!(
        env.state().borrow().cursor_item,
        Some(CursorInfo::Spell { spell_id: 12345 })
    ));
}

// ── PickupTalent / PickupPvpTalent ────────────────────────────────────────────

#[test]
fn pickup_talent_sets_cursor_to_talent_non_pvp() {
    let env = env();
    env.exec("PickupTalent(42)").unwrap();
    assert!(matches!(
        env.state().borrow().cursor_item,
        Some(CursorInfo::Talent {
            talent_id: 42,
            pvp: false
        })
    ));
}

#[test]
fn pickup_pvp_talent_marks_pvp_true() {
    let env = env();
    env.exec("PickupPvpTalent(99)").unwrap();
    assert!(matches!(
        env.state().borrow().cursor_item,
        Some(CursorInfo::Talent {
            talent_id: 99,
            pvp: true
        })
    ));
}

// ── PickupPetAction ───────────────────────────────────────────────────────────

#[test]
fn pickup_pet_action_uses_profile_slot_identity() {
    let env = env();
    let uses_slot_spell = cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ));
    if uses_slot_spell {
        env.exec("A_Admin.SetPetActionSlot(3, 'Claw', 'icon', 16827)")
            .unwrap();
    }
    env.exec("PickupPetAction(3)").unwrap();
    assert!(matches!(
        env.state().borrow().cursor_item,
        Some(CursorInfo::PetAction {
            slot: 3,
            spell_id,
            packed_action: 0
        }) if spell_id == if uses_slot_spell { 16827 } else { 1_000_003 }
    ));
}

// ── PickupMacro ───────────────────────────────────────────────────────────────

#[test]
fn pickup_macro_sets_cursor_to_macro_variant() {
    let env = env();
    env.exec("PickupMacro(7)").unwrap();
    assert!(matches!(
        env.state().borrow().cursor_item,
        Some(CursorInfo::Macro { macro_index: 7 })
    ));
}

// ── RunMacro ──────────────────────────────────────────────────────────────────

/// The simulator's own `/target` runs here: this environment has no Blizzard chat code.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn run_macro_runs_the_body_by_index_name_and_action_slot() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.macros.push(MacroInfo::default());
        st.macros.push(MacroInfo {
            name: "Self".into(),
            icon: "i".into(),
            body: "#showtooltip\n/target player".into(),
            ..MacroInfo::default()
        });
        st.action_macros.insert(5, 2);
    }
    env.exec(
        r#"
        for _, call in ipairs({
            function() RunMacro(2) end,
            function() RunMacro("Self", "LeftButton") end,
            function() UseAction(5) end,
        }) do
            ClearTarget()
            call()
            assert(UnitIsUnit("target", "player"))
        end
        ClearTarget()
        RunMacro(1)
        RunMacro(99)
        RunMacro("Another")
        assert(not UnitExists("target"), "an empty slot and another name run nothing")
        "#,
    )
    .unwrap();
}

/// Clean room answer 113: VERIFIED on Mists and Retail, INFERRED on the other clients. The calls
/// come from a replaced `TargetUnit`, because this environment has no Blizzard chat code.
#[cfg(not(feature = "client-wrath"))]
mod active_macro {
    use super::*;

    fn macro_env(macros: &[(&str, &str)]) -> WowLuaEnv {
        let env = env();
        for (name, body) in macros {
            env.state().borrow_mut().macros.push(MacroInfo {
                name: (*name).into(),
                icon: "i".into(),
                body: (*body).into(),
                ..MacroInfo::default()
            });
        }
        env.exec(
            r#"
            targets, focuses, errors = {}, {}, {}
            seterrorhandler(function(message) errors[#errors + 1] = tostring(message) end)
            FocusUnit = function(unit) focuses[#focuses + 1] = unit end
            function onTarget(action)
                TargetUnit = function(unit)
                    targets[#targets + 1] = unit
                    action()
                end
            end
            "#,
        )
        .unwrap();
        env
    }

    #[test]
    fn a_number_text_is_a_slot_and_a_name_ignores_case() {
        macro_env(&[
            ("3", "/target name"),
            ("Other", "/target other"),
            ("Third", "/target third"),
        ])
        .exec(
            r#"
            onTarget(function() end)
            RunMacro("3") RunMacro("OTHER") RunMacro("99") RunMacro(0) RunMacro("missing")
            assert(table.concat(targets, " ") == "third other", table.concat(targets, " "))
            "#,
        )
        .unwrap();
    }

    #[test]
    fn a_running_macro_refuses_each_other_macro_and_continues() {
        let env = macro_env(&[
            ("Outer", "/target one\r\n/target two\r/focus last"),
            ("Second", "/focus second"),
        ]);
        env.state().borrow_mut().action_macros.insert(5, 2);
        env.exec(
            r#"
            onTarget(function()
                RunMacro("Outer") RunMacro("Second") UseAction(5)
                C_Macro.RunMacroText("/focus text", "LeftButton")
            end)
            RunMacro("Outer")
            assert(#errors == 0, errors[1])
            assert(table.concat(targets, " ") == "one two", table.concat(targets, " "))
            assert(table.concat(focuses, " ") == "last", table.concat(focuses, " "))
            "#,
        )
        .unwrap();
    }

    #[test]
    fn stop_macro_ends_the_macro_before_its_next_line() {
        macro_env(&[("Stopped", "/target one\n/focus never")])
            .exec(
                r#"
                local finished = 0
                onTarget(function() StopMacro() finished = finished + 1 end)
                StopMacro()
                RunMacro("Stopped") RunMacro("Stopped")
                assert(#targets == 2 and finished == 2 and #focuses == 0)
                "#,
            )
            .unwrap();
    }

    /// The recursion ends at the call depth limit of the Lua VM. That depth needs more than
    /// 10 MB, so the test uses the stack size of the program.
    #[test]
    fn a_macro_that_stops_and_restarts_itself_ends_at_the_time_limit() {
        std::thread::Builder::new()
            .stack_size(wow_ui_sim::stack::PROGRAM_STACK_BYTES)
            .spawn(check_macro_that_stops_and_restarts_itself)
            .unwrap()
            .join()
            .expect("the recursion ends without an error of the test");
    }

    fn check_macro_that_stops_and_restarts_itself() {
        let env = macro_env(&[("Loop", "/target one"), ("Later", "/focus later")]);
        env.set_script_watchdog_timeout_for_tests(std::time::Duration::from_millis(50));
        env.exec(
            r#"
            onTarget(function() StopMacro() RunMacro("Loop") RunMacro("Loop") end)
            RunMacro("Loop")
            assert(#targets > 1, "StopMacro lifts the guard")
            assert(#errors > 0)
            RunMacro("Later")
            assert(#focuses == 1, "the next macro has its own limit")
            "#,
        )
        .unwrap();
    }

    #[test]
    fn an_endless_line_ends_the_macro_at_the_time_limit() {
        let env = macro_env(&[("Endless", "/target one\n/focus never")]);
        env.set_script_watchdog_timeout_for_tests(std::time::Duration::from_millis(50));
        env.exec(
            r#"
            onTarget(function() while true do end end)
            local ok, message = pcall(RunMacro, "Endless")
            assert(not ok and tostring(message):find("script ran too long", 1, true), message)
            assert(#errors == 1 and #focuses == 0, errors[1])
            "#,
        )
        .unwrap();
    }

    #[test]
    fn an_error_in_a_line_does_not_stop_the_later_lines() {
        macro_env(&[("Broken", "/target one\n/focus next")])
            .exec(
                r#"
                onTarget(function() error("broken line") end)
                RunMacro("Broken")
                assert(#focuses == 1 and #errors == 1 and errors[1]:find("broken line", 1, true))
                "#,
            )
            .unwrap();
    }

    #[test]
    fn button_conditions_read_the_button_of_the_macro() {
        macro_env(&[("Button", "/target one")])
            .exec(
                r#"
                local function pressed()
                    return (SecureCmdOptionParse("[btn:2] right; [button:1] left; other"))
                end
                local result
                onTarget(function() result = pressed() end)
                for _, case in ipairs({
                    { "RightButton", "right" }, { nil, "left" }, { "2", "other" },
                }) do
                    RunMacro("Button", case[1])
                    assert(result == case[2], result)
                    C_Macro.RunMacroText("/target one", case[1])
                    assert(result == case[2], result)
                end
                RunMacro("Button", "RightButton")
                assert(pressed() == "left", "the button ends with the macro")
                "#,
            )
            .unwrap();
    }
}

// ── EditMacro ─────────────────────────────────────────────────────────────────

#[test]
fn edit_macro_updates_existing_slot_fields() {
    let env = env();
    env.state().borrow_mut().macros.push(MacroInfo {
        name: "Old".into(),
        icon: "old-icon".into(),
        body: "/old".into(),
        ..MacroInfo::default()
    });
    env.exec(r#"EditMacro(1, "New", "new-icon", "/new")"#)
        .unwrap();
    let st = env.state().borrow();
    let entry = &st.macros[0];
    assert_eq!(entry.name, "New");
    assert_eq!(entry.icon, "new-icon");
    assert_eq!(entry.body, "/new");
}

#[test]
fn edit_macro_grows_table_on_out_of_range_index() {
    let env = env();
    assert_eq!(env.state().borrow().macros.len(), 0);
    env.exec(r#"EditMacro(3, "Gamma", "icon", "/g")"#).unwrap();
    let st = env.state().borrow();
    assert_eq!(st.macros.len(), 3, "table must grow to cover slot 3");
    assert_eq!(st.macros[2].name, "Gamma");
    assert_eq!(st.macros[2].body, "/g");
    // Intervening slots are default-empty.
    assert_eq!(st.macros[0].name, "");
    assert_eq!(st.macros[1].name, "");
}

#[test]
fn edit_macro_by_name_updates_matching_slot() {
    let env = env();
    env.state().borrow_mut().macros.push(MacroInfo {
        name: "Fireball".into(),
        icon: "i".into(),
        body: "/cast Fireball".into(),
        ..MacroInfo::default()
    });
    env.exec(r#"EditMacro("Fireball", nil, nil, "/cast Pyroblast")"#)
        .unwrap();
    let st = env.state().borrow();
    let entry = &st.macros[0];
    assert_eq!(entry.name, "Fireball", "name unchanged when passed nil");
    assert_eq!(entry.body, "/cast Pyroblast");
}

/// Wrath FrameXML/SecureTemplates.lua:378 calls the global with `text, button`.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_run_macro_text_targets_for_secure_callers_only() {
    // The original chat code runs the line, so the test needs FrameXML.
    let env = crate::common::action_bar_fixture::wrath_env();
    env.exec(
        r#"
        local reports = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('ADDON_ACTION_FORBIDDEN')
        watcher:SetScript('OnEvent', function(_, _, owner, name)
            reports[#reports + 1] = owner .. ':' .. name
        end)
        ClearTarget()
        debug.setstacktaint('MacroTextAddon')
        RunMacroText('/target player', 'LeftButton')
        debug.setstacktaint(nil)
        assert(not UnitExists('target'), 'a tainted caller must not target')
        assert(#reports == 1 and reports[1] == 'MacroTextAddon:RunMacroText()', reports[1])
        RunMacroText('/target player', 'LeftButton')
        assert(UnitIsUnit('target', 'player'), 'a secure caller targets')
        "#,
    )
    .unwrap();
}

/// Clean room request 105: VERIFIED on Mists, INFERRED on Wrath, Era and Anniversary.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_macro_calls_refuse_a_tainted_caller() {
    let env = env();
    env.state().borrow_mut().macros.push(MacroInfo {
        name: "Alpha".into(),
        icon: "i".into(),
        body: "/target player".into(),
        ..MacroInfo::default()
    });
    env.exec(
        r#"
        local reports = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('ADDON_ACTION_FORBIDDEN')
        watcher:SetScript('OnEvent', function(_, _, owner, name)
            reports[#reports + 1] = owner .. ':' .. name
        end)
        ClearTarget()
        debug.setstacktaint('MacroAddon')
        RunMacro('No Such Macro')
        RunMacro(99)
        local silent = #reports
        RunMacro('Alpha')
        local textReturns = select('#', C_Macro.RunMacroText('/target player', 'LeftButton'))
        local withoutArguments = pcall(C_Macro.RunMacroText)
        debug.setstacktaint(nil)
        assert(silent == 0, 'a macro that does not exist gives no event')
        assert(textReturns == 0 and withoutArguments)
        assert(not UnitExists('target'), 'a tainted caller must not target')
        assert(table.concat(reports, ' ') == 'MacroAddon:RunMacro() '
            .. 'MacroAddon:RunMacroText() MacroAddon:UNKNOWN()',
            table.concat(reports, ' '))
        "#,
    )
    .unwrap();
}
