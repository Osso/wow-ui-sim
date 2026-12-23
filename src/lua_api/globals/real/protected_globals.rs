//! Protected-call policy based on the community API tags; native membership is unknown.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, registry_get, registry_set,
};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const SET_TABLE_SECURITY_USAGE: &str = "Usage: SetTableSecurityOption(table, option)";

const PROTECTED: &[&str] = &[
    "AssistUnit",
    "AttackTarget",
    "C_CharacterServices.AssignPCTDistribution",
    "C_CharacterServices.AssignUpgradeDistribution",
    "C_CharacterServices.GetActiveCharacterUpgradeBoostType",
    "C_CharacterServices.GetActiveClassTrialBoostType",
    "C_CharacterServices.GetAutomaticBoost",
    "C_CharacterServices.GetAutomaticBoostCharacter",
    #[cfg(not(feature = "client-retail"))]
    "C_CharacterServices.GetCharacterServiceDisplayData",
    #[cfg(not(feature = "client-retail"))]
    "C_CharacterServices.GetCharacterServiceDisplayDataByVASType",
    #[cfg(not(feature = "client-retail"))]
    "C_CharacterServices.GetCharacterServiceDisplayInfo",
    #[cfg(not(feature = "client-retail"))]
    "C_CharacterServices.GetVASDistributions",
    #[cfg(not(feature = "client-retail"))]
    "C_CharacterServices.HasRequiredBoostForClassTrial",
    "C_CharacterServices.HasRequiredBoostForUnrevoke",
    "C_CharacterServices.SetAutomaticBoost",
    "C_CharacterServices.SetAutomaticBoostCharacter",
    "C_Club.CreateClub",
    "C_Club.KickMember",
    "C_Club.SetClubMemberNote",
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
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
    #[cfg(not(feature = "client-retail"))]
    "C_MountJournal.ApplyMountEquipment",
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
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
    // INFERRED from `C_Item.UseItemByName`; only Wrath has a working global.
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
const ORIGINAL_SECURECALL: &str = "__sim_original_securecall";
const ORIGINAL_SECURECALLFUNCTION: &str = "__sim_original_securecallfunction";

fn securecall_with_origin(state: &mut LuaState) -> LuaResult<u32> {
    let original = registry_get(state, ORIGINAL_SECURECALL);
    call_recording_origin(state, original)
}

fn securecallfunction_with_origin(state: &mut LuaState) -> LuaResult<u32> {
    let original = registry_get(state, ORIGINAL_SECURECALLFUNCTION);
    call_recording_origin(state, original)
}

/// Calls the original secure-call primitive and records the outermost tainted
/// caller for `read_caller_origin` while it runs.
fn call_recording_origin(state: &mut LuaState, original: Val) -> LuaResult<u32> {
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
    let arguments: Vec<_> = (state.base..state.top)
        .map(|i| state.stack_get(i))
        .collect();
    let result = invoke_secure_primitive(state, original, &arguments);
    registry_set(state, SECURECALL_ORIGIN, previous);
    result
}

fn invoke_secure_primitive(
    state: &mut LuaState,
    original: Val,
    arguments: &[Val],
) -> LuaResult<u32> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let start = state.top;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        invoke_secure_primitive_reporting_errors(state, original, arguments);
    } else {
        state.push(original);
        for &argument in arguments {
            state.push(argument);
        }
        state.call_function(start, rilua::vm::callinfo::LUA_MULTRET)?;
    }
    Ok((state.top - start) as u32)
}

fn invoke_secure_primitive_reporting_errors(
    state: &mut LuaState,
    original: Val,
    arguments: &[Val],
) {
    use crate::lua_api::globals::utility_system_spell::securecall_error_message;
    use crate::lua_api::script_helpers::{call_error_handler_raw_state, protected_call_state};
    match protected_call_state(state, original, arguments) {
        Ok(values) => {
            for value in values {
                state.push(value);
            }
        }
        Err(error) => {
            let frame = arguments.get(1).copied();
            let message = securecall_error_message(state, frame, error);
            call_error_handler_raw_state(state, &message);
            state.push(Val::Nil);
        }
    }
}

/// Replaces `securecall`/`securecallfunction` with Rust wrappers around the
/// registered primitives; the name-accepting lookup stays in the primitive.
fn install_securecall_origin_wrappers(lua: &mut rilua::Lua) -> crate::Result<()> {
    type Wrapper = fn(&mut LuaState) -> LuaResult<u32>;
    let wrappers: [(&str, &str, Wrapper); 2] = [
        ("securecall", ORIGINAL_SECURECALL, securecall_with_origin),
        (
            "securecallfunction",
            ORIGINAL_SECURECALLFUNCTION,
            securecallfunction_with_origin,
        ),
    ];
    for (name, key, wrapper) in wrappers {
        let original = crate::c_api::global_val(lua.state_mut(), name);
        if matches!(original, Val::Function(_)) {
            registry_set(lua.state_mut(), key, original);
            LuaApiMut::register_function(lua, name, wrapper)?;
        }
    }
    Ok(())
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

/// Clean room request 100: a tainted `SetForbidden` has no effect and no returns.
/// Retail reports `ADDON_ACTION_FORBIDDEN` and Mists `ADDON_ACTION_BLOCKED`
/// (VERIFIED). PTR and Forever follow Retail, and the other Classic clients follow
/// Mists (INFERRED). Macro callers have no separate provenance here, so the
/// `MACRO_ACTION_*` events are not sent.
pub(crate) fn refuse_tainted_set_forbidden(state: &mut LuaState) -> LuaResult<bool> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if rilua::api::state_is_secure(state) {
        return Ok(false);
    }
    let event = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            "ADDON_ACTION_FORBIDDEN"
        }
        _ => "ADDON_ACTION_BLOCKED",
    };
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

pub(crate) fn protected_call_refused(
    state: &mut LuaState,
    name: &str,
    combat_only: bool,
) -> LuaResult<bool> {
    protected_call_refused_with_name(state, name, combat_only, false)
}

fn protected_call_refused_with_name(
    state: &mut LuaState,
    name: &str,
    combat_only: bool,
    report_wrapped_callsite: bool,
) -> LuaResult<bool> {
    let origin = read_caller_origin(state);
    let blocked = origin != Val::Nil && (!combat_only || borrow_state(state)?.in_combat_lockdown());
    if blocked {
        let function = if report_wrapped_callsite {
            // Clean-room 2026-12-20 item 14: use the public binding's Lua call site.
            let lua_frame = state.ci.saturating_sub(1);
            let callsite = crate::lua_api::env_init::declared_lua_callsite_frame(state, lua_frame);
            let bytes = read_live_function_name(state, callsite);
            Val::Str(state.gc.intern_string(&bytes))
        } else {
            create_string(state, &format!("{name}()"))
        };
        let event = if combat_only {
            "ADDON_ACTION_BLOCKED"
        } else {
            "ADDON_ACTION_FORBIDDEN"
        };
        dispatch_event_now(state, event, &[origin, function])?;
    }
    Ok(blocked)
}

fn refuse_call(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let combat_only = bool::from_stack(state, 2)?;
    let report_wrapped_callsite = bool::from_stack(state, 3)?;
    let blocked =
        protected_call_refused_with_name(state, &name, combat_only, report_wrapped_callsite)?;
    state.push(Val::Bool(blocked));
    Ok(1)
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
    let arguments: Vec<_> = (state.base..state.top)
        .map(|i| state.stack_get(i))
        .collect();
    let start = state.top;
    state.push(original);
    for argument in arguments {
        state.push(argument);
    }
    state.call_function(start, rilua::vm::callinfo::LUA_MULTRET)?;
    Ok((state.top - start) as u32)
}

pub(crate) fn install(lua: &mut rilua::Lua) -> crate::Result<()> {
    install_table_security(lua)?;
    LuaApiMut::register_function(lua, "__sim_protected_global_refused", refuse_call)?;
    lua.exec(&restriction_wrapper_source())?;
    install_securecall_origin_wrappers(lua)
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
    use crate::client_profile::{ACTIVE, ClientProfile, is_active_retail_12_1_5};
    let live_movement = is_active_retail_12_1_5() || ACTIVE == ClientProfile::WowForever;
    let mut source = String::from(RESTRICTION_WRAPPER);
    for (names, combat_only, live_name) in [
        (PROTECTED, false, false),
        (NO_COMBAT, true, false),
        (PROTECTED_MOVEMENT, false, live_movement),
    ] {
        for name in names {
            // These Retail handlers parse required names before checking protection.
            let native_guild = is_active_retail_12_1_5()
                && matches!(
                    *name,
                    "C_GuildInfo.Demote" | "C_GuildInfo.SetLeader" | "C_GuildInfo.Disband"
                );
            if !native_guild {
                source.push_str(&format!("wrap({name:?}, {combat_only}, {live_name})\n"));
            }
        }
    }
    source
}

const RESTRICTION_WRAPPER: &str = r#"
    local refused = __sim_protected_global_refused
    __sim_protected_global_refused = nil
    local function wrap(name, combatOnly, liveName)
        local namespace, member = string.match(name, "^([^.]+)%.(.+)$")
        local target, key = _G, name
        if namespace then target, key = _G[namespace], member end
        if type(target) == "table" and type(target[key]) == "function" then
            local original = target[key]
            target[key] = function(...)
                if refused(name, combatOnly, liveName) then return end
                return original(...)
            end
        end
    end
"#;
