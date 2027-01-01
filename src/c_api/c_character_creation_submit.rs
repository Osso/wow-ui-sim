//! R78 character-creation inputs. Host delivery is separate from submission:
//! neither network serialization nor a roster refresh is inferred here.

pub use crate::c_api::permanent_shims::character_create_aux_models::AuxSlot;
use crate::lua_api::WowLuaEnv;
use rilua::Val;
pub use sim_base::c_api::c_character_creation_submit::CharacterCreationState;
pub use sim_base::c_api::c_character_creation_submit::CreateCharacterCall;
pub use sim_base::c_api::c_character_creation_submit::FactionArgument;

/// PTR registers these four members from `c_character_creation_submit_ptr`
/// (PTR passes a surname), so it does not compile this registrar.
#[cfg(not(feature = "client-ptr"))]
pub(crate) use registrar::update_registration;

#[cfg(not(feature = "client-ptr"))]
mod registrar {
    pub(crate) use sim_housing::c_api::c_character_creation_submit::registrar::update_registration;
}

/// Deliver exactly the host-supplied result. The host chooses when to call this;
/// no native timing, roster mutation, or CHARACTER_LIST_UPDATE is invented.
pub fn deliver_result(
    env: &WowLuaEnv,
    error_text: Option<&str>,
    guid: Option<&str>,
) -> crate::Result<()> {
    let args = if let Some(error) = error_text.filter(|text| !text.is_empty()) {
        [Val::Bool(false), env.lua_string(error), Val::Nil]
    } else {
        [
            Val::Bool(true),
            Val::Nil,
            guid.map_or(Val::Nil, |value| env.lua_string(value)),
        ]
    };
    env.fire_event_with_args("CHARACTER_CREATION_RESULT", &args)
}
