//! R78 character-creation inputs. Host delivery is separate from submission:
//! neither network serialization nor a roster refresh is inferred here.

pub use crate::c_api::permanent_shims::character_create_aux_models::AuxSlot;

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
    pub fn clear_character_kits(&mut self) {
        self.visual_kit_active = false;
        self.visual_kit_value = 0;
        #[cfg(feature = "retail-12-1-5")]
        {
            self.requested_character_visual_kit = None;
        }
    }
}
