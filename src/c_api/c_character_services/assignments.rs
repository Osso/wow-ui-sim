//! Requests that use a paid character service of the account
//! (docs/specs/character-service-assignments.md).
//!
//! The model has no such service: a call with right arguments answers `true, 0` (argument error, no
//! client token) and fires no event. VERIFIED on Retail and Forever, clean-room 552. INFERRED on
//! PTR, whose stock Lua passes the arguments of Forever, and on Classic, which passes those of
//! Retail.

use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::globals::real::stdlib_arguments::{required_text, usage_error};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

#[derive(Clone, Copy)]
enum Argument {
    Number,
    Text,
    Flag,
    OptionalNumber,
    OptionalText,
}

use Argument::{Flag, Number, OptionalNumber, OptionalText, Text};

struct Assignment {
    usage: &'static str,
    arguments: &'static [Argument],
}

const FREE_TRANSFER: Assignment = Assignment {
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignFCMDistribution(sourceRealm, sourcePlayer [, desiredRealm, desiredWowAccount, desiredBnetAccount], isValidateOnly)",
    arguments: &[
        Number,
        Text,
        OptionalNumber,
        OptionalText,
        OptionalText,
        Flag,
    ],
};

#[cfg(ptr_forever_api)]
const HARDCORE_TRANSFER: Assignment = Assignment {
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignHCTDistribution(sourceRealm, sourcePlayer, desiredSuperDistrictID, isValidateOnly)",
    arguments: &[Number, Text, Number, Flag],
};

#[cfg(ptr_forever_api)]
const NAME_CHANGE: Assignment = Assignment {
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignNameChangeDistribution(sourcePlayer, characterName, surname, isValidateOnly, vasType)",
    arguments: &[Text, Text, Text, Flag, Number],
};

#[cfg(not(ptr_forever_api))]
const NAME_CHANGE: Assignment = Assignment {
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignNameChangeDistribution(sourcePlayer, characterName, isValidateOnly, vasType)",
    arguments: &[Text, Text, Flag, Number],
};

const RACE_OR_FACTION_CHANGE: Assignment = Assignment {
    #[cfg(ptr_forever_api)]
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignRaceOrFactionChangeDistribution(sourcePlayer, characterName, surname, isValidateOnly, vasType)",
    #[cfg(not(ptr_forever_api))]
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignRaceOrFactionChangeDistribution(sourcePlayer, characterName, isValidateOnly, vasType)",
    arguments: NAME_CHANGE.arguments,
};

const PAID_TRANSFER: Assignment = Assignment {
    #[cfg(ptr_forever_api)]
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignPCTDistribution(sourceRealm, sourcePlayer [, desiredRealm, desiredWowAccount, desiredBnetAccount, desiredSuperDistrictID], isValidateOnly)",
    #[cfg(not(ptr_forever_api))]
    usage: "Usage: local hadArgumentError, clientToken = C_CharacterServices.AssignPCTDistribution(sourceRealm, sourcePlayer [, desiredRealm, desiredWowAccount, desiredBnetAccount], isValidateOnly)",
    arguments: &[
        Number,
        Text,
        OptionalNumber,
        OptionalText,
        OptionalText,
        #[cfg(ptr_forever_api)]
        OptionalNumber,
        Flag,
    ],
};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "AssignFCMDistribution",
            assign_free_transfer as rilua::RustFn,
        ),
        #[cfg(ptr_forever_api)]
        ("AssignHCTDistribution", assign_hardcore_transfer),
        #[cfg(ptr_forever_api)]
        (
            "GetHardcoreTransferSuperDistrictDestinations",
            no_transfer_destinations,
        ),
        #[cfg(ptr_forever_api)]
        (
            "GetPaidCharacterTransferSuperDistrictDestinations",
            no_transfer_destinations,
        ),
        ("AssignNameChangeDistribution", assign_name_change),
        ("AssignPCTDistribution", assign_paid_transfer),
        ("AssignUpgradeDistribution", assign_upgrade),
        (
            "AssignRaceOrFactionChangeDistribution",
            assign_race_or_faction_change,
        ),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn assign_free_transfer(state: &mut LuaState) -> LuaResult<u32> {
    answer_without_service(state, &FREE_TRANSFER)
}

#[cfg(ptr_forever_api)]
fn assign_hardcore_transfer(state: &mut LuaState) -> LuaResult<u32> {
    answer_without_service(state, &HARDCORE_TRANSFER)
}

/// INFERRED from the free transfer and the arguments of the stock callers.
fn assign_paid_transfer(state: &mut LuaState) -> LuaResult<u32> {
    answer_without_service(state, &PAID_TRANSFER)
}

/// The account has no upgrade to use, so the character stays as it is. The stock callers read no
/// result.
fn assign_upgrade(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// VERIFIED on Forever (clean-room 648): both names are registered. User-approved, not native
/// evidence: no destination while the model has no character transfer.
#[cfg(ptr_forever_api)]
fn no_transfer_destinations(state: &mut LuaState) -> LuaResult<u32> {
    let destinations = crate::lua_api::methods::create_table(state);
    state.push(destinations);
    Ok(1)
}

fn assign_name_change(state: &mut LuaState) -> LuaResult<u32> {
    answer_without_service(state, &NAME_CHANGE)
}

fn assign_race_or_faction_change(state: &mut LuaState) -> LuaResult<u32> {
    answer_without_service(state, &RACE_OR_FACTION_CHANGE)
}

fn answer_without_service(state: &mut LuaState, assignment: &Assignment) -> LuaResult<u32> {
    for (index, argument) in (1..).zip(assignment.arguments) {
        check_argument(state, index, *argument, assignment.usage)?;
    }
    state.push(Val::Bool(true));
    state.push(Val::Num(0.0));
    Ok(2)
}

/// INFERRED: a flag that is no boolean is a usage error, as an absent one is.
fn check_argument(state: &LuaState, index: i32, argument: Argument, usage: &str) -> LuaResult<()> {
    let value = stack_val(state, index);
    match argument {
        OptionalNumber | OptionalText if value.is_nil() => Ok(()),
        Number | OptionalNumber => {
            read_usage_number(state, index, NumberKind::Uint32, usage).map(|_| ())
        }
        Text | OptionalText => required_text(state, index, usage).map(|_| ()),
        Flag if matches!(value, Val::Bool(_)) => Ok(()),
        Flag => Err(usage_error(state, index, usage)),
    }
}
