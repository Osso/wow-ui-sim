#![cfg(feature = "client-wowforever")]

#[test]
fn forever_original_ping_spot_uses_supplied_kit() {
    let cache = crate::common::blizzard_ui_dir();
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &cache,
        &["Blizzard_PingUI"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_PingUI"));
    for (id, kit) in [(70001, "Assist"), (70002, "Attack")] {
        env.state()
            .borrow_mut()
            .ping_texture_kits
            .by_type
            .insert(id, kit.to_string());
        env.exec_rilua_secure(&format!(r#"
            local receiver = {{pingSpotPool = CreateFramePool('FRAME', nil, 'PingSpotFrameTemplate')}}
            PingManager.ShowPingSpot(receiver, {id}, 42, 84)
            for spot in receiver.pingSpotPool:EnumerateActive() do
                assert(spot.GlowIn:GetAtlas() == 'Ping_SpotGlw_{kit}_In')
                assert(spot.GlowOut:GetAtlas() == 'Ping_SpotGlw_{kit}_Out')
                assert(spot:IsShown())
                return
            end
            error('no active ping spot')
        "#)).unwrap();
    }
}
