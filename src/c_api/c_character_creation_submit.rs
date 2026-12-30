//! R78 character-creation inputs. Host delivery is separate from submission:
//! neither network serialization nor a roster refresh is inferred here.

pub use crate::c_api::permanent_shims::character_create_aux_models::AuxSlot;
use crate::lua_api::WowLuaEnv;
use rilua::Val;

/// PTR registers these four members from `c_character_creation_submit_ptr`
/// (PTR passes a surname), so it does not compile this registrar.
#[cfg(not(feature = "client-ptr"))]
pub(crate) use registrar::update_registration;

/// Preserve optional faction input without inferring native conversion (#210).
#[derive(Clone, Debug, PartialEq)]
pub enum FactionArgument {
    String(Vec<u8>),
    Number(f64),
}

/// Simulator call record; native request fields and serialization UNKNOWN (R78 Q3).
/// Text retains Lua bytes. This is host-only and has no effect on result delivery.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCharacterCall {
    pub name: Vec<u8>,
    pub surname: Option<Vec<u8>>,
    pub use_npe: bool,
    pub race_faction: Option<FactionArgument>,
}

/// Observable native interaction/model state, not a rendered character model.
/// Defaults describe an empty simulator scenario, not native initialization.
#[derive(Debug, Default)]
pub struct CharacterCreationState {
    pub last_call: Option<CreateCharacterCall>,
    /// R78 Q8 writes one; the byte's readers and meaning remain unknown.
    pub interaction_state: u8,
    /// Argument of `SetPaidService`. The client then skips the race and class limits of the
    /// server; the simulator has no such limits.
    pub is_paid_service: bool,
    pub aux_models: Vec<AuxSlot>,
    /// A later update sends `CHAR_CREATE_BEGIN_ANIMATIONS`.
    pub intro_is_pending: bool,
    /// R78 Q9 clears this even without a model.
    pub visual_kit_active: bool,
    /// R78 Q9/#208: native qword is cleared with the flag.
    pub visual_kit_value: u64,
    /// INFERRED: the 2D simulator records requests, not a running 3D effect.
    #[cfg(feature = "retail-12-1-5")]
    pub requested_character_visual_kit: Option<i32>,
    #[cfg(feature = "retail-12-1-5")]
    pub requested_ground_visual_kit: Option<i32>,
}

impl CharacterCreationState {
    pub(crate) fn clear_character_kits(&mut self) {
        self.visual_kit_active = false;
        self.visual_kit_value = 0;
        #[cfg(feature = "retail-12-1-5")]
        {
            self.requested_character_visual_kit = None;
        }
    }
}

#[cfg(not(feature = "client-ptr"))]
mod registrar {
    use super::{CreateCharacterCall, FactionArgument};
    use crate::c_api::helpers::{bad_argument, lua_text_bytes};
    use crate::lua_api::methods::{borrow_state_mut, table_set_static};
    use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
    use rilua::vm::gc::arena::GcRef;
    use rilua::vm::state::LuaState;
    use rilua::vm::table::Table;
    use rilua::{LuaResult, Val};

    #[cfg(feature = "retail-12-1-5")]
    const CREATE_USAGE: &str =
        "Usage: C_CharacterCreation.CreateCharacter(name, useNPE [, raceFaction])";
    #[cfg(feature = "client-wowforever")]
    const CREATE_USAGE: &str =
        "Usage: C_CharacterCreation.CreateCharacter(name, surname, useNPE [, raceFaction])";

    pub(crate) fn update_registration(
        state: &mut LuaState,
        namespace: GcRef<Table>,
        is_glue: bool,
    ) -> LuaResult<()> {
        if is_glue {
            table_set_rust_fn_static(
                state,
                namespace,
                "SetPlayerModelHiddenState",
                set_player_model_hidden_state,
            )?;
            table_set_rust_fn_static(state, namespace, "CreateCharacter", create_character)?;
            table_set_rust_fn_static(
                state,
                namespace,
                "OnPlayerInteraction",
                on_player_interaction,
            )?;
            table_set_rust_fn_static(
                state,
                namespace,
                "StopAllSpellVisualKitsOnCharacter",
                stop_all_spell_visual_kits,
            )?;
        } else {
            table_set_static(
                state,
                Val::Table(namespace),
                "SetPlayerModelHiddenState",
                Val::Nil,
            );
            table_set_static(state, Val::Table(namespace), "CreateCharacter", Val::Nil);
            table_set_static(
                state,
                Val::Table(namespace),
                "OnPlayerInteraction",
                Val::Nil,
            );
            table_set_static(
                state,
                Val::Table(namespace),
                "StopAllSpellVisualKitsOnCharacter",
                Val::Nil,
            );
        }
        Ok(())
    }

    fn set_player_model_hidden_state(state: &mut LuaState) -> LuaResult<u32> {
        let argument = stack_val(state, 1);
        if matches!(argument, Val::Nil) {
            return Err(bad_argument(
                1,
                "SetPlayerModelHiddenState",
                "Usage: C_CharacterCreation.SetPlayerModelHiddenState(hiddenState)",
            ));
        }
        let _hidden = !matches!(argument, Val::Bool(false));
        // R78b Q3/#222 VERIFIED: without a character-create player model, there is
        // no effect, stored hidden flag, or event. This simulator has no such model
        // object (as with SetModelDressState); do not invent one to store alpha.
        Ok(0)
    }

    fn text_argument(state: &LuaState, index: i32) -> LuaResult<Vec<u8>> {
        lua_text_bytes(state, stack_val(state, index))
            .ok_or_else(|| bad_argument(index, "CreateCharacter", CREATE_USAGE))
    }

    fn create_character(state: &mut LuaState) -> LuaResult<u32> {
        let name = text_argument(state, 1)?;
        #[cfg(feature = "client-wowforever")]
        let (surname, use_npe_index) = (Some(text_argument(state, 2)?), 3);
        #[cfg(feature = "retail-12-1-5")]
        let (surname, use_npe_index) = (None, 2);
        let use_npe_argument = stack_val(state, use_npe_index);
        if matches!(use_npe_argument, Val::Nil) {
            return Err(bad_argument(use_npe_index, "CreateCharacter", CREATE_USAGE));
        }
        let use_npe = !matches!(use_npe_argument, Val::Bool(false));
        let faction_index = use_npe_index + 1;
        let race_faction = match stack_val(state, faction_index) {
            Val::Nil => None,
            Val::Str(_) => Some(FactionArgument::String(text_argument(
                state,
                faction_index,
            )?)),
            Val::Num(number) => Some(FactionArgument::Number(number)),
            _ => return Err(bad_argument(faction_index, "CreateCharacter", CREATE_USAGE)),
        };
        borrow_state_mut(state)?.character_creation.last_call = Some(CreateCharacterCall {
            name,
            surname,
            use_npe,
            race_faction,
        });
        // INFERRED zero native returns on success (R78b Q2/#222); not asserted.
        // This preserves the explicit zero-return simulator policy from #208.
        // No outcome, roster/name mutation, event, or network request is inferred.
        Ok(0)
    }

    fn on_player_interaction(state: &mut LuaState) -> LuaResult<u32> {
        borrow_state_mut(state)?
            .character_creation
            .interaction_state = 1;
        Ok(0)
    }

    fn stop_all_spell_visual_kits(state: &mut LuaState) -> LuaResult<u32> {
        borrow_state_mut(state)?
            .character_creation
            .clear_character_kits();
        Ok(0)
    }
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
