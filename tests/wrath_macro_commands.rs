//! Macro text of a secure button runs the slash commands of the original Wrath chat code.
//! See `docs/specs/macro-line-callback.md`.
#![cfg(feature = "client-wrath")]

use crate::common::{LockedEnv, action_bar_fixture::wrath_env, item_use::take_used};
use wow_ui_sim::c_api::item_spell::item_equip::EquipSource;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, EquippedItem, PetActionSlot, PetOrder};

const HEARTHSTONE: u32 = 6948;
const SKINNING_KNIFE: u32 = 7005;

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
fn castsequence_line_advances_after_the_cast() {
    let env = macro_env();
    run(
        &env,
        r#"
        A_Admin.SetManualClock(1000)
        sent, sequence = {}, "Flash of Light,Holy Light"
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("UNIT_SPELLCAST_SENT")
        watcher:SetScript("OnEvent", function(_, _, ...) sent[#sent + 1] = {...} end)
        click("/castsequence " .. sequence)
        click("/castsequence " .. sequence)
        assert(#sent == 1, "a pending spell is not cast again")
        assert(sent[1][1] == "player" and sent[1][2] == "Flash of Light" and sent[1][4] == nil)
        assert(QueryCastSequence(sequence) == 1)
        A_Admin.AdvanceTime(2)
        "#,
    );
    wow_ui_sim::lua_api::cast_completion::tick_casting(&env);
    run(
        &env,
        r#"
        assert(QueryCastSequence(sequence) == 2)
        click("/castsequence " .. sequence)
        "#,
    );
    assert_eq!(casting_name(&env).as_deref(), Some("Holy Light"));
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
    }
    run(&env, r#"click("/use Hearthstone")"#);
    assert_eq!(take_used(&env), Some((Some(0), 3)));
}

/// `click` fails for a Lua error. A name that no item has changes nothing.
#[test]
fn equip_line_with_an_unknown_name_does_nothing() {
    let env = macro_env();
    let equipped = env.state().borrow().player.equipped_items.len();
    run(
        &env,
        r#"click("/equip No Such Item") assert(not CursorHasItem())"#,
    );
    let sim = env.state().borrow();
    assert!(sim.item_equip.requests.is_empty());
    assert_eq!(sim.player.equipped_items.len(), equipped);
}

/// `SecureCmdItemParse` gives slot numbers as text (`FrameXML/ChatFrame.lua:987-1001`).
#[test]
fn equip_lines_request_the_named_item_or_slot() {
    let env = macro_env();
    for line in [
        "/equip Skinning Knife",
        "/equip 0 3",
        "/equipslot 16 Skinning Knife",
    ] {
        carry_knife(&env);
        run(&env, &format!(r#"click("{line}")"#));
        let sim = env.state().borrow();
        assert_eq!(
            sim.player.equipped_items[&16].item_id, SKINNING_KNIFE,
            "{line}"
        );
    }
    carry_knife(&env);
    run(
        &env,
        r#"
        click("/equip 0 4")
        click("/equip 16")
        "#,
    );
    let sim = env.state().borrow();
    let requests: Vec<_> = sim
        .item_equip
        .requests
        .iter()
        .map(|request| (request.item_id, request.source, request.destination))
        .collect();
    let source = EquipSource::Bag(0, 3);
    assert_eq!(
        requests,
        [
            (SKINNING_KNIFE, source, None),
            (SKINNING_KNIFE, source, None),
            (SKINNING_KNIFE, source, Some(16)),
        ],
        "an empty slot requests nothing"
    );
}

/// Put the knife back into its bag slot and empty the equipment.
fn carry_knife(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.bag_items.clear();
    sim.player.equipped_items.clear();
    let knife = BagItem {
        owned_identity: Some(91),
        item_id: SKINNING_KNIFE,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    };
    sim.bag_items.insert((0, 3), knife);
}

/// An item that is already equipped stays there.
#[test]
fn equip_line_with_a_full_slot_reads_its_link() {
    let env = macro_env();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.clear();
        let knife = EquippedItem {
            owned_identity: Some(92),
            item_id: SKINNING_KNIFE,
            hyperlink: None,
            applied_transmog: None,
        };
        sim.player.equipped_items.insert(16, knife);
    }
    run(
        &env,
        r#"
        assert(GetInventoryItemLink("player", "16"):find("item:7005"))
        click("/equip 16")
        assert(not pcall(EquipItemByName, nil), "only a macro line hides the argument error")
        "#,
    );
    assert!(env.state().borrow().item_equip.requests.is_empty());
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
/// `/secure` runs code without the taint of a macro. The text of `/run` has
/// it here (INFERRED, see `docs/specs/protected-globals.md`), so `/run` cannot start a macro.
const STORED_MACRO: &str = r#"
    SLASH_SECURE1 = "/secure"
    SlashCmdList.SECURE = function(code) assert(loadstring(code))() end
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

/// Clean room answer 113: VERIFIED on Mists and Retail, INFERRED here.
#[test]
fn a_click_line_does_not_run_another_macro_and_the_outer_macro_continues() {
    let env = macro_env();
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        ClearTarget()
        click("/click StoredMacroButton\n/focus player\n/stopmacro\n/clearfocus")
        assert(not UnitExists("target") and UnitIsUnit("focus", "player"))
        "#,
    );
}

#[test]
fn a_line_cannot_start_a_macro_while_a_macro_runs() {
    let env = macro_env();
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        PickupMacro(stored) PlaceAction(1) ClearCursor()
        CreateMacro("Loop", "INV_Misc_QuestionMark",
            '/secure runs = runs + 1 RunMacro("Loop")\n/secure runs = runs + 1 RunMacro("Loop")')
        ClearTarget()
        runs = 0
        RunMacro("Loop")
        assert(runs == 2 and #errors == 0, errors[1])
        for _, call in ipairs({
            'RunMacro("Stored")', 'RunMacroText("/target player")', 'UseAction(1)',
        }) do
            ClearFocus()
            click("/secure " .. call .. "\n/focus player")
            assert(not UnitExists("target") and UnitIsUnit("focus", "player"), call)
        end
        "#,
    );
}

/// `StopMacro` lifts the guard, so only the time limit ends these macros. The recursion goes to
/// the call depth limit of the Lua VM, so the test uses the stack size of the program.
#[test]
fn a_macro_that_restarts_itself_after_stopmacro_ends_at_the_time_limit() {
    std::thread::Builder::new()
        .stack_size(wow_ui_sim::stack::PROGRAM_STACK_BYTES)
        .spawn(check_macro_that_restarts_itself_after_stopmacro)
        .unwrap()
        .join()
        .expect("the recursion ends without an error of the test");
}

fn check_macro_that_restarts_itself_after_stopmacro() {
    let env = macro_env();
    env.set_script_watchdog_timeout_for_tests(std::time::Duration::from_millis(50));
    run(&env, STORED_MACRO);
    run(
        &env,
        r#"
        runs = 0
        CreateMacro("Loop", "INV_Misc_QuestionMark",
            '/secure runs = runs + 1 StopMacro() RunMacro("Loop") RunMacro("Loop")')
        CreateMacro("Endless", "INV_Misc_QuestionMark", '/run while true do end\n/target player')
        ClearTarget()
        RunMacro("Loop")
        assert(runs > 1 and #errors > 0)
        errors = {}
        local ok, message = pcall(RunMacro, "Endless")
        assert(not ok and tostring(message):find("script ran too long", 1, true), message)
        assert(#errors == 1 and errors[1]:find("script ran too long", 1, true), errors[1])
        assert(not UnitExists("target"))
        RunMacro("Stored")
        assert(UnitIsUnit("target", "player"), "the next macro has its own limit")
        "#,
    );
}

#[test]
fn a_target_line_reads_the_mouse_button_of_the_macro() {
    let env = macro_env();
    run(
        &env,
        r#"
        for button, matches in pairs({ LeftButton = false, RightButton = true }) do
            ClearTarget()
            RunMacroText("/target [btn:2] player", button)
            assert((UnitExists("target") and true or false) == matches, button)
        end
        assert(#errors == 0, errors[1])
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

/// `FrameXML/ChatFrame.lua:4089` gives the token and the rest of the line to `DoEmote`.
#[test]
fn an_emote_command_shows_its_text_in_the_chat_window() {
    let env = macro_env();
    run(
        &env,
        r#"
        local shown = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("CHAT_MSG_TEXT_EMOTE")
        watcher:SetScript("OnEvent", function(_, _, text) shown[#shown + 1] = text end)
        for _, command in ipairs({"/wave", "/dance"}) do
            ChatFrame1EditBox:SetText(command)
            ChatEdit_SendText(ChatFrame1EditBox)
        end
        assert(table.concat(shown, " ") == "You wave. You burst into dance.", table.concat(shown, " "))
        assert(#errors == 0 and #chat == 0, errors[1])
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

fn summon_pet(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    let stances = [
        "PET_MODE_PASSIVE",
        "PET_MODE_DEFENSIVE",
        "PET_MODE_AGGRESSIVE",
    ];
    for (index, stance) in stances.into_iter().enumerate() {
        sim.pet_actions[index] = PetActionSlot {
            has_action: true,
            name: Some(stance.into()),
            is_token: true,
            ..PetActionSlot::default()
        };
    }
}

#[test]
fn pet_stance_lines_change_the_stance_of_the_pet_bar() {
    let env = macro_env();
    run(
        &env,
        r#"click("/petaggressive") assert(#lines == 1, "no pet: no effect and no error")"#,
    );
    summon_pet(&env);
    run(
        &env,
        r#"
        local updates = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("PET_BAR_UPDATE")
        watcher:SetScript("OnEvent", function() updates = updates + 1 end)
        for index, command in ipairs({ "/petpassive", "/petdefensive", "/petaggressive" }) do
            click(command)
            assert(updates == index, updates)
            for slot = 1, 3 do
                local active = select(5, GetPetActionInfo(slot))
                assert((active and true or false) == (slot == index), command .. slot)
            end
        end
        "#,
    );
}

/// The dismiss entry of the original pet menu.
#[test]
fn the_pet_menu_requests_the_dismissal() {
    let env = macro_env();
    summon_pet(&env);
    run(
        &env,
        r#"
        assert(PetCanBeDismissed() and not PetCanBeAbandoned())
        UIDROPDOWNMENU_INIT_MENU = PetFrameDropDown
        UnitPopup_OnClick({ value = "PET_DISMISS" })
        "#,
    );
    assert!(env.state().borrow().pet.dismiss_requested);
}

/// The original menu code decides which entries of the pet menu are visible.
#[test]
fn the_pet_menu_offers_a_new_name_only_once() {
    let env = macro_env();
    summon_pet(&env);
    env.state().borrow_mut().pet.can_abandon = true;
    for can_rename in [false, true] {
        env.state().borrow_mut().pet.can_rename = can_rename;
        let shown: i32 = env
            .eval(
                r#"
                UIDROPDOWNMENU_MENU_LEVEL = 1
                UIDROPDOWNMENU_INIT_MENU = PetFrameDropDown
                PetFrameDropDown.which, PetFrameDropDown.unit = "PET", "pet"
                UnitPopup_HideButtons()
                for index, name in ipairs(UnitPopupMenus.PET) do
                    if name == "PET_RENAME" then return UnitPopupShown[1][index] end
                end
                "#,
            )
            .expect("original pet menu");
        assert_eq!(shown, i32::from(can_rename));
    }
}

/// Clicks an entry of the original pet menu and defines `confirm(which)` for its dialogs.
fn choose_pet_entry(env: &WowLuaEnv, entry: &str) {
    run(
        env,
        r#"
        function confirm(which)
            local dialog = assert(StaticPopup_FindVisible(which), which)
            _G[dialog:GetName() .. "Button1"]:Click()
        end
        UIDROPDOWNMENU_INIT_MENU = PetFrameDropDown
        PetFrameDropDown.which, PetFrameDropDown.unit = "PET", "pet"
        "#,
    );
    run(
        env,
        &format!(r#"UnitPopup_OnClick({{ value = "{entry}" }})"#),
    );
}

/// A visible pet that its owner can rename and abandon.
fn tame_pet(env: &WowLuaEnv) {
    summon_pet(env);
    {
        let mut sim = env.state().borrow_mut();
        sim.pet.can_abandon = true;
        sim.pet.can_rename = true;
    }
    env.fire_event("PET_UI_UPDATE").expect("pet frame update");
    run(env, "assert(PetFrame:IsShown())");
}

#[test]
fn the_rename_dialog_gives_the_pet_its_name_once() {
    let env = macro_env();
    tame_pet(&env);
    choose_pet_entry(&env, "PET_RENAME");
    run(
        &env,
        r#"
        StaticPopup_FindVisible("RENAME_PET").editBox:SetText("Rex")
        confirm("RENAME_PET")
        assert(UnitName("pet") ~= "Rex", "the second dialog is still open")
        confirm("PETRENAMECONFIRM")
        assert(#errors == 0, errors[1])
        assert(UnitName("pet") == "Rex" and PetName:GetText() == "Rex", PetName:GetText())
        assert(UnitName("player") ~= "Rex")
        assert(PetCanBeAbandoned() and not PetCanBeRenamed(), "no second rename")
        PetRename("Fang")
        assert(UnitName("pet") == "Rex")
        "#,
    );
}

#[test]
fn the_abandon_dialog_removes_the_pet() {
    let env = macro_env();
    tame_pet(&env);
    choose_pet_entry(&env, "PET_ABANDON");
    run(
        &env,
        r#"
        assert(UnitExists("pet"), "the dialog is still open")
        confirm("ABANDON_PET")
        assert(#errors == 0, errors[1])
        assert(not UnitExists("pet") and not UnitIsVisible("pet"))
        assert(not PetFrame:IsShown() and not PetHasActionBar())
        A_Admin.SetPetActionSlot(1, "Growl", "icon", 2649)
        assert(PetHasActionBar(), "the slots stay usable for the next pet")
        "#,
    );
}

#[test]
fn pet_autocast_lines_and_the_pet_book_change_one_action() {
    let env = macro_env();
    summon_pet(&env);
    run(
        &env,
        r#"
        A_Admin.SetPetActionSlot(4, "Growl", "icon", 2649)
        A_Admin.SetPetActionSlot(5, "Bite", "icon", 17253, true)
        A_Admin.SetWrathSpellBookSlot("pet", 1, 2649, "Growl", "Rank 1", "icon")
        local function growl() return select(2, GetSpellAutocast("Growl")) end
        local steps = {
            { "/petautocaston Growl", true }, { "/petautocaston Growl", true },
            { "/petautocasttoggle Growl", false }, { "/petautocasttoggle Growl", true },
            { "/petautocastoff Growl", false },
        }
        for _, step in ipairs(steps) do
            click(step[1])
            assert(growl() == step[2], step[1])
        end
        ToggleSpellAutocast(1, "pet")
        local allowed, enabled = GetSpellAutocast(1, "pet")
        assert(allowed and enabled and growl())
        click("/petautocaston Bite")
        allowed, enabled = GetSpellAutocast("Bite")
        assert(not allowed and not enabled, "an action without autocast does not change")
        "#,
    );
}

const TWO_BUFFS: &str = r#"
    A_Admin.ClearBuffs()
    A_Admin.AddBuff(1459, "Arcane Intellect", 135932, 60, 0)
    A_Admin.AddBuff(1243, "Power Word: Fortitude", 135987, 120, 0)
    updates = 0
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("UNIT_AURA")
    watcher:SetScript("OnEvent", function(_, _, unit)
        assert(unit == "player")
        updates = updates + 1
    end)
    function buffs()
        return (UnitBuff("player", 1) or "none") .. "," .. (UnitBuff("player", 2) or "none")
    end
"#;

#[test]
fn a_cancelaura_line_cancels_the_named_buff_and_rank() {
    let env = macro_env();
    run(&env, TWO_BUFFS);
    run(
        &env,
        r#"
        click("/cancelaura No Such Buff")
        click("/cancelaura Arcane Intellect(Rank 9)")
        assert(updates == 0 and buffs() == "Arcane Intellect,Power Word: Fortitude", buffs())
        click("/cancelaura Arcane Intellect(Rank 1)")
        assert(updates == 1 and buffs() == "Power Word: Fortitude,none", buffs())
        click("/cancelaura Power Word: Fortitude")
        assert(updates == 2 and buffs() == "none,none", buffs())
        "#,
    );
}

/// `FrameXML/SecureTemplates.lua:383-393`.
#[test]
fn a_cancelaura_button_cancels_the_buff_at_its_index() {
    let env = macro_env();
    run(&env, TWO_BUFFS);
    run(
        &env,
        r#"
        button:SetAttribute("type", "cancelaura")
        button:SetAttribute("unit", "player")
        button:SetAttribute("index", 2)
        button:Click("LeftButton")
        assert(#errors == 0, errors[1])
        assert(updates == 1 and buffs() == "Arcane Intellect,none", buffs())
        "#,
    );
}

#[test]
fn a_yield_line_declines_the_duel_request() {
    let env = macro_env();
    env.state().borrow_mut().pending_duel = Some("Rival".into());
    run(&env, r#"click("/yield")"#);
    assert!(env.state().borrow().pending_duel.is_none());
}

/// `/use 13` gives the slot to `UseInventoryItem` as text.
#[test]
fn use_line_uses_the_equipped_item_of_a_slot() {
    let env = macro_env();
    {
        let mut sim = env.state().borrow_mut();
        let trinket = EquippedItem {
            owned_identity: Some(82),
            item_id: HEARTHSTONE,
            hyperlink: None,
            applied_transmog: None,
        };
        sim.player.equipped_items.insert(13, trinket);
    }
    run(&env, r#"click("/use 14")"#);
    assert_eq!(take_used(&env), None, "the slot is empty");
    run(&env, r#"click("/use 13")"#);
    assert_eq!(take_used(&env), Some((None, 13)));
}

#[test]
fn a_tainted_caller_does_not_use_an_equipped_item_or_change_the_pet() {
    let env = macro_env();
    summon_pet(&env);
    run(
        &env,
        r#"
        debug.setstacktaint("PetAddon")
        PetDefensiveMode()
        UseInventoryItem(13)
        debug.setstacktaint(nil)
        assert(table.concat(refused, " ") == "PetAddon:PetDefensiveMode() PetAddon:UseInventoryItem()",
            table.concat(refused, " "))
        assert(not select(5, GetPetActionInfo(2)))
        "#,
    );
}
