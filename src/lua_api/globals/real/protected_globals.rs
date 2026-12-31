//! The functions that refuse a tainted caller, with the reason and the order of the check.
//! VERIFIED members: clean-room answer 554. The others follow the community API tags.

use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::utility_system_spell;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, registry_get, registry_set,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const SET_TABLE_SECURITY_USAGE: &str = "Usage: SetTableSecurityOption(table, option)";

/// Why a tainted call is refused. The marks of the API documentation (`HasRestrictions`)
/// are no reason. See `docs/specs/protected-globals.md`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// At all times.
    Always,
    /// During the combat lockdown.
    Lockdown,
    /// Outside the scripts and bindings that a key or a mouse button starts.
    InputScope,
    /// By state of the server or the account that the simulator does not model: never refused.
    Policy,
}

struct Rule {
    name: &'static str,
    kind: Kind,
    /// The refusal comes before the function reads its arguments. If not, the function itself
    /// asks `refused_inside` after the arguments that the client reads first.
    before_arguments: bool,
}

impl Rule {
    const fn new(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            before_arguments: true,
        }
    }

    const fn inside(mut self) -> Self {
        self.before_arguments = false;
        self
    }
}

const fn always(name: &'static str) -> Rule {
    Rule::new(name, Kind::Always)
}

const fn lockdown(name: &'static str) -> Rule {
    Rule::new(name, Kind::Lockdown)
}

/// The Retail handlers read the required names before their own check.
const fn guild_request(name: &'static str) -> Rule {
    let rule = always(name);
    if cfg!(all(feature = "client-retail", feature = "retail-12-1-5")) {
        rule.inside()
    } else {
        rule
    }
}

const RULES: &[Rule] = &[
    always("AssistUnit"),
    always("AttackTarget"),
    #[cfg(not(feature = "client-wrath"))]
    always("C_CharacterServices.AssignFCMDistribution"),
    #[cfg(ptr_forever_api)]
    always("C_CharacterServices.AssignHCTDistribution"),
    #[cfg(not(feature = "client-wrath"))]
    always("C_CharacterServices.AssignNameChangeDistribution"),
    always("C_CharacterServices.AssignPCTDistribution"),
    #[cfg(not(feature = "client-wrath"))]
    always("C_CharacterServices.AssignRaceOrFactionChangeDistribution"),
    always("C_CharacterServices.AssignUpgradeDistribution"),
    always("C_CharacterServices.GetActiveCharacterUpgradeBoostType"),
    always("C_CharacterServices.GetActiveClassTrialBoostType"),
    always("C_CharacterServices.GetAutomaticBoost"),
    always("C_CharacterServices.GetAutomaticBoostCharacter"),
    #[cfg(not(modern_retail_api))]
    always("C_CharacterServices.GetCharacterServiceDisplayData"),
    #[cfg(not(modern_retail_api))]
    always("C_CharacterServices.GetCharacterServiceDisplayDataByVASType"),
    #[cfg(not(feature = "retail-12-1-5"))]
    always("C_CharacterServices.GetCharacterServiceDisplayInfo"),
    #[cfg(not(modern_retail_api))]
    always("C_CharacterServices.GetVASDistributions"),
    #[cfg(not(modern_retail_api))]
    always("C_CharacterServices.HasRequiredBoostForClassTrial"),
    always("C_CharacterServices.HasRequiredBoostForUnrevoke"),
    #[cfg(feature = "client-wowforever")]
    always("C_CharacterServices.IsRealmlessRealmSelectionEnabled"),
    always("C_CharacterServices.SetAutomaticBoost"),
    always("C_CharacterServices.SetAutomaticBoostCharacter"),
    always("C_Club.CreateClub"),
    always("C_Club.KickMember"),
    always("C_Club.SetClubMemberNote"),
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    always("C_CovenantSanctumUI.DepositAnima"),
    always("C_Debug.DashboardIsEnabled"),
    always("C_Debug.GetAllPortLocsForMap"),
    always("C_Debug.GetMapDebugObjects"),
    always("C_Debug.TeleportToMapDebugObject"),
    always("C_Debug.TeleportToMapLocation"),
    guild_request("C_GuildInfo.Demote"),
    guild_request("C_GuildInfo.Disband"),
    always("C_GuildInfo.Leave"),
    always("C_GuildInfo.Promote"),
    guild_request("C_GuildInfo.SetLeader"),
    always("C_GuildInfo.SetNote"),
    always("C_GuildInfo.Uninvite"),
    #[cfg(modern_retail_api)]
    always("C_HousingCatalog.HousingMarketActionAddToCart"),
    #[cfg(modern_retail_api)]
    always("C_HousingCatalog.HousingMarketActionClearCart"),
    #[cfg(modern_retail_api)]
    always("C_HousingCatalog.HousingMarketActionRemoveFromCart"),
    #[cfg(modern_retail_api)]
    always("C_HousingCatalog.HousingMarketActionViewInStore"),
    always("C_Item.ConfirmBindOnUse"),
    always("C_Item.ConfirmNoRefundOnUse"),
    always("C_Item.UseItemByName"),
    always("C_ItemUpgrade.UpgradeItem"),
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    always("C_Macro.RunMacroText"),
    #[cfg(not(feature = "retail-12-1-5"))]
    always("C_MountJournal.ApplyMountEquipment"),
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    always("C_Ping.SendMacroPing"),
    #[cfg(not(feature = "client-wowforever"))]
    always("C_Ping.TogglePingListener"),
    #[cfg(modern_retail_api)]
    always("C_PetInfo.PetAssistMode"),
    #[cfg(modern_retail_api)]
    always("C_PvP.JoinRatedBGBlitz"),
    always("C_ReportSystem.SendReport"),
    always("CameraOrSelectOrMoveStart"),
    always("CameraOrSelectOrMoveStop"),
    always("CancelShapeshiftForm"),
    always("CastPetAction"),
    always("CastShapeshiftForm"),
    always("CastSpell"),
    always("CastSpellByID"),
    always("CastSpellByName"),
    always("ClearFocus"),
    always("ClearTarget"),
    always("ClickWorldMapActionButton"),
    always("CopyToClipboard"),
    always("DeleteGMTicket"),
    always("DestroyTotem"),
    always("FocusUnit"),
    always("ForceLogout"),
    always("ForceQuit"),
    always("GuildControlSetRank"),
    always("GuildControlSetRankFlag"),
    #[cfg(modern_retail_api)]
    always("JoinArena"),
    always("JoinRatedBattlefield"),
    #[cfg(modern_retail_api)]
    always("JoinRatedSoloShuffle"),
    #[cfg(feature = "client-mists")]
    always("JoinWorldPVPQueue"),
    always("LaunchURL"),
    always("Logout"),
    always("PetAggressiveMode"),
    always("PetAttack"),
    always("PetDefensiveMode"),
    always("PetFollow"),
    always("PetMoveTo"),
    always("PetPassiveMode"),
    always("PetWait"),
    always("PitchDownStart"),
    always("PitchDownStop"),
    always("PitchUpStart"),
    always("PitchUpStop"),
    always("PlaceRaidMarker"),
    always("PortGraveyard"),
    always("Quit"),
    // Classic checks after the macro lookup, in `spell_macro_verbs::run_macro`.
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )))]
    always("RunMacro"),
    always("RunMacroText"),
    always("SetMoveEnabled"),
    always("SetMultiCastSpell"),
    always("SetPartyAssignment"),
    always("SetRaidTarget"),
    always("SetSendMailCOD"),
    always("SetSendMailMoney"),
    always("SetTurnEnabled"),
    always("SpellStopCasting"),
    always("SpellStopTargeting"),
    always("SpellTargetItem"),
    always("SpellTargetUnit"),
    always("StartAttack"),
    always("StopMacro"),
    always("Stuck"),
    always("TargetDirectionEnemy"),
    always("TargetDirectionFinished"),
    always("TargetDirectionFriend"),
    always("TargetLastEnemy"),
    always("TargetLastFriend"),
    always("TargetLastTarget"),
    always("TargetNearest"),
    always("TargetNearestEnemy"),
    always("TargetNearestEnemyPlayer"),
    always("TargetNearestFriend"),
    always("TargetNearestFriendPlayer"),
    always("TargetNearestPartyMember"),
    always("TargetNearestRaidMember"),
    always("TargetPriorityHighlightEnd"),
    always("TargetPriorityHighlightStart"),
    always("TargetUnit"),
    always("TogglePetAutocast"),
    always("UseAction"),
    always("UseInventoryItem"),
    // INFERRED from `C_Item.UseItemByName`. Only Wrath registers this global; the
    // other clients alias the member, which is in this list.
    #[cfg(feature = "client-wrath")]
    always("UseItemByName"),
    // Movement.
    always("AscendStop"),
    always("DescendStop"),
    always("JumpOrAscendStart"),
    always("MoveAndSteerStart"),
    always("MoveAndSteerStop"),
    always("MoveBackwardStart"),
    always("MoveBackwardStop"),
    always("MoveForwardStart"),
    always("MoveForwardStop"),
    always("SitStandOrDescendStart"),
    always("StartAutoRun"),
    always("StopAutoRun"),
    always("StrafeLeftStart"),
    always("StrafeLeftStop"),
    always("StrafeRightStart"),
    always("StrafeRightStop"),
    always("ToggleAutoRun"),
    always("ToggleRun"),
    always("TurnLeftStart"),
    always("TurnLeftStop"),
    always("TurnOrActionStart"),
    always("TurnOrActionStop"),
    always("TurnRightStart"),
    always("TurnRightStop"),
    // Combat lockdown.
    lockdown("C_EquipmentSet.UseEquipmentSet").inside(),
    // The global `EquipItemByName` too.
    lockdown("C_Item.EquipItemByName").inside(),
    // UNKNOWN for the other clients whether the relation of the unit counts.
    #[cfg(feature = "client-retail")]
    lockdown("C_Item.IsItemInRange").inside(),
    #[cfg(not(feature = "client-retail"))]
    lockdown("C_Item.IsItemInRange"),
    lockdown("C_Map.OpenWorldMap").inside(),
    lockdown("C_NamePlate.SetNamePlateSize"),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    lockdown("C_PartyInfo.ConfirmConvertToRaid"),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    lockdown("C_PartyInfo.ConvertToParty"),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    lockdown("C_PartyInfo.ConvertToRaid"),
    lockdown("C_PetJournal.SummonPetByGUID").inside(),
    lockdown("C_PetJournal.SummonRandomPet"),
    lockdown("CancelSpellByName"),
    lockdown("CancelUnitBuff").inside(),
    lockdown("CheckInteractDistance").inside(),
    lockdown("ClearOverrideBindings").inside(),
    lockdown("CreateMacro").inside(),
    lockdown("DeleteMacro"),
    lockdown("EditMacro"),
    lockdown("Frame:SetPropagateKeyboardInput").inside(),
    lockdown("LearnTalents"),
    lockdown("LoadBindings").inside(),
    // Only for the slots of worn equipment.
    lockdown("PickupInventoryItem").inside(),
    lockdown("RemoveTalent"),
    lockdown("SaveBindings").inside(),
    // `SetBindingClick`, `SetBindingItem`, `SetBindingMacro` and `SetBindingSpell` too.
    lockdown("SetBinding").inside(),
    // Only for the CVars of `cvar_combat_policy`.
    lockdown("SetCVar").inside(),
    #[cfg(not(feature = "client-wrath"))]
    lockdown("SetMouselookOverrideBinding").inside(),
    // `SetOverrideBindingClick`, `...Item`, `...Macro` and `...Spell` too.
    lockdown("SetOverrideBinding").inside(),
    lockdown("SetRaidSubgroup").inside(),
    // Only to hide the UI.
    lockdown("SetUIVisibility").inside(),
    lockdown("SwapRaidSubgroup").inside(),
    lockdown("UnlearnSpecialization"),
    // Only when the use equips the item.
    lockdown("UseContainerItem").inside(),
    Rule::new("C_UI.Reload", Kind::InputScope).inside(),
    Rule::new("DeleteCursorItem", Kind::InputScope).inside(),
    Rule::new("DoCountdown", Kind::Policy),
    Rule::new("SendChatMessage", Kind::Policy),
    // It asks before it reads its argument.
    Rule::new("UseWorldMapActionButtonSpellOnQuest", Kind::InputScope).inside(),
];

const SECURECALL_ORIGIN: &str = "__sim_protected_securecall_origin";

fn securecall_with_origin(state: &mut LuaState) -> LuaResult<u32> {
    call_recording_origin(state, utility_system_spell::securecall)
}

fn securecallfunction_with_origin(state: &mut LuaState) -> LuaResult<u32> {
    call_recording_origin(state, utility_system_spell::securecallfunction)
}

/// Runs a secure-call primitive in the frame of this call, as the client has one
/// frame between caller and callee (clean-room answer 408), and records the
/// outermost tainted caller for `read_caller_origin` while it runs.
fn call_recording_origin(
    state: &mut LuaState,
    primitive: fn(&mut LuaState) -> LuaResult<u32>,
) -> LuaResult<u32> {
    let previous = registry_get(state, SECURECALL_ORIGIN);
    let origin = state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| frame.taint.clone());
    if previous == Val::Nil {
        if let Some(origin) = origin {
            let origin = create_string(state, &origin);
            registry_set(state, SECURECALL_ORIGIN, origin);
        }
    }
    let result = primitive(state);
    registry_set(state, SECURECALL_ORIGIN, previous);
    result
}

/// Replaces `securecall`/`securecallfunction` with wrappers that record the origin.
fn install_securecall_origin_wrappers(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "securecall", securecall_with_origin)?;
    LuaApiMut::register_function(lua, "securecallfunction", securecallfunction_with_origin)
}

/// Taint provenance of the active stack, or the origin recorded by securecall.
fn read_caller_origin(state: &mut LuaState) -> Val {
    let origin = state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| frame.taint.clone());
    match origin {
        Some(origin) => create_string(state, &origin),
        None => registry_get(state, SECURECALL_ORIGIN),
    }
}

/// Bytes the native diagnostic buffer keeps, including the `()` suffix (WM38F).
const MAX_FUNCTION_NAME_BYTES: usize = 1023;

/// WM38F reason-0 check shared by Retail 12.1.5 `C_PingSecure` and guild requests.
/// A tainted caller is refused; outside reporter re-entry it is reported as
/// `ADDON_ACTION_FORBIDDEN(source, liveDebugName .. "()")`.
pub(crate) fn refuse_tainted_caller(state: &mut LuaState) -> LuaResult<bool> {
    let origin = read_caller_origin(state);
    if origin == Val::Nil {
        return Ok(false);
    }
    let reentered = borrow_state(state)?.restriction_report_active;
    if !reentered {
        report_refused_call(state, "ADDON_ACTION_FORBIDDEN", origin)?;
    }
    Ok(true)
}

/// A tainted call of a function for secure code only has no effect and no returns
/// (clean room request 100 for `SetForbidden`; answer 345 for the token and challenge calls).
/// Retail reports `ADDON_ACTION_FORBIDDEN` and Mists `ADDON_ACTION_BLOCKED`
/// (VERIFIED). PTR and Forever follow Retail, and the other Classic clients follow
/// Mists (INFERRED). Macro callers have no separate provenance here, so the
/// `MACRO_ACTION_*` events are not sent.
pub(crate) fn refuse_tainted_secure_call(state: &mut LuaState) -> LuaResult<bool> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let event = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            "ADDON_ACTION_FORBIDDEN"
        }
        _ => "ADDON_ACTION_BLOCKED",
    };
    refuse_tainted_call_with(state, event)
}

/// Refuse a tainted caller and report it with `event`. A refusal during a report sends no event.
pub(crate) fn refuse_tainted_call_with(state: &mut LuaState, event: &str) -> LuaResult<bool> {
    if rilua::api::state_is_secure(state) {
        return Ok(false);
    }
    if !borrow_state(state)?.restriction_report_active {
        let origin = read_caller_origin(state);
        report_refused_call(state, event, origin)?;
    }
    Ok(true)
}

fn report_refused_call(state: &mut LuaState, event: &str, origin: Val) -> LuaResult<()> {
    let function_name = read_live_function_name(state, state.ci);
    let function_name = Val::Str(state.gc.intern_string(&function_name));
    borrow_state_mut(state)?.restriction_report_active = true;
    let dispatched = dispatch_event_now(state, event, &[origin, function_name]);
    borrow_state_mut(state)?.restriction_report_active = false;
    dispatched
}

/// The current function's Lua debug name plus `()`, or `UNKNOWN()`, cut to the buffer.
fn read_live_function_name(state: &LuaState, frame: usize) -> Vec<u8> {
    let debug_name = rilua::vm::debug_info::getfuncname(state, frame, &state.gc.string_arena)
        .map_or_else(|| "UNKNOWN".to_owned(), |(_, name)| name);
    let mut function_name = format!("{debug_name}()").into_bytes();
    function_name.truncate(MAX_FUNCTION_NAME_BYTES);
    function_name
}

/// Refuses a tainted caller of the running native function (in combat only with
/// `combat_only`) and reports its live Lua call name (clean-room answers 432 and 455).
pub(crate) fn protected_call_refused(state: &mut LuaState, combat_only: bool) -> LuaResult<bool> {
    let kind = if combat_only {
        Kind::Lockdown
    } else {
        Kind::Always
    };
    refused_by_kind(state, kind)
}

/// The check of a function whose rule in `RULES` comes after its first arguments.
/// A refused call has no effect and no returns (clean-room answer 554).
pub(crate) fn refused_inside(state: &mut LuaState, name: &str) -> LuaResult<bool> {
    let rule = RULES
        .iter()
        .find(|rule| rule.name == name && !rule.before_arguments);
    match rule {
        Some(rule) => refused_by_kind(state, rule.kind),
        None => Ok(false),
    }
}

fn refused_by_kind(state: &mut LuaState, kind: Kind) -> LuaResult<bool> {
    let origin = read_caller_origin(state);
    if origin == Val::Nil || !kind_applies(&*borrow_state(state)?, kind) {
        return Ok(false);
    }
    let event = match kind {
        Kind::Always => "ADDON_ACTION_FORBIDDEN",
        _ => "ADDON_ACTION_BLOCKED",
    };
    // As in `refuse_tainted_caller`: a handler of the report can call the function again.
    if !borrow_state(state)?.restriction_report_active {
        report_refused_call(state, event, origin)?;
    }
    Ok(true)
}

fn kind_applies(sim: &SimState, kind: Kind) -> bool {
    match kind {
        Kind::Always => true,
        Kind::Lockdown => sim.in_combat_lockdown(),
        Kind::InputScope => !sim.mouse_buttons.input_scope,
        Kind::Policy => false,
    }
}

/// `guard(original, combatOnly)`: a native function that refuses tainted callers.
/// A Lua function would lose its call name in `return TargetUnit(unit)`.
fn guard(state: &mut LuaState) -> LuaResult<u32> {
    let original = stack_val(state, 1);
    let combat_only = Val::Bool(bool::from_stack(state, 2)?);
    let mut closure = RustClosure::new(call_guarded, "protected");
    closure.upvalues = vec![original, combat_only];
    let guarded = state.gc.alloc_closure(Closure::Rust(closure));
    state.push(Val::Function(guarded));
    Ok(1)
}

fn call_guarded(state: &mut LuaState) -> LuaResult<u32> {
    let (original, combat_only) = guarded_function(state)
        .ok_or_else(|| rilua::runtime_error("protected function lost its original"))?;
    if protected_call_refused(state, combat_only)? {
        return Ok(0);
    }
    match native_without_upvalues(state, original) {
        // One frame for guard and function, so argument errors keep the call name.
        Some(function) => function(state),
        None => forward_call(state, original),
    }
}

fn guarded_function(state: &LuaState) -> Option<(Val, bool)> {
    let Val::Function(running) = state.stack_get(state.call_stack[state.ci].func) else {
        return None;
    };
    match state.gc.closures.get(running)? {
        Closure::Rust(closure) => match closure.upvalues[..] {
            [original, Val::Bool(combat_only)] => Some((original, combat_only)),
            _ => None,
        },
        Closure::Lua(_) => None,
    }
}

fn native_without_upvalues(state: &LuaState, function: Val) -> Option<rilua::RustFn> {
    let Val::Function(reference) = function else {
        return None;
    };
    match state.gc.closures.get(reference)? {
        Closure::Rust(closure) if closure.upvalues.is_empty() => Some(closure.func),
        _ => None,
    }
}

/// Calls `function` with the arguments of the running function and returns its results.
fn forward_call(state: &mut LuaState, function: Val) -> LuaResult<u32> {
    let arguments: Vec<_> = (state.base..state.top)
        .map(|i| state.stack_get(i))
        .collect();
    let start = state.top;
    state.push(function);
    for argument in arguments {
        state.push(argument);
    }
    state.call_function(start, rilua::vm::callinfo::LUA_MULTRET)?;
    Ok((state.top - start) as u32)
}

fn set_table_security(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    if let (Val::Table(_), Val::Num(option)) =
        (state.stack_get(state.base), state.stack_get(state.base + 1))
    {
        let is_integer = option.is_finite() && option.fract() == 0.0;
        let is_in_range = (0.0..=2.0).contains(&option);
        if is_integer && !is_in_range {
            return Err(rilua::runtime_error(SET_TABLE_SECURITY_USAGE));
        }
    }
    let original = registry_get(state, "__sim_original_settablesecurity");
    forward_call(state, original)
}

pub(crate) fn install(lua: &mut rilua::Lua) -> crate::Result<()> {
    install_table_security(lua)?;
    LuaApiMut::register_function(lua, "__sim_protected_guard", guard)?;
    lua.exec(&restriction_wrapper_source())?;
    install_securecall_origin_wrappers(lua)?;
    Ok(())
}

fn install_table_security(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_secret_values() {
        let state = lua.state_mut();
        let key = state.gc.intern_string(b"settablesecurity");
        let original = state
            .gc
            .tables
            .get(state.global)
            .map(|table| table.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        if original != Val::Nil {
            registry_set(state, "__sim_original_settablesecurity", original);
            LuaApiMut::register_function(lua, "settablesecurity", set_table_security)?;
        }
    }
    Ok(())
}

fn restriction_wrapper_source() -> String {
    let mut source = String::from(RESTRICTION_WRAPPER);
    for rule in RULES.iter().filter(|rule| rule.before_arguments) {
        let combat_only = match rule.kind {
            Kind::Always => false,
            Kind::Lockdown => true,
            Kind::InputScope | Kind::Policy => continue,
        };
        source.push_str(&format!("wrap({:?}, {combat_only})\n", rule.name));
    }
    source
}

const RESTRICTION_WRAPPER: &str = r#"
    local guard = __sim_protected_guard
    __sim_protected_guard = nil
    local function wrap(name, combatOnly)
        local namespace, member = string.match(name, "^([^.]+)%.(.+)$")
        local target, key = _G, name
        if namespace then target, key = _G[namespace], member end
        if type(target) == "table" and type(target[key]) == "function" then
            target[key] = guard(target[key], combatOnly)
        end
    end
"#;
