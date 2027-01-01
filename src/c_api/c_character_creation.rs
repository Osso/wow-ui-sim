use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use crate::screen::ScreenKind;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub use sim_base::c_api::c_character_creation::ClassRaceInput;
pub use sim_base::c_api::c_character_creation::CreationRacialAbilities;
pub use sim_base::c_api::c_character_creation::CreationRacialAbility;
pub use sim_base::c_api::c_character_creation::CreationResetClasses;
pub use sim_base::c_api::c_character_creation::CreationResetInput;
pub use sim_base::c_api::c_character_creation::StartingZoneChoiceInput;
pub use sim_base::c_api::c_character_creation::StartingZoneChoicesInput;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_housing::c_api::c_character_creation::register_allied_requirements_admin;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_housing::c_api::c_character_creation::register_creation_restrictions;
use sim_housing::c_api::c_character_creation::update_creation_policy_registration;
use sim_housing::c_api::c_character_creation::update_default_facing_registration;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_housing::c_api::c_character_creation::update_glue_race_lookup_registration;
use sim_housing::c_api::c_character_creation::update_retail_and_forever_registration;
use sim_housing::c_api::c_character_creation::update_starting_zone_choices_registration;
#[cfg(feature = "retail-12-1-5")]
mod class_visual_requests;
pub(crate) mod classic_glue;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod modern_glue;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod race_catalog;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod random_names;
#[cfg(classic_client_api)]
#[cfg(not(feature = "client-wrath"))]
pub(crate) use classic_glue::race_faction_flags;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(modern_retail_api)]
pub(crate) use race_catalog::publish_player_character_data;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(all(not(classic_client_api), not(feature = "client-wrath")))]
pub(crate) use race_catalog::race_faction_flags;

/// Update Glue-only character-creation members for the selected screen.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, screen: ScreenKind) {
    if ACTIVE.has_classic_glue() {
        classic_glue::update_registration(env.lua.borrow_mut().state_mut(), screen.is_glue())
            .expect("register Classic Glue character-creation members");
        return;
    }
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return;
    }

    if screen == ScreenKind::CharacterCreate && ACTIVE.shares_retail_12_api() {
        env.state.borrow_mut().character_create_viewing_altered_form = false;
    }

    let mut lua = env.lua.borrow_mut();
    update_registration(lua.state_mut(), screen.is_glue())
        .expect("register Glue-only C_CharacterCreation members for the selected screen");
}

fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    let namespace = match LuaApiMut::get_global_val(state, "C_CharacterCreation") {
        Val::Table(namespace) => namespace,
        _ if is_glue => ensure_namespace(state, "C_CharacterCreation")?,
        _ => return Ok(()),
    };

    #[cfg(all(
        any(feature = "retail-12-1-5", feature = "client-wowforever"),
        not(feature = "client-ptr")
    ))]
    super::c_character_creation_submit::update_registration(state, namespace, is_glue)?;
    #[cfg(feature = "client-ptr")]
    super::c_character_creation_submit_ptr::update_registration(state, namespace, is_glue)?;
    super::c_character_creation_naming::update_validation_registration(state, namespace, is_glue)?;
    update_default_facing_registration(state, namespace, is_glue)?;
    #[cfg(feature = "retail-12-1-5")]
    class_visual_requests::update_registration(state, namespace, is_glue)?;
    update_retail_and_forever_registration(state, namespace, is_glue)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    modern_glue::update_registration(state, namespace, is_glue)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    update_glue_race_lookup_registration(state, namespace, is_glue)?;
    update_creation_policy_registration(state, namespace, is_glue)?;
    update_starting_zone_choices_registration(state, namespace, is_glue)
}
