//! Secrecy of unit identities (clean-room answer 644): a foreign unit is secret while the addon
//! restriction "Map" is active.

use std::collections::HashSet;

use crate::c_api::restricted_actions::{MAP, restriction_kind_active};
use crate::lua_api::state::{SEEDED_LOCAL_CHARACTER_GUID, SimState};

#[derive(Default)]
pub struct InstanceIdentityContext {
    /// Host-declared player-owned pet/vehicle identities exposed by known GUID aliases.
    pub player_owned_guids: HashSet<String>,
    /// Host-recorded control context. Deliberately not a secrecy input: control
    /// alone neither removes an ally exemption nor grants one to a visitor.
    pub mind_controlled_guids: HashSet<String>,
}

pub(crate) fn identity_is_secret(sim: &SimState, unit: &str) -> bool {
    let Some(guid) = super::super::unit_misc::existing_guid_for_unit(sim, unit) else {
        return false;
    };
    // INFERRED: sibling explicit classification overrides map exemptions.
    if sim.identity_secret_guids.contains(&guid) {
        return true;
    }
    restriction_kind_active(sim, MAP)
        && (!is_public_guid(sim, &guid)
            || base_of_target(unit).is_some_and(|base| identity_is_secret(sim, base)))
}

/// `party1` of `party1target`: each unit of a compound token must be public.
fn base_of_target(unit: &str) -> Option<&str> {
    unit.strip_suffix("target").filter(|base| !base.is_empty())
}

fn is_public_guid(sim: &SimState, guid: &str) -> bool {
    guid == SEEDED_LOCAL_CHARACTER_GUID
        || is_group_member(sim, guid)
        || sim.instance_identity.player_owned_guids.contains(guid)
        || super::super::unit_misc::guid_for_unit(sim, "npc") == guid
}

fn is_group_member(sim: &SimState, guid: &str) -> bool {
    sim.party_group_active && super::super::unit_misc::party_index_for_guid(sim, guid).is_some()
}
