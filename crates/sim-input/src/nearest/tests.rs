use super::{
    DirectionQuery, NearestCategory, NearestTargetList, SpatialSelection, nearest_in_direction,
};
use crate::{NearestTargetUnit, NearestTargetWorld, TargetInfo, UnitInteraction};

fn unit(guid: &str) -> TargetInfo {
    TargetInfo {
        unit_id: String::new(),
        name: guid.to_owned(),
        class_index: 1,
        level: 1,
        health: 1,
        health_max: 1,
        power: 0,
        power_max: 0,
        power_type: 0,
        power_type_name: String::new(),
        is_player: true,
        is_enemy: true,
        has_vehicle_ui: false,
        guid: guid.to_owned(),
        classification: String::new(),
        creature_type: String::new(),
        race_index: None,
        reaction: 1,
        interaction: UnitInteraction::default(),
    }
}

fn world(rows: &[(&str, [f32; 3])]) -> NearestTargetWorld {
    let candidates = rows
        .iter()
        .map(|&(guid, position)| NearestTargetUnit {
            unit: unit(guid),
            position,
            creature_type_flags: 0,
            is_ghost: false,
            feigning_death: false,
            can_attack: true,
            can_assist: false,
        })
        .collect();
    NearestTargetWorld {
        origin: [0.0; 3],
        candidates,
    }
}

fn line_world() -> NearestTargetWorld {
    world(&[
        ("a", [1.0, 0.0, 0.0]),
        ("b", [2.0, 0.0, 0.0]),
        ("c", [3.0, 0.0, 0.0]),
    ])
}

struct Session {
    world: NearestTargetWorld,
    facing: Option<f32>,
    current: Option<TargetInfo>,
    list: Option<NearestTargetList>,
}

impl Session {
    fn new(world: NearestTargetWorld) -> Self {
        Self {
            world,
            facing: Some(0.0),
            current: None,
            list: None,
        }
    }

    fn select(&mut self, category: NearestCategory, reverse: bool, now_ms: u32) -> Option<String> {
        let selected = SpatialSelection {
            category,
            reverse,
            now_ms,
            world: &self.world,
            current: self.current.as_ref(),
            facing: self.facing,
        }
        .select(&mut self.list);
        self.current = selected.clone().or(self.current.take());
        selected.map(|unit| unit.guid)
    }

    fn enemy(&mut self, reverse: bool, now_ms: u32) -> Option<String> {
        self.select(NearestCategory::Enemy, reverse, now_ms)
    }
}

#[test]
fn cone_ranks_before_distance_and_range_excludes_far_units() {
    let mut session = Session::new(world(&[
        ("side", [0.0, 4.0, 0.0]),
        ("front", [30.0, 0.0, 0.0]),
        ("far", [52.0, 0.0, 0.0]),
    ]));
    let picks = [0, 1, 2].map(|now| session.enemy(false, now).unwrap());
    assert_eq!(picks, ["front", "side", "front"]);
}

#[test]
fn cone_follows_a_nonzero_facing() {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    // The last facing puts the cone across the zero angle.
    for (facing, expected) in [
        (FRAC_PI_2, "north"),
        (PI, "west"),
        (PI + FRAC_PI_2, "south"),
        (TAU - 0.2, "east"),
    ] {
        let mut session = Session::new(world(&[
            ("east", [30.0, 0.0, 0.0]),
            ("north", [0.0, 30.0, 0.0]),
            ("west", [-30.0, 0.0, 0.0]),
            ("south", [0.0, -30.0, 0.0]),
            ("near", [3.0, 3.0, 0.0]),
        ]));
        session.facing = Some(facing);
        assert_eq!(session.enemy(false, 0).as_deref(), Some(expected));
    }
}

#[test]
fn recent_list_is_reused_without_facing_until_three_seconds() {
    for (elapsed, expected) in [(2_999, Some("b")), (3_000, None)] {
        let mut session = Session::new(line_world());
        // The build time precedes the wrap of the millisecond clock.
        let built_at = u32::MAX - 10;
        assert_eq!(session.enemy(false, built_at).as_deref(), Some("a"));
        session.facing = None;
        let next = session.enemy(false, built_at.wrapping_add(elapsed));
        assert_eq!(next.as_deref(), expected);
    }
}

#[test]
fn missing_facing_keeps_the_list_of_the_previous_category() {
    let mut session = Session::new(line_world());
    session.world.candidates[2].can_assist = true;
    assert_eq!(session.enemy(false, 0).as_deref(), Some("a"));
    session.facing = None;
    assert_eq!(session.select(NearestCategory::Friend, false, 1), None);
    assert_eq!(session.enemy(false, 2).as_deref(), Some("b"));
}

#[test]
fn reverse_wraps_on_the_reused_list() {
    let mut session = Session::new(line_world());
    let picks = [false, true, true].map(|reverse| session.enemy(reverse, 0).unwrap());
    assert_eq!(picks, ["a", "c", "b"]);
}

#[test]
fn category_change_builds_a_list_for_its_eligible_units() {
    let mut session = Session::new(line_world());
    session.world.candidates[2].can_assist = true;
    assert_eq!(session.enemy(false, 0).as_deref(), Some("a"));
    let friend = session.select(NearestCategory::Friend, false, 0);
    assert_eq!(friend.as_deref(), Some("c"));
}

#[test]
fn equal_distances_keep_the_measured_small_list_order() {
    for (count, expected) in [(2, ["b", "a"]), (3, ["b", "c"])] {
        let rows = ["a", "b", "c"].map(|guid| (guid, [4.0, 0.0, 0.0]));
        let mut session = Session::new(world(&rows[..count]));
        let picks = [0, 1].map(|now| session.enemy(false, now).unwrap());
        assert_eq!(picks, expected);
    }
}

#[test]
fn a_direction_prefers_its_cone_and_then_the_least_turn() {
    // The direction runs clockwise, so a quarter turn points to negative y.
    let choose = |rows: &[(&str, [f32; 3])], direction: f32, facing: Option<f32>| {
        let world = world(rows);
        let query = DirectionQuery {
            category: NearestCategory::Enemy,
            direction,
            cone: Some(0.1),
            facing,
        };
        nearest_in_direction(&world, &query).map(|unit| unit.guid.clone())
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    let sides = [("left", [1.0, 20.0, 0.0]), ("right", [1.0, -20.0, 0.0])];
    let cone = [("near", [2.0, 5.0, 0.0]), ("cone", [40.0, 7.0, 0.0])];
    let outside = [("wide", [5.0, 20.0, 0.0]), ("narrow", [20.0, 10.0, 0.0])];
    let far = [("far", [52.0, 0.0, 0.0])];
    let behind = [("behind", [-5.0, 0.0, 0.0])];
    assert_eq!(choose(&sides, quarter, Some(0.0)).as_deref(), Some("right"));
    assert_eq!(choose(&cone, 0.0, Some(0.0)).as_deref(), Some("cone"));
    assert_eq!(choose(&outside, 0.0, Some(0.0)).as_deref(), Some("narrow"));
    assert_eq!(choose(&far, 0.0, Some(0.0)), None);
    assert_eq!(choose(&behind, 0.0, Some(0.0)), None);
}
