#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;

#[test]
fn weapon_slots_open_with_looks() {
    let env = forever_game_env();
    env.exec(include_str!("fixtures/wardrobe_weapon_slots.lua"))
        .unwrap();
}
