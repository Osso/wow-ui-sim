//! Transmog availability: game rule 109 and a CVar on Forever, a supplied observation on Retail,
//! PTR and Mists, with an inferred stock value on Mists.
//! Declarations: TransmogOutfitInfoDocumentation.lua, Retail 70448 / PTR 70493
//! lines 631–638; Mists 70268 lines 586–593; Forever 70707 lines 631–638.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::LuaResult;
use rilua::runtime_error;

/// Host-supplied availability for one environment.
#[derive(Debug, Default)]
pub struct TransmogAvailability {
    pub enabled: Option<bool>,
}

impl TransmogAvailability {
    pub(crate) fn stock() -> Self {
        // INFERRED: Mists ships Blizzard_Transmog, and its settings code reads
        // the value at start (Classic/InterfaceOverrides.lua:4).
        Self {
            enabled: (ACTIVE == ClientProfile::Mists).then_some(true),
        }
    }

    pub fn require_enabled(&self) -> LuaResult<bool> {
        self.enabled.ok_or_else(|| {
            runtime_error(
                "C_TransmogOutfitInfo.IsTransmogEnabled: transmog availability has not been supplied",
            )
        })
    }
}
