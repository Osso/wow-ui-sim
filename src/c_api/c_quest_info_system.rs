//! Host-seeded quest favor inputs for Retail 12.0.5 row 293 and per-quest short
//! expiration warning flags (Retail 12.0.7 and Forever).
//! INFERRED context selection, false default clamp, strict u32 IDs, zero on a miss
//! and public outputs; cached declarations alone do not establish native parity.

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod favor;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use favor::{QuestFavorState, QuestRewardFavor};

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let has_short_expiration_warning =
        cfg!(feature = "retail-12-0-7") || ACTIVE == ClientProfile::WowForever;
    if !has_short_expiration_warning && !cfg!(feature = "retail-12-0-5") {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_QuestInfoSystem")?;
    if has_short_expiration_warning {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetQuestHasShortExpirationWarning",
            get_quest_has_short_expiration_warning,
        )?;
    }
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetQuestLogRewardFavor",
        favor::get_quest_log_reward_favor,
    )?;
    Ok(())
}

/// AllowedWhenUntainted; INFERRED nil or unflagged quests have no short warning.
fn get_quest_has_short_expiration_warning(state: &mut LuaState) -> LuaResult<u32> {
    const NAME: &str = "C_QuestInfoSystem.GetQuestHasShortExpirationWarning";
    let quest = unwrap_secret(state, stack_val(state, 1))?;
    let quest_id = validate_quest_id(quest, NAME)?;
    let flagged = match quest_id {
        Some(quest_id) => borrow_state(state)?
            .quest_short_expiration_warnings
            .contains(&quest_id),
        None => false,
    };
    state.push(Val::Bool(flagged));
    Ok(1)
}

fn validate_quest_id(value: Val, function: &str) -> LuaResult<Option<u32>> {
    if matches!(value, Val::Nil) {
        return Ok(None);
    }
    if let Val::Num(number) = value {
        let integral = number.is_finite() && number.fract() == 0.0;
        let in_range = (0.0..=f64::from(u32::MAX)).contains(&number);
        if integral && in_range {
            return Ok(Some(number as u32));
        }
    }
    Err(runtime_error(format!(
        "{function}: questID must be a finite integral u32 number or nil"
    )))
}

pub(crate) fn register_favor_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    return builder.set_function("SetQuestRewardFavor", favor::supply_quest_reward_favor);
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    Ok(builder)
}
