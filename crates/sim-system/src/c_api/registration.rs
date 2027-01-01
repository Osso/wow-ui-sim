use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn register_profile_spell_tables(state: &mut LuaState) -> LuaResult<()> {
    super::voice_provider_enum::register(state);
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::c_input_interface_style::register(state)?;
    }
    #[cfg(ptr_forever_api)]
    {
        super::c_gamepad_ui::register(state)?;
        super::forever_tutorial_and_names::register(state)?;
    }
    register_gamepad_tables(state)?;
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    super::c_edit_mode::register(state)?;
    register_edit_mode_cache(state)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_profile_tables(state)?;
    super::reincarnation::register(state)?;
    Ok(())
}

/// Shipped declarations/consumers support the 11 cache members on
/// Retail, PTR, Forever, Mists, Era and Anniversary. Wrath has no Edit
/// Mode entry or Edit Mode declarations, so it publishes none. No
/// `__LoadCache` is published (VERIFIED Q1).
fn register_edit_mode_cache(state: &mut LuaState) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        super::c_edit_mode_cache::register(state)?;
    }
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_profile_tables(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    super::forever_finite_constants::register(state);
    Ok(())
}

fn register_gamepad_tables(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        super::c_game_pad_retail::register(state)?;
    }
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::c_game_pad::register(state)?;
    }
    Ok(())
}

#[cfg(classic_client_api)]
pub fn register_classic_combat_audio_alerts(state: &mut LuaState) -> LuaResult<()> {
    // INFERRED: Era and Anniversary behave as Mists; their manager and API
    // declarations are byte-identical to the Mists cache.
    // INFERRED: R88ah's 70631 behavior applies to the 70268 Mists cache.
    super::mists_r88ah::register_combat_audio_alert(state)?;
    // INFERRED: R88ai's 70631 spec-setting behavior applies to the 70268 Mists
    // cache, whose declarations, enums and default constants match.
    super::mists_r88ai::register(state)
}
