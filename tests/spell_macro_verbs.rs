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

// ── PickupSpell ───────────────────────────────────────────────────────────────

#[test]
fn pickup_spell_sets_cursor_to_spell_variant() {
    let env = env();
    env.exec("PickupSpell(12345)").unwrap();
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
        feature = "client-retail",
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

#[test]
fn run_macro_by_index_sets_running_macro_one_based() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.macros.push(MacroInfo {
            name: "Alpha".into(),
            icon: String::new(),
            body: "/say hi".into(),
        });
        st.macros.push(MacroInfo {
            name: "Beta".into(),
            icon: String::new(),
            body: "/say bye".into(),
        });
    }
    env.exec("RunMacro(2)").unwrap();
    assert_eq!(env.state().borrow().running_macro, Some(2));
}

#[test]
fn run_macro_by_name_resolves_to_slot() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.macros.push(MacroInfo {
            name: "Alpha".into(),
            ..MacroInfo::default()
        });
        st.macros.push(MacroInfo {
            name: "Beta".into(),
            ..MacroInfo::default()
        });
    }
    env.exec(r#"RunMacro("Beta")"#).unwrap();
    assert_eq!(env.state().borrow().running_macro, Some(2));
}

#[test]
fn run_macro_out_of_range_is_noop() {
    let env = env();
    env.exec("RunMacro(99)").unwrap();
    assert!(env.state().borrow().running_macro.is_none());
}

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
        RunMacro("self")
        assert(not UnitExists("target"), "an empty slot and another name run nothing")
        "#,
    )
    .unwrap();
}

// ── StopMacro ─────────────────────────────────────────────────────────────────

#[test]
fn stop_macro_clears_running_macro() {
    let env = env();
    env.state().borrow_mut().running_macro = Some(5);
    env.exec("StopMacro()").unwrap();
    assert!(env.state().borrow().running_macro.is_none());
}

// ── EditMacro ─────────────────────────────────────────────────────────────────

#[test]
fn edit_macro_updates_existing_slot_fields() {
    let env = env();
    env.state().borrow_mut().macros.push(MacroInfo {
        name: "Old".into(),
        icon: "old-icon".into(),
        body: "/old".into(),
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
            .. 'MacroAddon:C_Macro.RunMacroText() MacroAddon:C_Macro.RunMacroText()',
            table.concat(reports, ' '))
        "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().running_macro, None);
    env.exec("RunMacro('Alpha')").unwrap();
    assert_eq!(env.state().borrow().running_macro, Some(1));
}
