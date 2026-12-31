//! Protected-call policy based on the community API tags; native membership is unknown.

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

const PROTECTED: &[&str] = &[
    "AssistUnit",
    "AttackTarget",
    #[cfg(not(feature = "client-wrath"))]
    "C_CharacterServices.AssignFCMDistribution",
    #[cfg(ptr_forever_api)]
    "C_CharacterServices.AssignHCTDistribution",
    #[cfg(not(feature = "client-wrath"))]
    "C_CharacterServices.AssignNameChangeDistribution",
    "C_CharacterServices.AssignPCTDistribution",
    #[cfg(not(feature = "client-wrath"))]
    "C_CharacterServices.AssignRaceOrFactionChangeDistribution",
    "C_CharacterServices.AssignUpgradeDistribution",
    "C_CharacterServices.GetActiveCharacterUpgradeBoostType",
    "C_CharacterServices.GetActiveClassTrialBoostType",
    "C_CharacterServices.GetAutomaticBoost",
    "C_CharacterServices.GetAutomaticBoostCharacter",
    #[cfg(not(modern_retail_api))]
    "C_CharacterServices.GetCharacterServiceDisplayData",
    #[cfg(not(modern_retail_api))]
    "C_CharacterServices.GetCharacterServiceDisplayDataByVASType",
    #[cfg(not(feature = "retail-12-1-5"))]
    "C_CharacterServices.GetCharacterServiceDisplayInfo",
    #[cfg(not(modern_retail_api))]
    "C_CharacterServices.GetVASDistributions",
    #[cfg(not(modern_retail_api))]
    "C_CharacterServices.HasRequiredBoostForClassTrial",
    "C_CharacterServices.HasRequiredBoostForUnrevoke",
    "C_CharacterServices.SetAutomaticBoost",
    "C_CharacterServices.SetAutomaticBoostCharacter",
    "C_Club.CreateClub",
    "C_Club.KickMember",
    "C_Club.SetClubMemberNote",
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    "C_CovenantSanctumUI.DepositAnima",
    "C_Debug.DashboardIsEnabled",
    "C_Debug.GetAllPortLocsForMap",
    "C_Debug.GetMapDebugObjects",
    "C_Debug.TeleportToMapDebugObject",
    "C_Debug.TeleportToMapLocation",
    "C_GuildInfo.Demote",
    "C_GuildInfo.Disband",
    "C_GuildInfo.Leave",
    "C_GuildInfo.Promote",
    "C_GuildInfo.SetLeader",
    "C_GuildInfo.SetNote",
    "C_GuildInfo.Uninvite",
    "C_Item.ConfirmBindOnUse",
    "C_Item.ConfirmNoRefundOnUse",
    "C_Item.UseItemByName",
    "C_ItemUpgrade.UpgradeItem",
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    "C_Macro.RunMacroText",
    #[cfg(not(feature = "retail-12-1-5"))]
    "C_MountJournal.ApplyMountEquipment",
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    "C_Ping.SendMacroPing",
    #[cfg(not(feature = "client-wowforever"))]
    "C_Ping.TogglePingListener",
    "C_ReportSystem.SendReport",
    "CameraOrSelectOrMoveStart",
    "CameraOrSelectOrMoveStop",
    "CancelShapeshiftForm",
    "CastPetAction",
    "CastShapeshiftForm",
    "CastSpell",
    "CastSpellByID",
    "CastSpellByName",
    "ClearFocus",
    "ClearTarget",
    "ClickWorldMapActionButton",
    "CopyToClipboard",
    "DeleteGMTicket",
    "DestroyTotem",
    "FocusUnit",
    "ForceLogout",
    "ForceQuit",
    "GuildControlSetRank",
    "GuildControlSetRankFlag",
    "JoinRatedBattlefield",
    "LaunchURL",
    "Logout",
    "PetAggressiveMode",
    "PetAttack",
    "PetDefensiveMode",
    "PetFollow",
    "PetMoveTo",
    "PetPassiveMode",
    "PetWait",
    "PitchDownStart",
    "PitchDownStop",
    "PitchUpStart",
    "PitchUpStop",
    "PlaceRaidMarker",
    "PortGraveyard",
    "Quit",
    // Classic checks after the macro lookup, in `spell_macro_verbs::run_macro`.
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )))]
    "RunMacro",
    "RunMacroText",
    "SetMoveEnabled",
    "SetMultiCastSpell",
    "SetPartyAssignment",
    "SetRaidTarget",
    "SetSendMailCOD",
    "SetSendMailMoney",
    "SetTurnEnabled",
    "SpellStopCasting",
    "SpellStopTargeting",
    "SpellTargetItem",
    "SpellTargetUnit",
    "StartAttack",
    "StopMacro",
    "Stuck",
    "TargetDirectionEnemy",
    "TargetDirectionFinished",
    "TargetDirectionFriend",
    "TargetLastEnemy",
    "TargetLastFriend",
    "TargetLastTarget",
    "TargetNearest",
    "TargetNearestEnemy",
    "TargetNearestEnemyPlayer",
    "TargetNearestFriend",
    "TargetNearestFriendPlayer",
    "TargetNearestPartyMember",
    "TargetNearestRaidMember",
    "TargetPriorityHighlightEnd",
    "TargetPriorityHighlightStart",
    "TargetUnit",
    "TogglePetAutocast",
    "UseAction",
    "UseInventoryItem",
    "UseWorldMapActionButtonSpellOnQuest",
    // INFERRED from `C_Item.UseItemByName`. Only Wrath registers this global; the
    // other clients alias the member, which is in this list.
    #[cfg(feature = "client-wrath")]
    "UseItemByName",
];

const PROTECTED_MOVEMENT: &[&str] = &[
    "AscendStop",
    "DescendStop",
    "JumpOrAscendStart",
    "MoveAndSteerStart",
    "MoveAndSteerStop",
    "MoveBackwardStart",
    "MoveBackwardStop",
    "MoveForwardStart",
    "MoveForwardStop",
    "SitStandOrDescendStart",
    "StartAutoRun",
    "StopAutoRun",
    "StrafeLeftStart",
    "StrafeLeftStop",
    "StrafeRightStart",
    "StrafeRightStop",
    "ToggleAutoRun",
    "ToggleRun",
    "TurnLeftStart",
    "TurnLeftStop",
    "TurnOrActionStart",
    "TurnOrActionStop",
    "TurnRightStart",
    "TurnRightStop",
];

const NO_COMBAT: &[&str] = &[
    "C_EquipmentSet.UseEquipmentSet",
    "C_Item.IsItemInRange",
    // C_Map.OpenWorldMap applies this combat-only policy in its Rust handler.
    "C_PetJournal.SummonPetByGUID",
    "C_PetJournal.SummonRandomPet",
    "CancelSpellByName",
    "CancelUnitBuff",
    "CheckInteractDistance",
    "ClearOverrideBindings",
    "CreateMacro",
    "EditMacro",
    "LearnTalents",
    "PickupInventoryItem",
    "RemoveTalent",
    "SetBinding",
    "SetBindingClick",
    "SetBindingItem",
    "SetBindingMacro",
    "SetBindingSpell",
    "SetMouselookOverrideBinding",
    "SetOverrideBinding",
    "SetOverrideBindingClick",
    "SetOverrideBindingItem",
    "SetOverrideBindingMacro",
    "SetOverrideBindingSpell",
    "SetRaidSubgroup",
    "SwapRaidSubgroup",
    "UnlearnSpecialization",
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
    let origin = read_caller_origin(state);
    let blocked = origin != Val::Nil && (!combat_only || borrow_state(state)?.in_combat_lockdown());
    if blocked {
        let function = read_live_function_name(state, state.ci);
        let function = Val::Str(state.gc.intern_string(&function));
        let event = if combat_only {
            "ADDON_ACTION_BLOCKED"
        } else {
            "ADDON_ACTION_FORBIDDEN"
        };
        dispatch_event_now(state, event, &[origin, function])?;
    }
    Ok(blocked)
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
    use crate::client_profile::is_active_retail_12_1_5;
    let mut source = String::from(RESTRICTION_WRAPPER);
    for (names, combat_only) in [
        (PROTECTED, false),
        (NO_COMBAT, true),
        (PROTECTED_MOVEMENT, false),
    ] {
        for name in names {
            // These Retail handlers parse required names before checking protection.
            let native_guild = is_active_retail_12_1_5()
                && matches!(
                    *name,
                    "C_GuildInfo.Demote" | "C_GuildInfo.SetLeader" | "C_GuildInfo.Disband"
                );
            if !native_guild {
                source.push_str(&format!("wrap({name:?}, {combat_only})\n"));
            }
        }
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
