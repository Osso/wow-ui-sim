pub fn source_location(sim: &crate::lua_api::state::SimState, id: u64) -> Option<String> {
    let frame = sim.widgets.get(id)?;
    frame
        .source_location
        .clone()
        .or_else(|| source_location_for_owner(sim, frame.owner_addon))
}

fn source_location_for_owner(
    state: &crate::lua_api::state::SimState,
    owner_addon: Option<u16>,
) -> Option<String> {
    let addon = owner_addon.and_then(|idx| state.addons.get(idx as usize))?;
    let folder = addon.folder_name.as_str();
    if folder == "__BuiltIn" {
        return Some("Interface/FrameXML".to_string());
    }
    Some(format!("Interface/AddOns/{folder}"))
}
