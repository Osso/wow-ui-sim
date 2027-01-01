use crate::client_profile::{ACTIVE, ClientProfile};

#[derive(Clone, Copy, Debug)]
pub struct RangedSlotState {
    /// INFERRED R88dv: the clients with the original weapon rules show the slot;
    /// Mists and Retail have no ranged slot.
    pub shown: bool,
    pub active_repeat_spell: Option<u32>,
}

impl Default for RangedSlotState {
    fn default() -> Self {
        Self {
            shown: matches!(
                ACTIVE,
                ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever
            ),
            active_repeat_spell: None,
        }
    }
}
