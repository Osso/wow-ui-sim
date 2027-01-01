//! Each kind of protected call: combat lockdown, input scope and policy, and the place of the
//! check before or after the arguments. See `docs/specs/protected-globals.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// `Addon(code)` runs `code` as add-on code: the number of returns and the reports.
/// `Reports` holds `EVENT|origin|function`, and each `CVAR_UPDATE`.
const HARNESS: &str = r#"
    Reports = {}
    local listener = CreateFrame('Frame')
    for _, event in ipairs({ 'ADDON_ACTION_BLOCKED', 'ADDON_ACTION_FORBIDDEN', 'CVAR_UPDATE',
        'MACRO_ACTION_BLOCKED', 'MACRO_ACTION_FORBIDDEN' }) do
        listener:RegisterEvent(event)
    end
    listener:SetScript('OnEvent', function(_, event, origin, name)
        table.insert(Reports, event .. '|' .. tostring(origin) .. '|' .. tostring(name))
    end)
    function Addon(code)
        local run = assert(loadstring(code))
        debug.setobjecttaint(run, 'KindAddon')
        Reports = {}
        local returns = select('#', run())
        return returns, table.concat(Reports, ';')
    end
    PlainFrame = CreateFrame('Frame')
    UseBagItem = C_Container and C_Container.UseContainerItem or UseContainerItem
"#;

fn env_in_combat(in_combat: bool) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(HARNESS).expect("install harness");
    env.state().borrow_mut().player.in_combat = in_combat;
    env
}

fn addon(env: &WowLuaEnv, code: &str) -> (i32, String) {
    env.eval(&format!("return Addon([==[{code}]==])"))
        .unwrap_or_else(|error| panic!("{code}: {error}"))
}

fn assert_blocked(env: &WowLuaEnv, code: &str, function: &str) {
    let report = format!("ADDON_ACTION_BLOCKED|KindAddon|{function}()");
    assert_eq!(addon(env, code), (0, report), "{code}");
}

/// Refused without arguments, at all times.
fn assert_forbidden(env: &WowLuaEnv, namespace: &str, name: &str) {
    let report = format!("ADDON_ACTION_FORBIDDEN|KindAddon|{name}()");
    let code = format!("return {namespace}{name}()");
    assert_eq!(addon(env, &code), (0, report), "{code}");
}

fn assert_no_report(env: &WowLuaEnv, code: &str) {
    assert_eq!(addon(env, code).1, "", "{code}");
}

/// A key gives the command that a file declared (stock `Blizzard_FrameXML/Bindings.xml`).
const JUMP: &str = r#"<Binding name="JUMP">return</Binding>"#;

const LOCKDOWN_CALLS: &[(&str, &str)] = &[
    ("return SetBinding('F9', 'JUMP')", "SetBinding"),
    ("return SetBindingClick('F9', 'X')", "SetBindingClick"),
    ("return SetBindingSpell('F9', 'X')", "SetBindingSpell"),
    ("return SetBindingItem('F9', 'X')", "SetBindingItem"),
    ("return SetBindingMacro('F9', 'X')", "SetBindingMacro"),
    (
        "return SetOverrideBinding(PlainFrame, false, 'F9', 'JUMP')",
        "SetOverrideBinding",
    ),
    (
        "return SetOverrideBindingClick(PlainFrame, false, 'F9', 'X')",
        "SetOverrideBindingClick",
    ),
    (
        "return ClearOverrideBindings(PlainFrame)",
        "ClearOverrideBindings",
    ),
    (
        "return C_PartyInfo.PromoteToLeader('Nobody')",
        "PromoteToLeader",
    ),
    #[cfg(feature = "client-wrath")]
    ("return PromoteToLeader('Nobody')", "PromoteToLeader"),
    (
        "return C_PartyInfo.SetEveryoneIsAssistant(true)",
        "SetEveryoneIsAssistant",
    ),
    ("return AutoEquipCursorItem()", "AutoEquipCursorItem"),
    ("return EquipCursorItem(16)", "EquipCursorItem"),
    ("return PickupAction(1)", "PickupAction"),
    #[cfg(not(feature = "client-wrath"))]
    ("return C_Spell.CancelSpellByID(1)", "CancelSpellByID"),
    #[cfg(modern_retail_api)]
    (
        "return C_UnitAuras.CancelAuraByInstanceID('player', 1)",
        "CancelAuraByInstanceID",
    ),
    #[cfg(modern_retail_api)]
    ("return UnitSetRole('player', 'TANK')", "UnitSetRole"),
    #[cfg(modern_retail_api)]
    (
        "return C_KeyBindings.ActivateBindingContext(0)",
        "ActivateBindingContext",
    ),
    ("return LoadBindings(1)", "LoadBindings"),
    ("return SaveBindings(1)", "SaveBindings"),
    ("return CreateMacro('A', 'B')", "CreateMacro"),
    ("return EditMacro(1, 'A')", "EditMacro"),
    ("return DeleteMacro(1)", "DeleteMacro"),
    ("return PickupInventoryItem(18)", "PickupInventoryItem"),
    (
        "return CheckInteractDistance('player', 1)",
        "CheckInteractDistance",
    ),
    ("return SetRaidSubgroup(1, 2)", "SetRaidSubgroup"),
    ("return SwapRaidSubgroup(1, 2)", "SwapRaidSubgroup"),
    ("return SetUIVisibility(false)", "SetUIVisibility"),
    // The global is a stock Lua function (`CvarUtil.lua`) that calls the member. No CVar of Wrath has the flag.
    #[cfg(not(feature = "client-wrath"))]
    ("return C_CVar.SetCVar('daltonize', '1')", "SetCVar"),
    (
        "return PlainFrame:SetPropagateKeyboardInput(true)",
        "SetPropagateKeyboardInput",
    ),
    (
        "return PlainFrame:SetPassThroughButtons('LeftButton')",
        "SetPassThroughButtons",
    ),
    #[cfg(not(feature = "client-wrath"))]
    ("return CancelSpellByName('Nothing')", "CancelSpellByName"),
    #[cfg(modern_retail_api)]
    ("return C_Map.OpenWorldMap()", "OpenWorldMap"),
    #[cfg(not(feature = "client-wrath"))]
    (
        "return SetMouselookOverrideBinding('F9', 'JUMP')",
        "SetMouselookOverrideBinding",
    ),
    #[cfg(not(feature = "client-wrath"))]
    (
        "return C_NamePlate.SetNamePlateSize(100, 20)",
        "SetNamePlateSize",
    ),
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    ("return C_PartyInfo.ConvertToParty()", "ConvertToParty"),
];

#[test]
fn the_combat_lockdown_blocks_addon_code_without_a_return_or_an_error() {
    let env = env_in_combat(true);
    for (code, function) in LOCKDOWN_CALLS {
        assert_blocked(&env, code, function);
    }
}

#[test]
fn outside_combat_the_same_calls_send_no_report() {
    for (code, _) in LOCKDOWN_CALLS {
        // An accepted CVar write sends its own event.
        if !code.contains("SetCVar") && !code.contains("Macro(") {
            assert_no_report(&env_in_combat(false), code);
        }
    }
}

#[test]
fn trusted_code_is_not_blocked_in_combat() {
    let env = env_in_combat(true);
    crate::common::declare_bindings(&env, JUMP);
    env.exec(
        r#"
        SetBinding('F9', 'JUMP')
        PlainFrame:SetPropagateKeyboardInput(true)
        assert(GetBindingAction('F9') == 'JUMP' and PlainFrame:GetPropagateKeyboardInput())
        assert(#Reports == 0, Reports[1])
        "#,
    )
    .unwrap();
}

#[test]
fn a_blocked_call_changes_nothing() {
    let env = env_in_combat(false);
    crate::common::declare_bindings(&env, JUMP);
    // No CVar of Wrath has the combat flag.
    let cvar = if cfg!(feature = "client-wrath") {
        "1"
    } else {
        "0"
    };
    env.exec("SetBinding('F9', 'JUMP') SetCVar('daltonize', '0') SetUIVisibility(true)")
        .unwrap();
    env.state().borrow_mut().player.in_combat = true;
    for code in [
        "SetBinding('F9')",
        "LoadBindings(0)",
        "SetCVar('daltonize', '1')",
        "SetUIVisibility(false)",
        "PlainFrame:SetPropagateKeyboardInput(true)",
    ] {
        addon(&env, code);
    }
    env.exec(&format!(
        r#"
        assert(GetBindingAction('F9') == 'JUMP', 'binding')
        assert(GetCVar('daltonize') == '{cvar}', 'CVar')
        assert(UIParent:IsShown(), 'UI visibility')
        assert(not PlainFrame:GetPropagateKeyboardInput(), 'propagation')
        "#
    ))
    .unwrap();
}

/// The flags come from the capture of the client; Wrath has none.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_flags_of_a_cvar_refuse_its_writes() {
    let env = env_in_combat(true);
    // (name, refused in combat)
    for (name, is_secure) in [
        ("nameplateOverlapV", true),
        ("showPartyPets", true),
        ("nameplateShowEnemies", false),
    ] {
        let (_, reports) = addon(&env, &format!("return C_CVar.SetCVar('{name}', '7')"));
        let blocked = reports == "ADDON_ACTION_BLOCKED|KindAddon|SetCVar()";
        assert_eq!(blocked, is_secure, "{name}: {reports}");
    }
    // A read-only and a locked name: no result, no write and no report, for each caller.
    for name in ["serverAlert", "guildNewsFilter"] {
        env.exec(&format!(
            r#"
            local before = C_CVar.GetCVar('{name}')
            Reports = {{}}
            assert(select('#', C_CVar.SetCVar('{name}', '77')) == 0)
            assert(select('#', C_CVar.SetCVarBitfield('{name}', 1, true)) == 0)
            assert(C_CVar.GetCVar('{name}') == before and #Reports == 0, Reports[1])
            "#
        ))
        .unwrap();
        let write = format!("return C_CVar.SetCVar('{name}', '77')");
        assert_eq!(addon(&env, &write), (0, String::new()), "{name}");
    }
}

/// Clean-room answer 432: the source of a macro or a script is empty.
#[test]
fn the_report_of_a_script_names_only_the_function() {
    let env = env_in_combat(true);
    let reports = |script: &str| -> String {
        env.eval(&format!(
            "Reports = {{}} RunScript([==[{script}]==]) return table.concat(Reports, ';')"
        ))
        .unwrap_or_else(|error| panic!("{script}: {error}"))
    };
    assert_eq!(
        reports("DeleteMacro(1)"),
        "MACRO_ACTION_BLOCKED|DeleteMacro()|nil"
    );
    assert_eq!(
        reports("AttackTarget()"),
        "MACRO_ACTION_FORBIDDEN|AttackTarget()|nil"
    );
    env.exec("CreateFrame('Frame', 'SecureBox') A_Admin.SetFrameProtected('SecureBox', true)")
        .unwrap();
    assert_eq!(
        reports("SecureBox:Hide()"),
        "MACRO_ACTION_BLOCKED|SecureBox:Hide()|nil"
    );
    // The text of an add-on keeps a source of its own.
    let (_, report) = addon(&env, "RunScript('DeleteMacro(1)')");
    assert!(report.starts_with("ADDON_ACTION_BLOCKED|"), "{report}");
    env.exec("RunScript('ScriptSecure = issecure()') assert(not ScriptSecure and issecure())")
        .expect("the source of the script does not stay with its caller");
}

#[test]
fn the_check_comes_before_or_after_the_arguments() {
    let env = env_in_combat(true);
    assert_blocked(&env, "return DeleteMacro({})", "DeleteMacro");
    #[cfg(modern_retail_api)]
    assert_blocked(&env, "return C_Map.OpenWorldMap({})", "OpenWorldMap");
    assert_blocked(
        &env,
        "return PlainFrame.SetPropagateKeyboardInput({}, 1)",
        "SetPropagateKeyboardInput",
    );
    assert_blocked(
        &env,
        "return PlainFrame.SetPassThroughButtons({}, 1)",
        "SetPassThroughButtons",
    );
    assert_eq!(addon(&env, "return SetBinding('')"), (1, String::new()));
    assert_eq!(
        addon(&env, "return pcall(CheckInteractDistance)").1,
        "",
        "the argument error comes first"
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_mouse_look_binding_reads_its_key_before_the_combat_check() {
    let env = env_in_combat(true);
    let code = "return pcall(SetMouselookOverrideBinding, {}, 'JUMP')";
    assert_eq!(addon(&env, code), (2, String::new()));
}

#[cfg(feature = "client-mists")]
#[test]
fn addon_code_does_not_join_a_world_battle() {
    let env = env_in_combat(false);
    let code = "return JoinWorldPVPQueue(false, false, 1)";
    let report = "ADDON_ACTION_FORBIDDEN|KindAddon|JoinWorldPVPQueue()";
    assert_eq!(addon(&env, code), (0, report.to_string()));
    let is_queued = "return GetWorldPVPQueueStatus(1) == 'queued'";
    assert!(!env.eval::<bool>(is_queued).unwrap());
    env.exec("JoinWorldPVPQueue(false, false, 1)").unwrap();
    assert!(env.eval::<bool>(is_queued).unwrap());
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
#[test]
fn nobody_changes_the_specialization_in_combat() {
    let env = env_in_combat(true);
    let is_mists = cfg!(feature = "client-mists");
    env.exec(&format!("IsMists = {is_mists}")).unwrap();
    let errors = env
        .eval::<i32>(
            r#"
            local errors = 0
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('UI_ERROR_MESSAGE')
            listener:SetScript('OnEvent', function(_, _, _, message)
                if message == ERR_AFFECTING_COMBAT then errors = errors + 1 end
            end)
            ChangeSpec = C_SpecializationInfo.SetSpecialization
            if IsMists then ChangeSpec = SetSpecialization end
            -- Each class of Forever has one specialization.
            local target = GetNumSpecializations() > 1 and C_SpecializationInfo.GetSpecialization() == 1 and 2 or 1
            assert(select('#', ChangeSpec(target)) == (IsMists and 0 or 1))
            assert(not ChangeSpec(target))
            return errors
            "#,
        )
        .unwrap();
    assert_eq!(errors, 2);
    let code = "return ChangeSpec(1)";
    assert_no_report(&env, code);
    let sim = env.state().borrow();
    assert_eq!(sim.player.pending_spec_change, None);
    assert!(sim.casting.is_none());
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_housing_cart_actions_refuse_addon_code_before_their_arguments() {
    let env = env_in_combat(false);
    for action in ["AddToCart", "ClearCart", "RemoveFromCart", "ViewInStore"] {
        assert_forbidden(
            &env,
            "C_HousingCatalog.",
            &format!("HousingMarketAction{action}"),
        );
    }
}

/// (namespace, function), refused without arguments, with and without an input.
const FORBIDDEN_CALLS: &[(&str, &str)] = &[
    ("C_PvP.", "JoinBattlefield"),
    ("C_Macro.", "RunMacroText"),
    ("", "DropCursorMoney"),
    ("", "PickupPlayerMoney"),
    #[cfg(feature = "client-wrath")]
    ("", "JoinBattlefield"),
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    ("", "JoinArena"),
    #[cfg(modern_retail_api)]
    ("", "JoinRatedSoloShuffle"),
    #[cfg(modern_retail_api)]
    ("C_PvP.", "JoinRatedBGBlitz"),
    #[cfg(modern_retail_api)]
    ("C_PetInfo.", "PetAssistMode"),
    #[cfg(modern_retail_api)]
    ("C_Housing.", "TeleportHome"),
    #[cfg(modern_retail_api)]
    ("C_Housing.", "VisitHouse"),
    #[cfg(modern_retail_api)]
    ("C_HousingCatalog.", "HousingMarketActionViewBundle"),
    #[cfg(modern_retail_api)]
    ("C_Bank.", "PurchaseBankTab"),
    #[cfg(modern_retail_api)]
    ("C_PaperDollInfo.", "CancelTemporaryEnchantment"),
    #[cfg(modern_retail_api)]
    ("", "ReportPlayerIsPVPAFK"),
    #[cfg(feature = "client-wowforever")]
    ("", "ToggleSit"),
];

#[test]
fn some_calls_are_never_for_addon_code() {
    let env = env_in_combat(false);
    env.state().borrow_mut().mouse_buttons.input_scope = true;
    for (namespace, name) in FORBIDDEN_CALLS {
        assert_forbidden(&env, namespace, name);
    }
}

/// (namespace, function), refused without arguments when no input runs.
const INPUT_CALLS: &[(&str, &str)] = &[
    ("C_PartyInfo.", "UninviteUnit"),
    // Retail, PTR and Forever have only the function of `C_PartyInfo` in the client.
    #[cfg(not(modern_retail_api))]
    ("", "UninviteUnit"),
    ("C_LFGList.", "Search"),
    ("C_LFGList.", "CreateListing"),
    ("C_LFGList.", "UpdateListing"),
    #[cfg(feature = "client-wrath")]
    ("", "SendWho"),
    #[cfg(feature = "client-wrath")]
    ("", "CalendarAddEvent"),
    #[cfg(feature = "client-wrath")]
    ("", "CalendarUpdateEvent"),
    #[cfg(not(feature = "client-wrath"))]
    ("C_FriendList.", "SendWho"),
    #[cfg(not(feature = "client-wrath"))]
    ("C_Calendar.", "AddEvent"),
    #[cfg(not(feature = "client-wrath"))]
    ("C_Calendar.", "UpdateEvent"),
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    ("C_AuctionHouse.", "PlaceBid"),
    #[cfg(ptr_forever_api)]
    ("C_Item.", "DeleteItem"),
    #[cfg(ptr_forever_api)]
    ("C_Item.", "ConfirmDeleteItem"),
];

#[test]
fn some_calls_of_addon_code_need_an_input() {
    let env = env_in_combat(false);
    for (namespace, name) in INPUT_CALLS {
        let call = format!("return pcall({namespace}{name})");
        assert_blocked(&env, &format!("return {namespace}{name}()"), name);
        env.state().borrow_mut().mouse_buttons.input_scope = true;
        assert_no_report(&env, &call);
        env.state().borrow_mut().mouse_buttons.input_scope = false;
    }
}

/// Clean room answer 632.
#[cfg(feature = "client-ptr")]
#[test]
fn two_items_cannot_be_deleted() {
    env_in_combat(false)
        .exec(
            r#"
            local events = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("DELETE_ITEM_CONFIRM")
            frame:RegisterEvent("UI_ERROR_MESSAGE")
            frame:SetScript("OnEvent", function(_, event, first, text)
                events[#events + 1] = event == "UI_ERROR_MESSAGE" and text or event
            end)
            local function delete(item)
                A_Admin.ClearBags()
                A_Admin.AddBagItem(0, 1, item, 1)
                events = {}
                C_Item.ConfirmDeleteItem(C_Item.GetItemGUID({ bagID = 0, slotIndex = 1 }))
                return table.concat(events, ";")
            end
            assert(delete(122270) == ERR_ITEM_CANT_BE_DESTROYED, "token")
            assert(delete(122284) == ERR_ITEM_CANT_BE_DESTROYED, "second token")
            assert(delete(6948) == "DELETE_ITEM_CONFIRM", "another item")
            C_Item.DeleteItem(C_Item.GetItemGUID({ bagID = 0, slotIndex = 1 }))
            assert(C_Container.GetContainerItemID(0, 1) == nil, "the item is deleted")
            "#,
        )
        .unwrap();
}

#[cfg(chat_lockdown_api)]
const CHAT_CALLS: &[(&str, &str)] = &[
    ("C_ChatInfo.", "SendChatMessage"),
    ("C_ChatInfo.", "PerformEmote"),
    ("C_PartyInfo.", "DoCountdown"),
    ("C_PartyInfo.", "DoReadyCheck"),
    ("C_PartyInfo.", "SetLootMethod"),
    ("C_BattleNet.", "SetAFK"),
    ("C_BattleNet.", "SetDND"),
    #[cfg(modern_retail_api)]
    ("C_PartyInfo.", "SetRestrictPings"),
];

/// Without arguments: the refusal comes before their check.
#[cfg(chat_lockdown_api)]
fn assert_chat_calls(env: &WowLuaEnv, refused: bool) {
    for (namespace, name) in CHAT_CALLS {
        if refused {
            assert_blocked(env, &format!("return {namespace}{name}()"), name);
        } else {
            assert_no_report(env, &format!("return pcall({namespace}{name})"));
        }
    }
}

#[cfg(chat_lockdown_api)]
#[test]
fn chat_calls_are_refused_only_while_the_chat_restriction_is_active() {
    let env = env_in_combat(true);
    let set = |encounter: bool, map: u32| {
        env.exec(&format!(
            "A_Admin.SetRestrictionContext({encounter}, 0, 0, {map}, 0, true)"
        ))
        .unwrap();
    };
    env.set_native_cvar("addonChatRestrictionsEnabled", "1")
        .unwrap();
    assert_chat_calls(&env, false);
    set(false, 1);
    assert_chat_calls(&env, false);
    set(true, 0);
    assert_chat_calls(&env, false);
    set(true, 1);
    assert_chat_calls(&env, true);
    env.exec("assert(C_ChatInfo.InChatMessagingLockdown()) C_ChatInfo.SendChatMessage('hi')")
        .expect("trusted code sends");
    env.set_native_cvar("addonChatRestrictionsEnabled", "0")
        .unwrap();
    assert_chat_calls(&env, false);
    env.exec("SetCVar('addonChatRestrictionsForced', '1')")
        .unwrap();
    assert_chat_calls(&env, true);
}

/// Era and Anniversary have no pet collection: `Blizzard_Collections` has no TOC for them.
#[cfg(collections_api)]
#[test]
fn a_random_pet_is_refused_in_combat_only_when_there_is_one() {
    let env = env_in_combat(true);
    let summon = "return C_PetJournal.SummonRandomPet()";
    assert_blocked(&env, summon, "SummonRandomPet");
    env.state().borrow_mut().world.pets.clear();
    assert_no_report(&env, summon);
}

#[cfg(feature = "client-mists")]
#[test]
fn talent_calls_have_no_combat_refusal() {
    let env = env_in_combat(true);
    for name in ["LearnTalents", "RemoveTalent"] {
        assert_no_report(&env, &format!("return pcall({name}, 1)"));
    }
}

/// The client refuses these in a state that the simulator does not have.
const POLICY_CALLS: &[&str] = &[
    "C_FriendList.AddFriend('Nobody')",
    #[cfg(modern_retail_api)]
    "ClearRaidMarker(1)",
    #[cfg(modern_retail_api)]
    "RemoveRaidTargets()",
];

#[test]
fn a_call_with_an_unknown_condition_is_not_refused_in_combat() {
    let env = env_in_combat(true);
    for call in POLICY_CALLS {
        assert_no_report(&env, &format!("return pcall(function() {call} end)"));
    }
}

#[test]
fn addon_code_does_not_use_an_item_but_its_name_is_read_first() {
    let env = env_in_combat(false);
    env.exec(
        "UseByName = C_Item and C_Item.UseItemByName or UseItemByName
        A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 6948) A_Admin.AddBagItem(0, 2, 25)",
    )
    .unwrap();
    env.state().borrow_mut().mouse_buttons.input_scope = true;
    let report = "ADDON_ACTION_FORBIDDEN|KindAddon|UseByName()";
    assert_eq!(addon(&env, "return UseByName(6948)"), (0, report.into()));
    assert!(env.state().borrow().casting.is_none());
    assert_eq!(addon(&env, "return pcall(UseByName)").1, "");
    assert_no_report(&env, "return UseByName(25)");
    env.exec("UseByName(6948)").unwrap();
    assert!(env.state().borrow().casting.is_some());
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn addon_code_does_not_confirm_the_use_of_a_pending_item() {
    let env = env_in_combat(false);
    env.exec("A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 6948)")
        .unwrap();
    assert_no_report(&env, "return C_Item.ConfirmOnUse()");
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.get_mut(&(0, 1)).unwrap().owned_identity = Some(61);
        sim.pending_item_use = Some(61);
    }
    assert_forbidden(&env, "C_Item.", "ConfirmOnUse");
    assert!(env.state().borrow().casting.is_none());
}

/// Both methods check the frame of the call and not the frame of its anchor (answer 630).
#[test]
fn an_addon_frame_on_a_protected_frame_changes_in_combat() {
    let env = env_in_combat(false);
    env.exec(
        "CreateFrame('Button', 'ProtectedAnchor', UIParent)
        A_Admin.SetFrameProtected('ProtectedAnchor', true)
        PlainFrame:SetPoint('CENTER', ProtectedAnchor, 'CENTER', 1, 2)",
    )
    .unwrap();
    env.state().borrow_mut().player.in_combat = true;
    assert_no_report(
        &env,
        "PlainFrame:SetWidth(37) PlainFrame:AdjustPointsOffset(3, 4)",
    );
    let changed: String = env
        .eval("local _, _, _, x, y = PlainFrame:GetPoint() return PlainFrame:GetWidth() .. ' ' .. x .. ' ' .. y")
        .unwrap();
    assert_eq!(changed, "37 4 6");
}

/// Answers 368 and 630.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn addon_code_does_not_see_the_private_aura_functions() {
    let env = env_in_combat(false);
    let public = "return C_UnitAurasPrivate == nil and _G.C_UnitAurasPrivate == nil";
    assert!(env.eval::<bool>(public).unwrap());
    let secure = "return type(__secureenv.C_UnitAurasPrivate.GetAllPrivateAuras) == 'function'";
    assert!(env.eval::<bool>(secure).unwrap());
}

/// Taint alone is no reason to refuse the sound calls (answer 630).
#[cfg(not(feature = "client-wrath"))]
#[test]
fn addon_code_adds_an_aura_sound_in_combat() {
    let env = env_in_combat(true);
    env.exec("Sound = { unitToken = 'player', spellID = 1001, soundFileID = 11 }")
        .unwrap();
    let mut calls = vec!["C_UnitAuras.AddPrivateAuraAppliedSound(Sound)"];
    if cfg!(modern_retail_api) {
        calls.push("C_UnitAuras.AddAuraSound(0, Sound)");
    }
    for call in calls {
        assert_no_report(&env, &format!("SoundID = {call}"));
        assert!(
            env.eval::<bool>("return type(SoundID) == 'number'")
                .unwrap(),
            "{call}"
        );
    }
}

/// A secure-only function that add-on code got by another way.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_private_aura_function_refuses_addon_code_that_has_it() {
    let env = env_in_combat(false);
    let (namespace, name) = if cfg!(classic_client_api) {
        ("C_UnitAurasPrivate", "GetAuraAppliedSoundsForSpell")
    } else {
        ("C_TooltipInfo", "GetUnitPrivateAura")
    };
    env.exec(&format!("{name} = __secureenv.{namespace}.{name}"))
        .unwrap();
    assert_forbidden(&env, "", name);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn addon_code_does_not_read_the_realm_selection() {
    let env = env_in_combat(false);
    let name = "IsRealmlessRealmSelectionEnabled";
    assert_forbidden(&env, "C_CharacterServices.", name);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_spell_of_the_world_map_button_needs_an_input() {
    let env = env_in_combat(false);
    let name = "UseWorldMapActionButtonSpellOnQuest";
    assert_blocked(&env, &format!("return {name}()"), name);
}

#[test]
fn only_worn_slots_are_blocked() {
    let env = env_in_combat(true);
    assert_blocked(&env, "return PickupInventoryItem(1)", "PickupInventoryItem");
    assert_no_report(&env, "return PickupInventoryItem(19)");
}

/// The sword is bound on all clients, so no question comes before it is worn.
const WELL_USED_SWORD: i32 = 1008;

fn carry_only_a_sword(env: &WowLuaEnv) {
    env.exec(&format!(
        "A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, {WELL_USED_SWORD})"
    ))
    .unwrap();
    env.state().borrow_mut().player.equipped_items.clear();
}

#[test]
fn a_bag_item_is_not_equipped_by_addon_code_in_combat() {
    let env = env_in_combat(true);
    carry_only_a_sword(&env);
    let worn = "return GetInventoryItemID('player', 16)";
    assert_blocked(&env, "return UseBagItem(0, 1)", "UseBagItem");
    assert_eq!(env.eval::<Option<i32>>(worn).unwrap(), None);
    env.exec("UseBagItem(0, 1)").unwrap();
    assert_eq!(
        env.eval::<Option<i32>>(worn).unwrap(),
        Some(WELL_USED_SWORD)
    );
}

#[test]
fn an_item_is_not_equipped_by_name_by_addon_code_in_combat() {
    let env = env_in_combat(true);
    carry_only_a_sword(&env);
    env.exec("EquipByName = C_Item and C_Item.EquipItemByName or EquipItemByName")
        .unwrap();
    let worn = "return GetInventoryItemID('player', 16)";
    assert_blocked(&env, "return EquipByName(1008, 16)", "EquipByName");
    assert!(!env.eval::<bool>("return CursorHasItem()").unwrap());
    assert_blocked(&env, "return EquipByName(1008)", "EquipByName");
    assert!(
        env.eval::<bool>("return CursorHasItem()").unwrap(),
        "the refused item stays on the cursor"
    );
    assert_eq!(env.eval::<Option<i32>>(worn).unwrap(), None);
    env.exec("ClearCursor() EquipByName(1008)").unwrap();
    assert_eq!(
        env.eval::<Option<i32>>(worn).unwrap(),
        Some(WELL_USED_SWORD)
    );
}

#[test]
fn a_range_check_of_an_enemy_is_not_blocked() {
    let env = env_in_combat(true);
    env.exec("TargetUnit('enemy1') assert(UnitIsEnemy('player', 'target'))")
        .unwrap();
    let check = "return CheckInteractDistance('target', 1)";
    assert_eq!(addon(&env, check), (1, String::new()));
    let missing = "return CheckInteractDistance('focus', 1)";
    assert_eq!(addon(&env, missing), (1, String::new()));
}

#[test]
fn an_item_range_check_is_blocked_for_a_friend_only() {
    let env = env_in_combat(true);
    env.exec("TargetUnit('enemy1')").unwrap();
    env.exec("ItemInRange = C_Item and C_Item.IsItemInRange or IsItemInRange")
        .unwrap();
    let enemy = "return ItemInRange(25, 'target')";
    assert_eq!(addon(&env, enemy), (1, String::new()));
    let friend = "assert(ItemInRange(25, 'player') == nil) return ItemInRange(25, 'player')";
    let report = "ADDON_ACTION_BLOCKED|KindAddon|ItemInRange()";
    assert_eq!(addon(&env, friend), (1, format!("{report};{report}")));
}

#[test]
fn a_handler_of_the_report_can_call_the_function_again() {
    let env = env_in_combat(true);
    addon(
        &env,
        r#"
        local again = CreateFrame('Frame')
        again:RegisterEvent('ADDON_ACTION_BLOCKED')
        again:SetScript('OnEvent', function() DeleteMacro(1) end)
        "#,
    );
    assert_blocked(&env, "return DeleteMacro(1)", "DeleteMacro");
}

/// `ReloadButton` asks for a reload in its click, with add-on code.
fn env_with_reload_button() -> WowLuaEnv {
    let env = env_in_combat(false);
    env.state().borrow_mut().in_world = true;
    addon(
        &env,
        r#"
        local button = CreateFrame('Button', 'ReloadButton', UIParent)
        button:SetSize(20, 20)
        button:SetPoint('CENTER')
        button:SetScript('OnClick', function() C_UI.Reload() end)
        "#,
    );
    env
}

fn take_reload_request(env: &WowLuaEnv) -> bool {
    std::mem::take(&mut env.state().borrow_mut().ui_reload_requested)
}

fn reports(env: &WowLuaEnv) -> String {
    env.eval("local all = table.concat(Reports, ';') Reports = {} return all")
        .unwrap()
}

const BLOCKED_RELOAD: &str = "ADDON_ACTION_BLOCKED|KindAddon|Reload()";

#[test]
fn addon_code_reloads_only_in_the_scope_of_an_input() {
    let env = env_with_reload_button();
    assert_blocked(&env, "return C_UI.Reload()", "Reload");
    assert!(!take_reload_request(&env), "add-on code without an input");

    let id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("ReloadButton")
        .expect("button");
    reports(&env);
    env.send_click(id).unwrap();
    assert_eq!(reports(&env), "");
    assert!(take_reload_request(&env), "mouse click");

    env.exec("SetBindingClick('F9', 'ReloadButton')").unwrap();
    env.send_key_press("F9", None).unwrap();
    assert_eq!(reports(&env), "");
    assert!(take_reload_request(&env), "click binding");

    assert_blocked(&env, "return C_UI.Reload()", "Reload");
    assert!(!take_reload_request(&env), "the scope ends with the input");
}

#[test]
fn addon_code_deletes_one_item_for_each_input() {
    let env = env_with_reload_button();
    env.exec(
        r#"
        PickupBagItem = C_Container and C_Container.PickupContainerItem or PickupContainerItem
        A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 25) A_Admin.AddBagItem(0, 2, 25)
        PickupBagItem(0, 1)
        "#,
    )
    .unwrap();
    assert_blocked(&env, "return DeleteCursorItem()", "DeleteCursorItem");
    assert!(env.eval::<bool>("return CursorHasItem()").unwrap());

    addon(
        &env,
        r#"
        ReloadButton:SetScript('PreClick', function() DeleteCursorItem() end)
        ReloadButton:SetScript('OnClick', function()
            PickupBagItem(0, 2)
            DeleteCursorItem()
        end)
        "#,
    );
    reports(&env);
    let id = env.state().borrow().widgets.get_id_by_name("ReloadButton");
    env.send_click(id.expect("button")).unwrap();
    assert_eq!(
        reports(&env),
        "ADDON_ACTION_BLOCKED|KindAddon|DeleteCursorItem()"
    );
    assert!(env.eval::<bool>("return CursorHasItem()").unwrap());
}

#[test]
fn a_click_from_lua_gives_no_input_scope() {
    let env = env_with_reload_button();
    assert_eq!(
        addon(&env, "ReloadButton:Click()"),
        (0, BLOCKED_RELOAD.into())
    );
    assert!(!take_reload_request(&env));
}

#[test]
fn a_later_script_has_no_input_scope() {
    let env = env_with_reload_button();
    addon(
        &env,
        r#"
        ReloadButton:SetScript('OnClick', function(self)
            self:SetScript('OnUpdate', function(self)
                self:SetScript('OnUpdate', nil)
                C_UI.Reload()
            end)
        end)
        "#,
    );
    let id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("ReloadButton")
        .expect("button");
    env.send_click(id).unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_eq!(reports(&env), BLOCKED_RELOAD);
    assert!(!take_reload_request(&env));
}

#[test]
fn trusted_code_and_the_glue_screens_reload_without_an_input() {
    let env = env_with_reload_button();
    env.exec("C_UI.Reload()").unwrap();
    assert!(take_reload_request(&env), "trusted code");
    env.state().borrow_mut().in_world = false;
    assert_no_report(&env, "return C_UI.Reload()");
    assert!(take_reload_request(&env), "outside the world");
}
