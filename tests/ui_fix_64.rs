#![cfg(feature = "client-retail")]
use crate::common::player_cast::run_with_cast_ends;
use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, input: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let common = include_str!("fixtures/ui_fix_64/common.lua");
    run_with_cast_ends(env, &format!("{input}\n{common}\n{probe}"));
}

prefork_full_ui_case! {
fn pet_squirrel(env: &WowLuaEnv) {
    replay(env, r#"local id,name="BattlePet-0-00000001","Mechanical Squirrel""#, include_str!("fixtures/ui_fix_64/pet.lua"));
}
}

prefork_full_ui_case! {
fn pet_sprite_darter(env: &WowLuaEnv) {
    replay(env, r#"local id,name="BattlePet-0-00000002","Sprite Darter Hatchling""#, include_str!("fixtures/ui_fix_64/pet.lua"));
}
}

prefork_full_ui_case! {
fn link_palomino(env: &WowLuaEnv) {
    replay(env, r#"local id,name=23227,"Swift Palomino""#, include_str!("fixtures/ui_fix_64/mount_link.lua"));
}
}

prefork_full_ui_case! {
fn link_prowler(env: &WowLuaEnv) {
    replay(env, r#"local id,name=171850,"Llothien Prowler""#, include_str!("fixtures/ui_fix_64/mount_link.lua"));
}
}

prefork_full_ui_case! {
fn mount_modified_click_inserts_selected_link_fields(env: &WowLuaEnv) {
    supply_mount_link_inputs(env);
    let script = include_str!("fixtures/ui_fix_64/mount_link_payload.lua");
    replay(env, "local clockReady = false", script);
    for (mask, first) in [(0x40, "14582:"), (0, "2404:")] {
        env.state().borrow_mut().world.retail_mount_link.display_mask = mask;
        env.exec(&format!("checkMountLinks('{first}', '57899:')")).unwrap();
    }
    remove_eligible_mount_displays(env);
    env.exec("checkMountLinks(nil, nil)").unwrap();
}
}

fn supply_mount_link_inputs(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::MountDisplayRow;
    let mut sim = env.state().borrow_mut();
    let world = &mut sim.world;
    for (id, spell) in [(6, 430), (91, 1064)] {
        world
            .mounts
            .iter_mut()
            .find(|mount| mount.mount_id == id)
            .unwrap()
            .spell_id = spell;
    }
    let rows = [
        (6, vec![(0, 0), (2404, 31), (105540, 42), (14582, 0)]),
        (91, vec![(0, 0), (57899, 0), (56658, 0)]),
    ];
    world.mount_display_rows.extend(rows.map(|(id, displays)| {
        (
            id,
            displays
                .into_iter()
                .map(|(display_id, condition_id)| MountDisplayRow {
                    display_id,
                    condition_id: Some(condition_id),
                })
                .collect(),
        )
    }));
    supply_mount_appearances(&mut world.retail_mount_link);
}

fn supply_mount_appearances(inputs: &mut wow_ui_sim::lua_api::state::RetailMountLinkInputs) {
    use wow_ui_sim::lua_api::state::MountLinkAppearance;
    inputs.display_mask = 0xC0;
    inputs.passing_conditions.insert(42);
    inputs
        .model_match_counts
        .extend([(2404, 0), (105540, 1), (57899, 2)]);
    inputs
        .appearances
        .extend([2404, 105540, 57899].map(|display| {
            (
                display,
                MountLinkAppearance {
                    replacement_display_id: 947,
                    customization_text: "IIJIIs".into(),
                },
            )
        }));
}

fn remove_eligible_mount_displays(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.world.retail_mount_link.display_mask = 0x40;
    sim.world
        .mount_display_rows
        .get_mut(&6)
        .unwrap()
        .truncate(3);
    sim.world
        .mount_display_rows
        .get_mut(&91)
        .unwrap()
        .truncate(1);
}

prefork_full_ui_case! {
fn retail_color_loader_preserves_first_catalog_color(env: &WowLuaEnv) {
    env.exec(include_str!("fixtures/ui_fix_64/catalog_colors.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn quest_expedition(env: &WowLuaEnv) {
    replay(env, r#"local id,name=80000,"The Lost Expedition""#, include_str!("fixtures/ui_fix_64/quest.lua"));
}
}

prefork_full_ui_case! {
fn quest_gates(env: &WowLuaEnv) {
    replay(env, r#"local id,name=80001,"Defending the Gates""#, include_str!("fixtures/ui_fix_64/quest.lua"));
}
}

prefork_full_ui_case! {
fn auction_sword(env: &WowLuaEnv) {
    replay(env, r#"local id=901"#, include_str!("fixtures/ui_fix_64/auction.lua"));
}
}

prefork_full_ui_case! {
fn auction_pants(env: &WowLuaEnv) {
    replay(env, r#"local id=902"#, include_str!("fixtures/ui_fix_64/auction.lua"));
}
}

prefork_full_ui_case! {
fn mount_horse(env: &WowLuaEnv) {
    replay(env, r#"local id,spell=6,458"#, include_str!("fixtures/ui_fix_64/mount_use.lua"));
}
}

prefork_full_ui_case! {
fn mount_palomino(env: &WowLuaEnv) {
    replay(env, r#"local id,spell=91,23227"#, include_str!("fixtures/ui_fix_64/mount_use.lua"));
}
}

prefork_full_ui_case! {
fn local_auction_escrow(env: &WowLuaEnv) {
    replay(env, "", include_str!("fixtures/ui_fix_64/auction_local.lua"));
}
}
