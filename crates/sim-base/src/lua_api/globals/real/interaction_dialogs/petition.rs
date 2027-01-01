//! Guild/arena charter petitions shown by `PETITION_SHOW`.
//!
//! Consumer: cached Retail `Blizzard_UIPanels_Game/Mainline/PetitionFrame.lua`
//! `PetitionFrame_Update` reads `CanSignPetition`, the seven `GetPetitionInfo`
//! returns (type, title, body, maxSignatures, originator, isOriginator,
//! minSignatures), `GetNumPetitionNames` and `GetPetitionNameInfo(i)`; the
//! frame's `OnHide` calls `ClosePetition` (PetitionFrame.xml).
//! INFERRED (R-ag10-3): `ClosePetition` ends the server session and fires
//! `PETITION_CLOSED` once.

use super::fire;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_guid::item_guid_at;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The petition the server is showing and its current signatures.
#[derive(Clone, Debug, PartialEq)]
pub struct Petition {
    pub petition_type: String,
    /// Supplied server petition identity; absent means there is no rename request target.
    pub guid: Option<String>,
    pub title: String,
    pub body_text: String,
    pub min_signatures: u32,
    pub max_signatures: u32,
    pub originator: String,
    pub is_originator: bool,
    pub can_sign: bool,
    pub signatures: Vec<String>,
}

impl Petition {
    /// A charter that the player carries. INFERRED: he bought it, so he is its originator.
    pub fn own_charter(
        sim: &mut SimState,
        place: ItemSlot,
        petition_type: &str,
        title: String,
        needed_signatures: u32,
    ) -> Self {
        Self {
            petition_type: petition_type.to_owned(),
            guid: item_guid_at(sim, place),
            title,
            body_text: String::new(),
            min_signatures: needed_signatures,
            max_signatures: needed_signatures,
            originator: sim.player.name.clone(),
            is_originator: true,
            can_sign: false,
            signatures: Vec::new(),
        }
    }
}

pub fn show_petition(state: &mut LuaState, petition: Petition) -> LuaResult<()> {
    borrow_state_mut(state)?.interaction_dialogs.petition = Some(petition);
    fire(state, "PETITION_SHOW", Vec::new())
}
