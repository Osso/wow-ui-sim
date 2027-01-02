//! The capability of a mount: what the player can do with it at its place, and the speeds. The aura of the
//! mount carries its ID as the amount of effect 1, and `$j1g` reads the speeds from it (clean room answer 498).
//! `tools/gen_mount_capabilities.py` writes the table from the client tables.

use crate::client_profile::ACTIVE;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::state::SimState;
use crate::spell_description_resolver::has_aura;
use std::collections::HashMap;
use std::sync::LazyLock;

const TABLE: &str = include_str!("../../../data/blizzard/mount_capabilities.tsv");
static CAPABILITIES: LazyLock<Capabilities> = LazyLock::new(read_table);

/// The bits of `MountCapability.Flags`. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 501, 3).
/// The bit 8, under water, is not read: the simulator does not know a depth.
const ON_GROUND: i32 = 1;
const IN_FLIGHT: i32 = 2;
const ON_WATER: i32 = 4;
/// The permission of the area does not count.
const IN_ANY_AREA: i32 = 32;

#[derive(Default)]
struct Capabilities {
    by_id: HashMap<u32, Capability>,
    /// The capabilities of a mount type by their `OrderIndex`.
    by_type: HashMap<u32, Vec<u32>>,
}

struct Capability {
    flags: i32,
    riding_skill: u32,
    aura: u32,
    known_spell: u32,
    /// -1: any map.
    map: i32,
    area: u32,
    ground: i32,
    flight: i32,
    swim: i32,
}

/// The first capability of the type that the player can use. VERIFIED (clean room answer 501, 3): the check of the
/// client goes up in `OrderIndex` and stops at the first one that passes. Gaps: a `PlayerConditionID` counts as met, and a
/// capability for one area as not usable, because the simulator has neither.
pub(crate) fn usable_capability(sim: &SimState, mount_type: u32) -> Option<u32> {
    let mut places = CAPABILITIES.by_type.get(&mount_type)?.iter().copied();
    places.find(|id| is_usable(sim, &CAPABILITIES.by_id[id]))
}

fn is_usable(sim: &SimState, capability: &Capability) -> bool {
    let movement = &sim.player.movement;
    let has_flag = |flag| capability.flags & flag != 0;
    let place = if movement.swimming {
        ON_WATER
    } else {
        ON_GROUND
    };
    has_flag(place)
        && (!has_flag(IN_FLIGHT) || has_flag(IN_ANY_AREA) || sim.world.flyable_area)
        && movement
            .riding_skill
            .is_none_or(|skill| skill >= capability.riding_skill)
        && (capability.aura == 0 || has_aura(sim, capability.aura))
        && (capability.known_spell == 0 || player_knows_spell(sim, capability.known_spell))
        && (capability.map == -1 || capability.map == sim.world.instance_id)
        && capability.area == 0
}

/// The percentage behind `$j1g` (ground), `$j1f` (flight) or `$j1s` (swimming); 0 without one. Gap: `$j1d`, the
/// number of the skyriding capability, is 0 too.
pub(crate) fn speed(capability: u32, letter: char) -> i32 {
    let row = CAPABILITIES.by_id.get(&capability);
    row.map_or(0, |row| match letter {
        'g' => row.ground,
        'f' => row.flight,
        's' => row.swim,
        _ => 0,
    })
}

/// The rows of this client. Era and Anniversary have no such texts; the behavior of Wrath is UNKNOWN.
fn read_table() -> Capabilities {
    let mut table = Capabilities::default();
    for line in TABLE.lines() {
        let mut cells = line.split('\t');
        if cells.next() != Some(ACTIVE.cache_subdir()) {
            continue;
        }
        let kind = cells.next();
        let numbers: Vec<i32> = cells
            .map(|cell| cell.parse().expect("number of mount_capabilities.tsv"))
            .collect();
        let id = numbers[0] as u32;
        if kind == Some("type") {
            let places = numbers[1..].iter().map(|&place| place as u32);
            table.by_type.insert(id, places.collect());
        } else {
            table.by_id.insert(id, read_capability(&numbers[1..]));
        }
    }
    table
}

fn read_capability(cells: &[i32]) -> Capability {
    let &[
        flags,
        skill,
        aura,
        known_spell,
        map,
        area,
        ground,
        flight,
        swim,
    ] = cells
    else {
        panic!("cells of a capability in mount_capabilities.tsv");
    };
    Capability {
        flags,
        riding_skill: skill as u32,
        aura: aura as u32,
        known_spell: known_spell as u32,
        map,
        area: area as u32,
        ground,
        flight,
        swim,
    }
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-ptr")))]
mod tests {
    use super::*;

    /// The first capability of type 413 flies in each area (flags 127).
    #[test]
    fn a_capability_for_any_area_needs_no_flyable_area() {
        let mut sim = SimState::default();
        sim.world.flyable_area = false;
        assert_eq!(usable_capability(&sim, 413), Some(486));
    }
}
