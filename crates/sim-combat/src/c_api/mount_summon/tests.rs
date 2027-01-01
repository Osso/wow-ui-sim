//! The speed line of a mount aura (clean room answer 498).

use super::*;
use crate::spell_description_resolver::{
    ShownAura, resolve_aura_description, resolve_tooltip_description,
};

const BROWN_HORSE: u32 = 6;
const ASHES_OF_ALAR: u32 = 183;
/// The capabilities for flight need the aura of steady flight on Retail and PTR, and the license on Mists.
const FLIGHT_NEED: u32 = if cfg!(feature = "client-mists") {
    90_267
} else {
    404_468
};

fn state(riding_skill: u32) -> SimState {
    let mut sim = SimState::default();
    sim.player.buffs.clear();
    sim.player.movement.riding_skill = Some(riding_skill);
    sim
}

/// The text of the aura after the summon of the mount.
fn aura_line(sim: &mut SimState, mount_id: u32) -> String {
    change_mount_aura(sim, Some(mount_id));
    sim.world.active_mount_id = Some(mount_id);
    let aura = sim.player.buffs.last().expect("the mount aura");
    let input = sim.aura_tooltip_inputs.get(&aura.aura_instance_id);
    let shown = ShownAura {
        spell_id: aura.spell_id as u32,
        caster: "player",
        caster_name: "Caster",
        points: input.and_then(|input| input.points.as_deref()),
    };
    resolve_aura_description(sim, shown).trim_end().to_owned()
}

#[test]
fn a_ground_mount_has_the_speed_of_the_riding_skill() {
    for (skill, line) in [
        (0, ""),
        (75, "Increases ground speed by 60%."),
        (150, "Increases ground speed by 100%."),
    ] {
        assert_eq!(aura_line(&mut state(skill), BROWN_HORSE), line, "{skill}");
    }
}

#[test]
fn a_flying_mount_has_its_flight_speed_where_the_player_can_fly() {
    let mut sim = state(225);
    sim.known_spells.insert(FLIGHT_NEED);
    let mut need = crate::lua_api::game_data::player_aura(&sim, 458).expect("an aura");
    need.spell_id = FLIGHT_NEED as i32;
    sim.player.buffs.push(need);
    sim.world.instance_id = 0;
    let ground = "Increases ground speed by 100%.";
    assert_eq!(aura_line(&mut sim, ASHES_OF_ALAR), ground, "no flight here");
    change_mount_aura(&mut sim, None);
    assert!(
        sim.aura_tooltip_inputs.is_empty(),
        "the capability ends with the aura"
    );
    sim.world.active_mount_id = None;
    sim.world.flyable_area = true;
    let flight = if cfg!(feature = "client-mists") {
        "Increases flight speed by 150%."
    } else {
        "Increases steady flight speed by 220%."
    };
    assert_eq!(
        aura_line(&mut sim, ASHES_OF_ALAR),
        format!("{ground} {flight}")
    );
}

#[test]
fn a_spell_link_of_a_mount_has_no_speed() {
    let sim = state(150);
    let brown_horse = spell_of_mount(&sim, BROWN_HORSE).expect("the horse");
    let link = resolve_tooltip_description(&sim, brown_horse, false).text;
    assert!(!link.contains("speed by"), "{link}");
    let without_buff = ShownAura {
        spell_id: brown_horse,
        caster: "player",
        caster_name: "Caster",
        points: None,
    };
    assert_eq!(resolve_aura_description(&sim, without_buff), "");
}
