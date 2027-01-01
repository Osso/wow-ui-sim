fn mount_matches_search(mount: &crate::lua_api::state_types::MountData, search_text: &str) -> bool {
    search_text.is_empty() || mount.name.to_lowercase().contains(search_text)
}

pub fn displayed_mount(
    st: &crate::lua_api::state::SimState,
    index: i32,
) -> Option<&crate::lua_api::state_types::MountData> {
    if index <= 0 {
        return None;
    }
    let i = (index - 1) as usize;
    st.world
        .mounts
        .iter()
        .filter(|mount| mount_matches(st, mount))
        .nth(i)
}

pub fn modeled_mount_filters() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

pub fn displayed_mount_ids(st: &crate::lua_api::state::SimState) -> Vec<u32> {
    st.world
        .mounts
        .iter()
        .filter(|m| mount_matches(st, m))
        .map(|m| m.mount_id)
        .collect()
}

pub fn mount_matches(
    st: &crate::lua_api::state::SimState,
    mount: &crate::lua_api::state_types::MountData,
) -> bool {
    if !mount_matches_search(mount, &st.world.mount_search_text) {
        return false;
    }
    if !modeled_mount_filters() {
        return true;
    }
    let f = &st.world.mount_filters;
    let collected = if mount.is_collected { 1 } else { 2 };
    // INFERRED: unowned mounts belong to Not Collected even when unsummonable.
    let unusable = !mount.is_usable
        && (mount.is_collected || crate::client_profile::ACTIVE.uses_retail_model());
    if !f.collected(collected) || (unusable && !f.collected(3)) {
        return false;
    }
    f.shows_source(mount.source_type) && f.mount_type(mount.filter_type)
}
