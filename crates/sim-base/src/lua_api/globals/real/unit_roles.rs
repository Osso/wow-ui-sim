/// Compare existing GUIDs only; do not infer native GUID components or raid IDs.
pub fn represented_identity(
    sim: &crate::lua_api::state::SimState,
    unit: &str,
) -> Option<(String, Option<usize>)> {
    use crate::lua_api::globals::unit_misc::{
        existing_guid_for_unit, guid_for_unit, party_index_for_guid,
    };

    let guid = existing_guid_for_unit(sim, unit)?;
    if guid == guid_for_unit(sim, "player") {
        return Some((guid, None));
    }
    if !sim.party_group_active {
        return None;
    }
    party_index_for_guid(sim, &guid).map(|index| (guid, Some(index)))
}
