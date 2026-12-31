//! Social restrictions supplied by this simulator environment, not account policy.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    // SocialRestrictionsDocumentation.lua of all six clients.
    super::helpers::register_methods(
        state,
        "C_SocialRestrictions",
        &[
            ("IsMuted", is_muted),
            ("IsSilenced", is_silenced),
            ("IsSquelched", is_squelched),
            ("CanReceiveChat", can_receive_chat),
            ("CanSendChat", can_send_chat),
            ("IsChatDisabled", is_chat_disabled),
            ("SetChatDisabled", set_chat_disabled),
            ("AcknowledgeRegionalChatDisabled", acknowledge_regional_chat),
        ],
    )?;
    if ACTIVE.shares_retail_12_api() {
        register_age_and_friend_queries(state)?;
    }
    Ok(())
}

/// Retail and Forever SocialRestrictionsDocumentation.lua:11,15,49,105.
fn register_age_and_friend_queries(state: &mut LuaState) -> LuaResult<()> {
    super::helpers::register_methods(
        state,
        "C_SocialRestrictions",
        &[
            (
                "IsAgeVerificationRestricted",
                is_age_verification_restricted,
            ),
            ("IsAgeVerificationRestrictedMinor", is_age_restricted_minor),
            (
                "AcknowledgeAgeVerificationRestriction",
                acknowledge_age_restriction,
            ),
            ("IsFriendsDisabled", is_friends_disabled),
        ],
    )
}

fn is_age_restricted_minor(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = {
        let sim = borrow_state(state)?;
        sim.social_restrictions.age_verification_restricted
            && sim.social_restrictions.age_verification_minor
    };
    state.push(Val::Bool(restricted));
    Ok(1)
}

fn acknowledge_age_restriction(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .social_restrictions
        .age_verification_acknowledged = true;
    Ok(0)
}

fn acknowledge_regional_chat(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .social_restrictions
        .regional_chat_disabled_acknowledged = true;
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(builder);
    }
    let builder = builder.set_function("SetChatDisabled", set_chat_disabled)?;
    let builder = builder.set_function("SetCanReceiveChat", set_can_receive_chat)?;
    let builder = builder.set_function("SetSocialSilenced", set_social_silenced)?;
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetSocialSquelched", set_social_squelched)?;
    Ok(builder)
}

// INFERRED R88ek (native evidence pending): supply this host scenario, not account policy.
fn set_chat_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let disabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.social_restrictions.chat_disabled = disabled;
    Ok(0)
}

// INFERRED R88h116: supplied observation, not a native account-policy predicate.
fn set_can_receive_chat(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .social_restrictions
        .chat_reception_blocked = !allowed;
    Ok(0)
}

fn can_receive_chat(state: &mut LuaState) -> LuaResult<u32> {
    let blocked = borrow_state(state)?
        .social_restrictions
        .chat_reception_blocked;
    state.push(Val::Bool(!blocked));
    Ok(1)
}

/// INFERRED: each restriction that stops the own messages.
fn can_send_chat(state: &mut LuaState) -> LuaResult<u32> {
    let can_send = {
        let sim = borrow_state(state)?;
        let restrictions = &sim.social_restrictions;
        !(restrictions.is_muted
            || restrictions.is_silenced
            || restrictions.is_squelched
            || restrictions.chat_disabled)
    };
    state.push(Val::Bool(can_send));
    Ok(1)
}

fn is_muted(state: &mut LuaState) -> LuaResult<u32> {
    let muted = borrow_state(state)?.social_restrictions.is_muted;
    state.push(Val::Bool(muted));
    Ok(1)
}

fn is_age_verification_restricted(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?
        .social_restrictions
        .age_verification_restricted;
    state.push(Val::Bool(restricted));
    Ok(1)
}

fn is_chat_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let disabled = borrow_state(state)?.social_restrictions.chat_disabled;
    state.push(Val::Bool(disabled));
    Ok(1)
}

fn is_squelched(state: &mut LuaState) -> LuaResult<u32> {
    let squelched = borrow_state(state)?.social_restrictions.is_squelched;
    state.push(Val::Bool(squelched));
    Ok(1)
}

/// VERIFIED R88ap part A §4: one Boolean from settings byte, initially zero.
/// INFERRED (simulator mapping): `friends_disabled_byte` is the host stand-in for that byte.
fn is_friends_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let disabled = borrow_state(state)?
        .social_restrictions
        .friends_disabled_byte
        != 0;
    state.push(Val::Bool(disabled));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn set_social_squelched(state: &mut LuaState) -> LuaResult<u32> {
    let squelched = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.social_restrictions.is_squelched = squelched;
    Ok(0)
}

fn set_social_silenced(state: &mut LuaState) -> LuaResult<u32> {
    let silenced = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.social_restrictions.is_silenced = silenced;
    Ok(0)
}

// R88h148: native silence, mute and squelch are separate predicates.
fn is_silenced(state: &mut LuaState) -> LuaResult<u32> {
    let silenced = borrow_state(state)?.social_restrictions.is_silenced;
    state.push(Val::Bool(silenced));
    Ok(1)
}
