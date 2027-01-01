use crate::lua_api::globals::unit_api::{
    active_group_member_index, canonical_unit, parse_party_index, parse_raid_index,
};
use crate::lua_api::state::SimState;

// INFERRED: case-sensitive exact/realm-qualified matching; short names omit realm.
fn names_match(candidate: &str, name: &str, exact: bool) -> bool {
    if exact || name.contains('-') {
        return candidate == name;
    }
    candidate.split('-').next() == Some(name)
}

pub fn resolve_member_name(sim: &SimState, name: &str, exact: bool) -> Option<String> {
    if !sim.party_group_active {
        return None;
    }
    let name = canonical_unit(sim, name);
    if matches!(name, "player" | "pet" | "vehicle") || names_match(&sim.player.name, name, exact) {
        return Some(sim.player.name.clone());
    }
    if parse_party_index(name).is_some() || parse_raid_index(name).is_some() {
        return active_group_member_index(sim, name)
            .map(|index| sim.party_members[index].name.clone());
    }
    // INFERRED: ambiguous short names do not select an arbitrary member.
    let mut matches = sim
        .party_members
        .iter()
        .filter(|member| names_match(&member.name, name, exact));
    let member = matches.next()?;
    matches.next().is_none().then(|| member.name.clone())
}

pub fn is_assistant(sim: &SimState, unit: &str) -> bool {
    let Some(name) = resolve_member_name(sim, unit, true) else {
        return false;
    };
    if sim.party_assistant_exclusions.contains(&name) {
        return false;
    }
    sim.everyone_assistant || sim.party_assistants.contains(&name)
}
