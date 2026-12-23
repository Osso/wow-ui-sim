//! Macro text of a secure button runs the slash commands of the original Wrath chat code.
//! See `docs/specs/macro-line-callback.md`.
#![cfg(feature = "client-wrath")]

use crate::common::{LockedEnv, action_bar_fixture::wrath_env};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, PetOrder};

const HEARTHSTONE: u32 = 6948;

const MACRO_BUTTON: &str = r#"
    lines, chat, errors, refused = {}, {}, {}, {}
    seterrorhandler(function(message) errors[#errors + 1] = tostring(message) end)
    SendChatMessage = function(text) chat[#chat + 1] = text end
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("EXECUTE_CHAT_LINE")
    watcher:RegisterEvent("ADDON_ACTION_FORBIDDEN")
    watcher:SetScript("OnEvent", function(_, event, first, second)
        if event == "EXECUTE_CHAT_LINE" then
            lines[#lines + 1] = first
        else
            refused[#refused + 1] = first .. ":" .. second
        end
    end)
    button = CreateFrame("Button", "MacroTextButton", UIParent, "SecureActionButtonTemplate")
    button:SetAttribute("type", "macro")
    function click(text)
        button:SetAttribute("macrotext", text)
        button:Click("LeftButton")
        assert(#errors == 0, errors[1])
        assert(#chat == 0, chat[1])
    end
"#;

/// A level 70 human paladin with a macro button.
fn macro_env() -> LockedEnv {
    let env = wrath_env();
    run(
        &env,
        "A_Admin.SetPlayerRace(0) A_Admin.SetPlayerClass(2) A_Admin.SetPlayerLevel(70)",
    );
    run(&env, MACRO_BUTTON);
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("macro script");
}

fn casting_name(env: &WowLuaEnv) -> Option<String> {
    let state = env.state().borrow();
    state.casting.as_ref().map(|cast| cast.spell_name.clone())
}

#[test]
fn cast_line_casts_the_spell_and_sends_one_event() {
    let env = macro_env();
    run(&env, r#"click("/cast Flash of Light")"#);
    assert_eq!(casting_name(&env).as_deref(), Some("Flash of Light"));
    run(
        &env,
        r#"assert(#lines == 1 and lines[1] == "/cast Flash of Light")"#,
    );
}

#[test]
fn cast_line_obeys_its_conditions() {
    let env = macro_env();
    run(&env, r#"click("/cast [combat] Flash of Light")"#);
    assert_eq!(casting_name(&env), None);
    run(
        &env,
        r#"click("/cast [combat] Holy Light; [nocombat] Flash of Light")"#,
    );
    assert_eq!(casting_name(&env).as_deref(), Some("Flash of Light"));
}

#[test]
fn use_line_uses_the_carried_item() {
    let env = macro_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.clear();
        let hearthstone = BagItem {
            owned_identity: Some(81),
            item_id: HEARTHSTONE,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        };
        sim.bag_items.insert((0, 3), hearthstone);
        sim.container_actions.usable_items.insert(HEARTHSTONE);
        sim.container_actions.use_requests.clear();
    }
    run(&env, r#"click("/use Hearthstone")"#);
    let sim = env.state().borrow();
    let used: Vec<_> = sim
        .container_actions
        .use_requests
        .iter()
        .map(|request| (request.bag, request.slot, request.item_id))
        .collect();
    assert_eq!(used, [(0, 3, HEARTHSTONE)]);
    assert!(sim.casting.is_none(), "an item name casts no spell");
}

#[test]
fn startattack_and_stopattack_lines_change_the_attack() {
    let env = macro_env();
    run(
        &env,
        r#"A_Admin.SetTarget("Creature", 20, 1, true) click("/startattack")"#,
    );
    assert_eq!(casting_name(&env).as_deref(), Some("Auto Attack"));
    run(&env, r#"click("/stopattack")"#);
    assert_eq!(casting_name(&env), None);
}

#[test]
fn click_line_clicks_the_named_button() {
    let env = macro_env();
    run(
        &env,
        r#"
        local clicks = 0
        local other = CreateFrame("Button", "MacroClickTarget", UIParent)
        other:SetScript("OnClick", function() clicks = clicks + 1 end)
        click("/click MacroClickTarget")
        assert(clicks == 1, clicks)
        "#,
    );
}

/// Creates the macro `Stored` and a button whose `macro` attribute names it.
const STORED_MACRO: &str = r#"
    stored = CreateMacro("Stored", "INV_Misc_QuestionMark", "/target player\n/stopmacro\n/cleartarget")
    storedButton = CreateFrame("Button", "StoredMacroButton", UIParent,
        "SecureActionButtonTemplate")
    storedButton:SetAttribute("type", "macro")
    storedButton:SetAttribute("macro", "Stored")
"#;

#[test]
fn a_macro_button_runs_a_stored_macro_until_stopmacro() {
    let env = macro_env();
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        for _, macro in ipairs({ stored, "Stored" }) do
            lines = {}
            ClearTarget()
            storedButton:SetAttribute("macro", macro)
            storedButton:Click("LeftButton")
            assert(#errors == 0, errors[1])
            assert(UnitIsUnit("target", "player"))
            assert(#lines == 2 and lines[2] == "/stopmacro", #lines)
        end
        "#,
    );
}

/// INFERRED: `/stopmacro` ends only the macro that has the line.
#[test]
fn a_click_line_runs_another_macro_and_then_continues() {
    let env = macro_env();
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        ClearTarget()
        click("/click StoredMacroButton\n/focus player\n/stopmacro\n/clearfocus")
        assert(UnitIsUnit("target", "player") and UnitIsUnit("focus", "player"))
        "#,
    );
}

#[test]
fn a_macro_on_an_action_slot_runs_its_body() {
    let env = macro_env();
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        ClearTarget()
        PickupMacro(stored)
        PlaceAction(1)
        ClearCursor()
        UseAction(1)
        assert(#errors == 0, errors[1])
        assert(UnitIsUnit("target", "player") and #lines == 2)
        "#,
    );
}

#[test]
fn a_tainted_caller_does_not_run_a_stored_macro() {
    let env = macro_env();
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        ClearTarget()
        debug.setstacktaint("StoredMacroAddon")
        RunMacro("Stored", "LeftButton")
        debug.setstacktaint(nil)
        assert(#lines == 0 and not UnitExists("target"))
        assert(#refused == 1 and refused[1] == "StoredMacroAddon:RunMacro()", refused[1])
        "#,
    );
}

#[test]
fn pet_and_party_target_lines_reach_the_shared_models() {
    let env = macro_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
        sim.party_group_active = true;
    }
    run(
        &env,
        r#"
        ClearTarget()
        click("/petfollow\n/targetparty")
        assert(#lines == 2 and UnitExists("target") and not UnitIsUnit("target", "player"))
        "#,
    );
    assert!(matches!(
        env.state().borrow().pet.order,
        Some(PetOrder::Follow)
    ));
}

#[test]
fn comment_and_empty_lines_send_nothing() {
    let env = macro_env();
    run(
        &env,
        r#"
        ClearTarget()
        click('#showtooltip Flash of Light\n\n- note\n/target player')
        assert(#lines == 1 and lines[1] == "/target player", lines[1])
        assert(UnitIsUnit("target", "player"))
        "#,
    );
}

/// `FrameXML/ChatFrame.lua:4105` shows the help text only for an edit box with a chat frame.
/// `MacroEditBox` has none.
#[test]
fn an_unknown_command_gives_help_in_the_chat_edit_box_only() {
    let env = macro_env();
    run(
        &env,
        r#"
        local help = 0
        ChatFrame1.AddMessage = function(_, text)
            if text == HELP_TEXT_SIMPLE then help = help + 1 end
        end
        assert(HELP_TEXT_SIMPLE)
        click("/nosuchcommand now")
        assert(#lines == 1 and help == 0, help)

        ChatFrame1EditBox:SetText("/nosuchcommand now")
        ChatEdit_SendText(ChatFrame1EditBox)
        assert(help == 1 and #errors == 0 and #chat == 0, errors[1])
        "#,
    );
}

#[test]
fn a_tainted_caller_sends_no_line() {
    let env = macro_env();
    run(
        &env,
        r#"
        debug.setstacktaint("MacroTextAddon")
        RunMacroText("/cast Flash of Light", "LeftButton")
        UseItemByName("Hearthstone")
        debug.setstacktaint(nil)
        assert(#lines == 0)
        assert(table.concat(refused, " ")
            == "MacroTextAddon:RunMacroText() MacroTextAddon:UseItemByName()",
            table.concat(refused, " "))
        "#,
    );
    assert_eq!(casting_name(&env), None);
}
