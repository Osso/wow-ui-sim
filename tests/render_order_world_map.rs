#![cfg(feature = "gui")]

#[path = "common/blizzard_addon_manifest.rs"]
mod blizzard_addon_manifest;
use crate::common;
mod render_order_support;
#[cfg(feature = "client-wrath")]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use render_order_support::*;
#[cfg(not(feature = "client-wrath"))]
use sim_gui::iced_app::compute_frame_rect;
#[cfg(not(feature = "client-wrath"))]
use std::collections::HashSet;
use wow_ui_sim::render::headless::render_batches_to_images;
#[cfg(not(feature = "client-wrath"))]
use wow_ui_sim::screen::ScreenKind;
#[cfg(feature = "client-wowforever")]
use wow_ui_sim::texture::LEVELS_SUFFIX;

#[cfg(feature = "client-wowforever")]
const MAP_TILE_RECT: &str = r#"
    local map, fileID = WorldMapFrame, {file_id}
    map:SetMapID({map_id})
    local canvas = map:GetCanvas()
    for layer in map.detailLayerPool:EnumerateActive() do
        for tile in layer.detailTilePool:EnumerateActive() do
            if tile:GetTexture() == fileID then
                assert(tile:IsVisible() and tile:GetWidth() == 256 and tile:GetHeight() == 256)
                local x, y, w, h = tile:GetScaledRect()
                local cx, cy, _, ch = canvas:GetScaledRect()
                assert(math.abs(x - cx) < 0.1 and math.abs(y + h - cy - ch) < 0.1)
                return x, 1200 - y - h, x + w, 1200 - y
            end
        end
    end
    error('original detail layer did not create the first map tile')
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_world_map_art_draws_above_overscroll_background() {
    let env = common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("ToggleWorldMap()").unwrap();
    for (map_id, file_id) in [(1436, 8067822), (1453, 8038833)] {
        let script = MAP_TILE_RECT
            .replace("{map_id}", &map_id.to_string())
            .replace("{file_id}", &file_id.to_string());
        let rect: (f32, f32, f32, f32) = env.eval(&script).unwrap();
        let batch = build_screenshot_like_batch(&env, 1600, 1200, Some("WorldMapFrame"));
        assert_map_tile_paints_over_background(&batch, file_id, rect);
    }
}

#[cfg(feature = "client-wowforever")]
fn assert_map_tile_paints_over_background(
    batch: &wow_ui_sim::render::QuadBatch,
    file_id: u32,
    rect: (f32, f32, f32, f32),
) {
    let tile = batch
        .texture_requests
        .iter()
        // The detail layer sets its tiles with TRILINEAR.
        .find(|request| request.path == format!("{file_id}{LEVELS_SUFFIX}"))
        .expect("original map tile must emit a texture quad");
    assert_map_tile_quad_bounds(quad_bounds(batch, tile), rect);
    let background = batch
        .texture_requests
        .iter()
        .filter(|request| {
            request
                .path
                .to_ascii_lowercase()
                .contains("gamepadmapbackgroundtile")
        })
        .max_by_key(|request| request.vertex_start)
        .expect("visible overscroll backdrop");
    assert!(
        background.vertex_start < tile.vertex_start,
        "map tile {file_id} must paint above the overscroll backdrop ({} < {})",
        background.vertex_start,
        tile.vertex_start
    );
}

#[cfg(feature = "client-wowforever")]
fn assert_map_tile_quad_bounds(bounds: (f32, f32, f32, f32), rect: (f32, f32, f32, f32)) {
    for (actual, expected) in [
        (bounds.0, rect.0),
        (bounds.1, rect.1),
        (bounds.2, rect.2),
        (bounds.3, rect.3),
    ] {
        assert!(
            (actual - expected).abs() < 0.5,
            "map tile quad {bounds:?} must match {rect:?}"
        );
    }
}

/// The path and the bounds of each texture that touches the strip.
fn textures_in_strip(
    batch: &wow_ui_sim::render::QuadBatch,
    (x, y, width, height): (u32, u32, u32, u32),
) -> Vec<(&str, (f32, f32, f32, f32))> {
    let strip = (x as f32, y as f32, width as f32, height as f32);
    let requests = batch.texture_requests.iter();
    requests
        .filter(|request| request_overlaps_rect(batch, request, strip))
        .map(|request| (request.path.as_str(), quad_bounds(batch, request)))
        .collect()
}

#[cfg(not(feature = "client-wrath"))]
fn env_for_the_strip() -> wow_ui_sim::lua_api::WowLuaEnv {
    env_with_isolated_world_map_ui()
}

/// The Wrath map is in `FrameXML/WorldMapFrame.xml`, so no addon list loads it. Only its small
/// window leaves a strip free. The buffs show their remaining time inside the strip.
#[cfg(feature = "client-wrath")]
fn env_for_the_strip() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(
        r#"
        A_Admin.ClearBuffs()
        A_Admin.SetZone("Elwynn Forest", 12)
        SetCVar("miniWorldMap", 1)
        WorldMap_ToggleSizeDown()
        -- The tracking button flashes for one second after the login (Minimap.lua:470).
        UIFrameFadeRemoveFrame(MiniMapTrackingButtonShine)
        MiniMapTrackingButtonShine:SetAlpha(0)
        "#,
    )
    .expect("select the small map window");
    env
}

#[cfg(not(feature = "client-wrath"))]
fn open_map_below_the_strip(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    open_world_map(env);
}

/// `Bindings.xml:669` and `Minimap.xml:401` open the Wrath map with `ToggleFrame`.
#[cfg(feature = "client-wrath")]
fn open_map_below_the_strip(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    env.exec("ToggleFrame(WorldMapFrame)")
        .expect("open the world map");
    wow_ui_sim::startup::process_pending_timers(env);
    wow_ui_sim::startup::fire_one_on_update_tick(env);
    let top: f64 = env
        .eval("return UIParent:GetHeight() - WorldMapFrame:GetTop()")
        .unwrap();
    assert!((80.0..200.0).contains(&top), "map top at {top}");
}

#[test]
fn opening_world_map_does_not_darken_the_strip_above_the_panel() {
    let env = env_for_the_strip();
    // `open_world_map` ticks once: give the baseline the same tick.
    wow_ui_sim::startup::process_pending_timers(&env);
    wow_ui_sim::startup::fire_one_on_update_tick(&env);

    let baseline_batch = build_screenshot_like_batch(&env, 1024, 768, None);

    env.exec("SetCVarBitfield('closedInfoFrames', LE_FRAME_TUTORIAL_WORLD_MAP_FRAME, true)")
        .expect("failed to mark the world map tutorial as seen");
    open_map_below_the_strip(&env);
    let map_is_shown: bool = env.eval("return WorldMapFrame:IsVisible()").unwrap();
    assert!(map_is_shown, "the second picture must show the map");

    let world_map_batch = build_screenshot_like_batch(&env, 1024, 768, None);
    // One device for both pictures: the first `render_to_image` of a process draws
    // uncompressed textures, a later one compressed textures.
    let renders = render_batches_to_images(
        &[&baseline_batch, &world_map_batch],
        &mut make_texture_manager(),
        1024,
        768,
        None,
    )
    .expect("headless render");

    let strip_rect = (80, 0, 820, 80);
    let diffs = diff_pixels_in_rect(&renders[0], &renders[1], strip_rect, 8);

    let texture_matches = textures_in_strip(&world_map_batch, strip_rect);
    let baseline_textures = textures_in_strip(&baseline_batch, strip_rect);
    let map_rect: String = env
        .eval("return strjoin(' ', tostringall(WorldMapFrame:GetRect()))")
        .unwrap();

    let solid_matches: Vec<_> = world_map_batch
        .vertices
        .chunks_exact(4)
        .enumerate()
        .filter_map(|(quad_idx, verts)| {
            if verts[0].tex_index != -1 {
                return None;
            }
            let vertex_start = quad_idx * 4;
            let bounds = vertex_range_bounds(&world_map_batch, vertex_start, 4);
            bounds_overlap_rect(
                bounds,
                (
                    strip_rect.0 as f32,
                    strip_rect.1 as f32,
                    strip_rect.2 as f32,
                    strip_rect.3 as f32,
                ),
            )
            .then_some((quad_idx, bounds, verts[0].color, verts[0].flags))
        })
        .collect();

    assert!(
        diffs.is_empty(),
        "world map should not change the strip above its panel; diff_count={} first_diff={:?} map_rect={map_rect} before={baseline_textures:#?} textures={texture_matches:#?} solids={solid_matches:#?}",
        diffs.len(),
        diffs.first()
    );
}

// The quest log of these clients has no questlog-icon-ticksquare atlas; Wrath has no QuestMapFrame.
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn world_map_quest_track_checkboxes_use_high_res_checkbox_atlas() {
    let env = env_with_isolated_world_map();
    let state = env.state().borrow();
    let quest_map_id = state
        .widgets
        .get_id_by_name("QuestMapFrame")
        .expect("QuestMapFrame should exist after opening the world map");

    let checkbox_ids: Vec<u64> = state
        .widgets
        .iter_ids()
        .filter(|&id| {
            let Some(frame) = state.widgets.get(id) else {
                return false;
            };
            frame.atlas.as_deref() == Some("questlog-icon-ticksquare")
                && is_descendant_of(&state.widgets, id, quest_map_id)
        })
        .collect();

    assert!(
        !checkbox_ids.is_empty(),
        "world map quest log should contain questlog-icon-ticksquare textures"
    );

    for id in checkbox_ids {
        let frame = state
            .widgets
            .get(id)
            .expect("checkbox texture should still exist");
        let texture = frame
            .texture
            .as_deref()
            .expect("checkbox texture should resolve to a texture path");
        assert!(
            texture.to_ascii_lowercase().contains("questlogframe2x"),
            "quest log checkbox atlas should prefer the 2x texture path, got {texture}"
        );
        assert_eq!(
            frame.width, 14.0,
            "checkbox texture width should stay logical 14px"
        );
        assert_eq!(
            frame.height, 14.0,
            "checkbox texture height should stay logical 14px"
        );
    }
}

// The quest log of these clients has no questlog-icon-ticksquare atlas; Wrath has no QuestMapFrame.
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn world_map_quest_track_checkbox_quads_match_texture_layout_bounds() {
    let env = env_with_isolated_world_map();
    let batch = build_screenshot_like_batch(&env, 1024, 768, None);
    let state = env.state().borrow();
    let quest_map_id = state
        .widgets
        .get_id_by_name("QuestMapFrame")
        .expect("QuestMapFrame should exist after opening the world map");

    let checkbox_ids: Vec<u64> = state
        .widgets
        .iter_ids()
        .filter(|&id| {
            let Some(frame) = state.widgets.get(id) else {
                return false;
            };
            frame.atlas.as_deref() == Some("questlog-icon-ticksquare")
                && is_descendant_of(&state.widgets, id, quest_map_id)
        })
        .collect();

    assert!(
        !checkbox_ids.is_empty(),
        "world map quest log should contain questlog-icon-ticksquare textures"
    );

    for id in checkbox_ids {
        let frame = state
            .widgets
            .get(id)
            .expect("checkbox texture should still exist");
        let expected_path = request_path_for_frame_texture(
            frame
                .texture
                .as_deref()
                .expect("checkbox texture should resolve to a texture path"),
            frame.atlas_tex_coords,
        );
        let rect = compute_frame_rect(&state.widgets, id, 1024.0, 768.0);
        let expected_bounds = (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);

        let matching_bounds: Vec<_> = batch
            .texture_requests
            .iter()
            .filter(|request| request.path == expected_path)
            .map(|request| quad_bounds(&batch, request))
            .filter(|bounds| {
                let width_matches = (bounds.2 - bounds.0 - rect.width).abs() < 0.1;
                let height_matches = (bounds.3 - bounds.1 - rect.height).abs() < 0.1;
                let overlaps = bounds_overlap_rect(
                    *bounds,
                    (rect.x, rect.y, rect.width.max(0.1), rect.height.max(0.1)),
                );
                width_matches && height_matches && overlaps
            })
            .collect();

        assert!(
            !matching_bounds.is_empty(),
            "checkbox quad should match texture layout bounds; id={id} expected_path={expected_path} expected_bounds={expected_bounds:?}"
        );
    }
}

// Wrath has no Blizzard_Channels addon.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn isolated_world_map_dependency_closure_loads_declared_dependencies() {
    let ui = blizzard_ui_dir();
    let addons =
        discover_blizzard_addon_closure_for_screen(&ui, ScreenKind::Game, &["Blizzard_Channels"]);
    let loaded: HashSet<_> = addons.iter().map(|(name, _)| name.as_str()).collect();

    assert!(
        loaded.contains("Blizzard_SocialToast"),
        "dependency closure should include Blizzard_SocialToast when Blizzard_Channels is requested; loaded={loaded:?}"
    );
}

// Wrath has no voice chat prompt.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn voice_chat_prompt_renders_below_world_map_panel_in_combined_stack() {
    let env = env_with_isolated_world_map_ui();
    open_world_map(&env);
    env.exec(
        r#"
        VoiceChatPromptActivateChannel:ClearAllPoints();
        VoiceChatPromptActivateChannel:SetPoint("CENTER", WorldMapFrame, "CENTER", 0, 0);
        VoiceChatPromptActivateChannel:SetAlpha(1);
        VoiceChatPromptActivateChannel:Show();
    "#,
    )
    .expect("failed to show voice chat prompt over world map");
    wow_ui_sim::startup::process_pending_timers(&env);
    wow_ui_sim::startup::fire_one_on_update_tick(&env);

    let buckets = build_strata_buckets(&env);
    let flattened: Vec<u64> = buckets.iter().flatten().copied().collect();
    let state = env.state().borrow();

    let prompt_id = state
        .widgets
        .get_id_by_name("VoiceChatPromptActivateChannel")
        .expect("voice prompt should exist");
    let world_map_id = state
        .widgets
        .get_id_by_name("WorldMapFrame")
        .expect("world map should exist");
    // The windowed Classic map shows its own border and stays in the MEDIUM strata.
    let (border_key, border_strata) = if common::is_classic_ui_profile() {
        ("MiniBorderFrame", "MEDIUM")
    } else {
        ("BorderFrame", "HIGH")
    };
    let border_id = state
        .widgets
        .get(world_map_id)
        .and_then(|frame| frame.children_keys.get(border_key))
        .copied()
        .expect("world map border frame should exist");

    let prompt = state.widgets.get(prompt_id).unwrap();
    let border = state.widgets.get(border_id).unwrap();

    assert_eq!(prompt.frame_strata.as_str(), "LOW");
    assert_eq!(border.frame_strata.as_str(), border_strata);

    let prompt_pos = flattened
        .iter()
        .position(|&id| id == prompt_id)
        .expect("voice prompt should be in render list");
    let border_pos = flattened
        .iter()
        .position(|&id| id == border_id)
        .expect("world map border should be in render list");

    assert!(
        prompt_pos < border_pos,
        "voice prompt should render before world map border when both overlap; prompt_pos={prompt_pos}, border_pos={border_pos}"
    );
}

// Wrath has no chat voice button and no WorldMapFrame.BorderFrame.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn chat_frame_voice_button_overlaps_world_map_but_renders_below_panel_border() {
    let env = env_with_isolated_world_map_ui();
    open_world_map(&env);

    let buckets = build_strata_buckets(&env);
    let flattened: Vec<u64> = buckets.iter().flatten().copied().collect();
    let state = env.state().borrow();

    let world_map_id = state
        .widgets
        .get_id_by_name("WorldMapFrame")
        .expect("world map should exist");
    let border_id = state
        .widgets
        .get(world_map_id)
        .and_then(|frame| {
            // Classic shows MiniBorderFrame instead while the map is small.
            ["BorderFrame", "MiniBorderFrame"]
                .iter()
                .filter_map(|key| frame.children_keys.get(*key).copied())
                .find(|id| state.widgets.get(*id).is_some_and(|border| border.visible))
        })
        .expect("world map should show a border frame");
    let voice_button_id = state
        .widgets
        .get_id_by_name("ChatFrameChannelButton")
        .expect("chat voice button should exist");
    let voice_icon_id = state
        .widgets
        .get(voice_button_id)
        .and_then(|frame| frame.children_keys.get("Icon"))
        .copied()
        .expect("chat voice button icon should exist");

    let world_map_rect = compute_frame_rect(&state.widgets, world_map_id, 1024.0, 768.0);
    let voice_button_rect = compute_frame_rect(&state.widgets, voice_button_id, 1024.0, 768.0);
    let voice_icon = state.widgets.get(voice_icon_id).unwrap();
    let border = state.widgets.get(border_id).unwrap();

    assert_eq!(
        voice_icon.atlas.as_deref(),
        Some("chatframe-button-icon-voicechat")
    );
    // The Classic XML gives the border no strata (Blizzard_WorldMap.xml:59,121), so it
    // has the MEDIUM strata of the map; the chat button is LOW.
    let border_strata = if cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        "MEDIUM"
    } else {
        "HIGH"
    };
    assert_eq!(border.frame_strata.as_str(), border_strata);

    let overlaps_horizontally = voice_button_rect.x < world_map_rect.x + world_map_rect.width
        && voice_button_rect.x + voice_button_rect.width > world_map_rect.x;
    let overlaps_vertically = voice_button_rect.y < world_map_rect.y + world_map_rect.height
        && voice_button_rect.y + voice_button_rect.height > world_map_rect.y;
    assert!(
        overlaps_horizontally && overlaps_vertically,
        "chat voice button should overlap world map bounds at 1024x768; button={voice_button_rect:?} map={world_map_rect:?}"
    );

    let voice_button_pos = flattened
        .iter()
        .position(|&id| id == voice_button_id)
        .expect("chat voice button should be in render list");
    let border_pos = flattened
        .iter()
        .position(|&id| id == border_id)
        .expect("world map border should be in render list");

    assert!(
        voice_button_pos < border_pos,
        "chat voice button should render before world map border even though the layouts overlap; button_pos={voice_button_pos}, border_pos={border_pos}"
    );
}
