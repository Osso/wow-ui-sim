//! Tests for A_Admin movement state API.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// SetMoving — IsPlayerMoving()
// ============================================================================

#[test]
fn test_set_moving_true_is_player_moving() {
    let env = env();
    let moving: bool = env
        .eval(
            r#"
            A_Admin.SetMoving(true)
            return IsPlayerMoving()
            "#,
        )
        .unwrap();
    assert!(
        moving,
        "IsPlayerMoving() should return true after SetMoving(true)"
    );
}

#[test]
fn test_set_moving_false_is_player_moving() {
    let env = env();
    let moving: bool = env
        .eval(
            r#"
            A_Admin.SetMoving(true)
            A_Admin.SetMoving(false)
            return IsPlayerMoving()
            "#,
        )
        .unwrap();
    assert!(
        !moving,
        "IsPlayerMoving() should return false after SetMoving(false)"
    );
}

#[test]
fn test_player_not_moving_by_default() {
    let env = env();
    let moving: bool = env.eval("return IsPlayerMoving()").unwrap();
    assert!(!moving, "IsPlayerMoving() should be false in default state");
}

// ============================================================================
// SetMounted — IsMounted()
// ============================================================================

#[test]
fn test_set_mounted_true() {
    let env = env();
    let mounted: bool = env
        .eval(
            r#"
            A_Admin.SetMounted(true)
            return IsMounted()
            "#,
        )
        .unwrap();
    assert!(
        mounted,
        "IsMounted() should return true after SetMounted(true)"
    );
}

#[test]
fn test_set_mounted_false() {
    let env = env();
    let mounted: bool = env
        .eval(
            r#"
            A_Admin.SetMounted(true)
            A_Admin.SetMounted(false)
            return IsMounted()
            "#,
        )
        .unwrap();
    assert!(
        !mounted,
        "IsMounted() should return false after SetMounted(false)"
    );
}

#[test]
fn test_not_mounted_by_default() {
    let env = env();
    let mounted: bool = env.eval("return IsMounted()").unwrap();
    assert!(!mounted, "IsMounted() should be false in default state");
}

// ============================================================================
// SetFlying — IsFlying()
// ============================================================================

#[test]
fn test_set_flying_true() {
    let env = env();
    let flying: bool = env
        .eval(
            r#"
            A_Admin.SetFlying(true)
            return IsFlying()
            "#,
        )
        .unwrap();
    assert!(
        flying,
        "IsFlying() should return true after SetFlying(true)"
    );
}

#[test]
fn test_set_flying_false() {
    let env = env();
    let flying: bool = env
        .eval(
            r#"
            A_Admin.SetFlying(true)
            A_Admin.SetFlying(false)
            return IsFlying()
            "#,
        )
        .unwrap();
    assert!(
        !flying,
        "IsFlying() should return false after SetFlying(false)"
    );
}

#[test]
fn test_not_flying_by_default() {
    let env = env();
    let flying: bool = env.eval("return IsFlying()").unwrap();
    assert!(!flying, "IsFlying() should be false in default state");
}

// ============================================================================
// SetFalling — IsFalling()
// ============================================================================

#[test]
fn test_set_falling_true() {
    let env = env();
    let falling: bool = env
        .eval(
            r#"
            A_Admin.SetFalling(true)
            return IsFalling()
            "#,
        )
        .unwrap();
    assert!(
        falling,
        "IsFalling() should return true after SetFalling(true)"
    );
}

#[test]
fn test_set_falling_false() {
    let env = env();
    let falling: bool = env
        .eval(
            r#"
            A_Admin.SetFalling(true)
            A_Admin.SetFalling(false)
            return IsFalling()
            "#,
        )
        .unwrap();
    assert!(
        !falling,
        "IsFalling() should return false after SetFalling(false)"
    );
}

#[test]
fn test_not_falling_by_default() {
    let env = env();
    let falling: bool = env.eval("return IsFalling()").unwrap();
    assert!(!falling, "IsFalling() should be false in default state");
}

// ============================================================================
// SetSwimming — IsSwimming()
// ============================================================================

#[test]
fn test_set_swimming_true() {
    let env = env();
    let swimming: bool = env
        .eval(
            r#"
            A_Admin.SetSwimming(true)
            return IsSwimming()
            "#,
        )
        .unwrap();
    assert!(
        swimming,
        "IsSwimming() should return true after SetSwimming(true)"
    );
}

#[test]
fn test_set_swimming_false() {
    let env = env();
    let swimming: bool = env
        .eval(
            r#"
            A_Admin.SetSwimming(true)
            A_Admin.SetSwimming(false)
            return IsSwimming()
            "#,
        )
        .unwrap();
    assert!(
        !swimming,
        "IsSwimming() should return false after SetSwimming(false)"
    );
}

#[test]
fn test_not_swimming_by_default() {
    let env = env();
    let swimming: bool = env.eval("return IsSwimming()").unwrap();
    assert!(!swimming, "IsSwimming() should be false in default state");
}

// ============================================================================
// Movement states are independent
// ============================================================================

#[test]
fn test_movement_states_are_independent() {
    let env = env();
    // Setting one movement state should not affect others.
    let (moving, mounted, flying, falling, swimming): (bool, bool, bool, bool, bool) = env
        .eval(
            r#"
            A_Admin.SetMoving(true)
            return IsPlayerMoving(), IsMounted(), IsFlying(), IsFalling(), IsSwimming()
            "#,
        )
        .unwrap();
    assert!(moving);
    assert!(!mounted);
    assert!(!flying);
    assert!(!falling);
    assert!(!swimming);
}

/// The same place as the map functions give, with one decimal.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn unit_position_is_the_world_position_of_the_player() {
    let env = env();
    env.exec(
        r#"
        local map = C_Map.GetBestMapForUnit('player')
        local place = C_Map.GetPlayerMapPosition(map, 'player')
        local continent, world = C_Map.GetWorldPosFromMapPos(map, place)
        local x, y, z, instance = UnitPosition('player')
        assert(instance == continent and z == 0, instance)
        assert(x ~= 0 and math.abs(x - world.x) < 0.06, x .. ' ' .. world.x)
        assert(y ~= 0 and math.abs(y - world.y) < 0.06, y .. ' ' .. world.y)
        assert(math.abs(x * 10 - math.floor(x * 10 + 0.5)) < 0.01, 'one decimal')
        "#,
    )
    .unwrap();
}

/// The shipped zone of the player is on one of the four continents.
#[cfg(feature = "client-wrath")]
#[test]
fn unit_position_is_a_place_on_a_continent() {
    let env = env();
    env.exec(
        r#"
        local x, y, z, map = UnitPosition('player')
        assert(x ~= 0 and y ~= 0 and z == 0)
        assert(map == 0 or map == 1 or map == 530 or map == 571, map)
        "#,
    )
    .unwrap();
}

#[test]
fn unit_position_hides_the_place_in_an_instance_and_of_other_units() {
    let env = env();
    env.exec(
        r#"
        local x, y, z, map = UnitPosition('boss1')
        assert(x == nil and y == nil and z == nil and map == 0)
        A_Admin.SetInInstance(true)
        x, y, z, map = UnitPosition('player')
        assert(x == nil and y == nil and z == nil and map == select(8, GetInstanceInfo()))
        "#,
    )
    .unwrap();
}
