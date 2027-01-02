//! Map blob frames: their state, render geometry and hit test.

use super::env;
use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry_with_quest_blobs};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::quest_poi_blobs::EXPEDITION_MAP_ID;

fn build_strata_buckets(env: &WowLuaEnv) -> Vec<Vec<u64>> {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let _ = state.get_strata_buckets();
    state.strata_buckets.as_ref().unwrap().clone()
}

fn build_quads(env: &WowLuaEnv) -> sim_gui::render::QuadBatch {
    let buckets = build_strata_buckets(env);
    let state = env.state().borrow();
    build_quad_batch_for_registry_with_quest_blobs(
        RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
            .quest_blobs(Some(&state.quest_blobs)),
    )
}

#[test]
fn test_draw_blob_stores_quest_id() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "TestPOI", UIParent)
        poi:SetMapID(EXPEDITION_MAP)
        poi:DrawBlob(80000, true)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let poi_id = state.widgets.get_id_by_name("TestPOI").unwrap();
    let blob = state.quest_blobs.get(&poi_id).unwrap();
    assert_eq!(blob.map_id, EXPEDITION_MAP_ID);
    assert_eq!(blob.active_quests, vec![80000]);
}

#[test]
fn test_draw_blob_emits_fill_geometry_into_render_batch() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "RenderPOI", UIParent)
        poi:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -120)
        poi:SetSize(200, 180)
        poi:SetMapID(EXPEDITION_MAP)
        poi:SetFillTexture("Interface/QuestBlobFill")
        poi:SetFillAlpha(0.75)
        poi:DrawBlob(80000, true)
    "#,
    )
    .unwrap();

    let batch = build_quads(&env);
    assert!(
        batch
            .texture_requests
            .iter()
            .any(|request| request.path == "Interface/QuestBlobFill"),
        "DrawBlob should enqueue the configured fill texture for rendering"
    );
    assert!(
        batch
            .texture_requests
            .iter()
            .filter(|request| request.path == "Interface/QuestBlobFill")
            .all(|request| request.vertex_count > 0),
        "DrawBlob should emit blob-specific geometry for the configured fill texture"
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_selected_quest_uses_original_blob_fill_and_border_opacity() {
    let env = crate::visible_ui_defects::retail_visible_ui_env(true);
    env.exec("ToggleQuestLog(); QuestMapFrame_ShowQuestDetails(80000)")
        .unwrap();
    assert_blob_render_alpha(&env, 128.0 / 255.0, 192.0 / 255.0);
    env.exec(
        r#"
        for pin in WorldMapFrame:EnumeratePinsByTemplate('QuestBlobPinTemplate') do
            pin:SetFillAlpha(64)
            pin:SetBorderAlpha(128)
        end
    "#,
    )
    .unwrap();
    assert_blob_render_alpha(&env, 64.0 / 255.0, 128.0 / 255.0);
}

#[cfg(feature = "client-retail")]
fn assert_blob_render_alpha(env: &WowLuaEnv, fill: f32, border: f32) {
    let batch = build_quads(env);
    for (texture, expected) in [
        ("UI-QuestBlob-Inside", fill),
        ("UI-QuestBlob-Outside", border),
    ] {
        let requests = batch
            .texture_requests
            .iter()
            .filter(|r| r.path.ends_with(texture))
            .collect::<Vec<_>>();
        assert!(!requests.is_empty(), "missing {texture}");
        for request in requests {
            let start = request.vertex_start as usize;
            let end = start + request.vertex_count as usize;
            assert!(
                batch.vertices[start..end]
                    .iter()
                    .all(|v| (v.color[3] - expected).abs() < 0.001),
                "{texture}: {expected}"
            );
        }
    }
}

#[test]
fn test_draw_blob_multiple_quests() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "TestPOI2", UIParent)
        poi:DrawBlob(80000, true)
        poi:DrawBlob(80001, true)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let poi_id = state.widgets.get_id_by_name("TestPOI2").unwrap();
    let blob = state.quest_blobs.get(&poi_id).unwrap();
    assert_eq!(blob.active_quests, vec![80000, 80001]);
}

#[test]
fn test_draw_blob_no_duplicates() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "TestPOI3", UIParent)
        poi:DrawBlob(80000, true)
        poi:DrawBlob(80000, true)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let poi_id = state.widgets.get_id_by_name("TestPOI3").unwrap();
    let blob = state.quest_blobs.get(&poi_id).unwrap();
    assert_eq!(
        blob.active_quests,
        vec![80000],
        "Should not duplicate quest IDs"
    );
}

#[test]
fn test_draw_none_clears_blobs() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "TestPOI4", UIParent)
        poi:DrawBlob(80000, true)
        poi:DrawBlob(80001, true)
        poi:DrawNone()
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let poi_id = state.widgets.get_id_by_name("TestPOI4").unwrap();
    let blob = state.quest_blobs.get(&poi_id).unwrap();
    assert!(
        blob.active_quests.is_empty(),
        "DrawNone should clear all blobs"
    );
}

#[test]
fn test_draw_none_clears_rendered_blob_geometry() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "RenderPOIClear", UIParent)
        poi:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -120)
        poi:SetSize(200, 180)
        poi:SetMapID(EXPEDITION_MAP)
        poi:SetFillTexture("Interface/QuestBlobFill")
        poi:SetFillAlpha(0.75)
        poi:DrawBlob(80000, true)
        poi:DrawNone()
    "#,
    )
    .unwrap();

    let batch = build_quads(&env);
    assert!(
        !batch
            .texture_requests
            .iter()
            .any(|request| request.path == "Interface/QuestBlobFill"),
        "DrawNone should remove blob-specific fill geometry from the render batch"
    );
}

#[test]
fn test_quest_blob_render_inputs_persist_on_first_setter_use() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "TestPOIStyled", UIParent)
        poi:SetFillTexture("Interface\\WorldMap\\UI-QuestBlob-Inside")
        poi:SetBorderTexture("Interface\\WorldMap\\UI-QuestBlob-Outside")
        poi:SetFillAlpha(128)
        poi:SetBorderAlpha(192)
        poi:SetBorderScalar(1.0)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let poi_id = state.widgets.get_id_by_name("TestPOIStyled").unwrap();
    let blob = state.quest_blobs.get(&poi_id).unwrap();
    assert!(blob.active_quests.is_empty());
    assert_eq!(
        blob.fill_texture.as_deref(),
        Some("Interface\\WorldMap\\UI-QuestBlob-Inside")
    );
    assert_eq!(
        blob.border_texture.as_deref(),
        Some("Interface\\WorldMap\\UI-QuestBlob-Outside")
    );
    assert_eq!(blob.fill_alpha, Some(128.0));
    assert_eq!(blob.border_alpha, Some(192.0));
    assert_eq!(blob.border_scalar, Some(1.0));
}

#[test]
fn test_set_map_id_and_get_map_id() {
    let env = env();

    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "TestPOI5", UIParent)
        poi:SetMapID(37)
    "#,
    )
    .unwrap();

    let map_id: i32 = env.eval("return TestPOI5:GetMapID()").unwrap();
    assert_eq!(map_id, 37);
}

/// `WorldMapFrame.lua:1929` of 3.3.5 reads a quest log row and an objective count; the
/// later clients give a quest ID and a blob count. Both forms become `(quest ID, blobs)`.
const HOVERED_QUEST: &str = r#"
    function HoveredQuest(poi, x, y)
        local quest, count = poi:UpdateMouseOverTooltip(x, y)
        if not IS_WRATH or not quest then return quest or 0, count or 0 end
        assert(count == GetNumQuestLeaderBoards(quest), "objective count")
        return tonumber(GetQuestLink(quest):match("quest:(%d+)")), 1
    end
"#;

fn env_with_hovered_quest() -> WowLuaEnv {
    let env = env();
    env.exec(&format!(
        "IS_WRATH = {}\n{HOVERED_QUEST}",
        cfg!(feature = "client-wrath")
    ))
    .unwrap();
    env
}

#[test]
fn test_update_mouse_over_tooltip_hit() {
    let env = env_with_hovered_quest();

    // Quest 80000 blob is centered around (0.45, 0.58)
    let quest_id: i32 = env
        .eval(
            r#"
        local poi = CreateFrame("QuestPOIFrame", "HitTestPOI", UIParent)
        poi:SetMapID(EXPEDITION_MAP)
        poi:DrawBlob(80000, true)
        return (HoveredQuest(poi, 0.45, 0.58))
    "#,
        )
        .unwrap();
    assert_eq!(quest_id, 80000, "Should hit quest 80000 blob");
}

#[test]
fn test_update_mouse_over_tooltip_returns_first_matching_quest_and_blob_count() {
    let env = env_with_hovered_quest();

    let (quest_id, blob_count): (i32, i32) = env
        .eval(
            r#"
        local poi = CreateFrame("QuestPOIFrame", "OrderedHitPOI", UIParent)
        poi:SetMapID(ELWYNN_MAP)
        poi:DrawBlob(80001, true)
        poi:DrawBlob(80002, true)
        return HoveredQuest(poi, 0.74, 0.77)
    "#,
        )
        .unwrap();

    assert_eq!(
        quest_id, 80001,
        "Should return the first matching active quest"
    );
    assert_eq!(blob_count, 1, "Should report the number of matching blobs");
}

#[test]
fn test_update_mouse_over_tooltip_miss() {
    let env = env();

    let is_nil: bool = env
        .eval(
            r#"
        local poi = CreateFrame("QuestPOIFrame", "MissPOI", UIParent)
        poi:SetMapID(EXPEDITION_MAP)
        poi:DrawBlob(80000, true)
        local qid = poi:UpdateMouseOverTooltip(0.1, 0.1)
        return qid == nil
    "#,
        )
        .unwrap();
    assert!(is_nil, "Point outside blob should return nil");
}

#[test]
fn test_update_mouse_over_tooltip_no_blobs() {
    let env = env();

    let is_nil: bool = env
        .eval(
            r#"
        local poi = CreateFrame("QuestPOIFrame", "EmptyPOI", UIParent)
        local qid = poi:UpdateMouseOverTooltip(0.5, 0.5)
        return qid == nil
    "#,
        )
        .unwrap();
    assert!(is_nil, "No active blobs should return nil");
}

#[test]
fn test_get_tooltip_index_identity() {
    let env = env();

    let result: i32 = env
        .eval(
            r#"
        local poi = CreateFrame("QuestPOIFrame", "TooltipIdxPOI", UIParent)
        return poi:GetTooltipIndex(3)
    "#,
        )
        .unwrap();
    assert_eq!(result, 3, "GetTooltipIndex should return the input index");
}

#[test]
fn test_get_tooltip_index_first() {
    let env = env();

    let result: i32 = env
        .eval(
            r#"
        local poi = CreateFrame("QuestPOIFrame", "TooltipIdxPOI2", UIParent)
        return poi:GetTooltipIndex(1)
    "#,
        )
        .unwrap();
    assert_eq!(result, 1);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_scenario_blob_refresh_renders_only_the_selected_map() {
    use wow_ui_sim::lua_api::state::ScenarioMapPois;
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &[
            "Blizzard_WorldMap",
            "Blizzard_FrameXML",
            "Blizzard_UIParentPanelManager",
        ],
        &[],
        |env, _| {
            let mut sim = env.state().borrow_mut();
            sim.scenario.in_scenario = true;
            sim.scenario_presentation.map_pois.insert(
                2248,
                ScenarioMapPois {
                    polygons: vec![vec![(0.1, 0.1), (0.5, 0.1), (0.5, 0.5)]],
                    ..Default::default()
                },
            );
            drop(sim);
            env.exec(SCENARIO_BLOB_TEST).unwrap();
            for (map, visible) in [(2248, true), (84, false)] {
                env.exec(&format!(
                    "ScenarioBlobTest:SetMapID({map}); ScenarioBlobTest:Refresh()"
                ))
                .unwrap();
                let batch = build_quads(env);
                assert_eq!(
                    batch
                        .texture_requests
                        .iter()
                        .any(|request| request.path.ends_with("UI-QuestBlob-Inside")),
                    visible
                );
            }
        },
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const SCENARIO_BLOB_TEST: &str = r#"
    ScenarioBlobTest = assert((WorldMapFrame:EnumeratePinsByTemplate('ScenarioBlobPinTemplate')()))
    ScenarioBlobTest:SetParent(UIParent)
    ScenarioBlobTest:ClearAllPoints()
    ScenarioBlobTest:SetSize(200, 200)
    ScenarioBlobTest:SetPoint('CENTER')
    ScenarioBlobTest:Show()
"#;

#[test]
#[cfg(not(feature = "client-wrath"))]
fn draw_all_draws_the_quests_of_the_log_and_the_count_follows_the_mouse() {
    let env = env();
    env.exec(
        r#"
        local poi = CreateFrame("QuestPOIFrame", "DrawAllPOI", UIParent)
        poi:SetMapID(EXPEDITION_MAP)
        poi:EnableMerging(true)
        poi:EnableSmoothing(true)
        poi:SetMergeThreshold(0.1)
        poi:SetNumSplinePoints(8)
        assert(poi:GetNumTooltips() == 0)
        poi:DrawBlob(80000, true)
        poi:UpdateMouseOverTooltip(0.45, 0.58)
        assert(poi:GetNumTooltips() == 1, "one area under the mouse")
        poi:UpdateMouseOverTooltip(0.1, 0.1)
        assert(poi:GetNumTooltips() == 0, "no area under the mouse")
        poi:DrawNone()
        poi:DrawAll()
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let entries = &state.quest_log_entries.entries;
    let log: Vec<u32> = entries.iter().map(|entry| entry.quest_id as u32).collect();
    assert!(!log.is_empty(), "the quest log has quests");
    let poi_id = state.widgets.get_id_by_name("DrawAllPOI").unwrap();
    assert_eq!(state.quest_blobs[&poi_id].active_quests, log);
}

/// The player pin of a map turns with the player, a unit without a position has no pin, and
/// nothing is drawn before `FinalizeUnits`.
#[test]
fn a_unit_position_frame_draws_its_finalized_units() {
    let env = env();
    env.exec(
        r#"
        local pins = CreateFrame("UnitPositionFrame", "TestUnitPins", UIParent)
        pins:SetSize(200, 100)
        pins:SetPoint("TOPLEFT", 50, -60)
        pins:SetUiMapID(C_Map.GetBestMapForUnit("player"))
        pins:AddUnit("player", "UI-WorldMapArrow", 20, 10, 1, 0.5, 0.25, 1, 7, true)
        pins:AddUnit("party1", "WhiteCircle-RaidBlips", 20, 20, 1, 1, 1, 1, 7, false)
        "#,
    )
    .unwrap();
    assert!(drawn_pin_quads(&env).is_empty());

    env.exec("TestUnitPins:FinalizeUnits()").unwrap();
    let upright = drawn_pin_quads(&env);
    assert_eq!(upright.len(), 1);
    assert_eq!(upright[0][0].color, [1.0, 0.5, 0.25, 1.0]);
    let (x, y) = pin_center(&env);
    assert_near(upright[0][0].position, [x - 10.0, y - 5.0]);

    env.state().borrow_mut().player.facing = Some(std::f64::consts::FRAC_PI_2);
    let west = drawn_pin_quads(&env);
    assert_near(west[0][0].position, [x - 5.0, y + 10.0]);
}

/// The vertices of each quad that requests the arrow or the group dot.
fn drawn_pin_quads(env: &WowLuaEnv) -> Vec<Vec<sim_gui::render::QuadVertex>> {
    let buckets = build_strata_buckets(env);
    let state = env.state().borrow();
    let pins = wow_ui_sim::c_api::c_map::unit_pins(&state);
    let batch = build_quad_batch_for_registry_with_quest_blobs(
        RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
            .unit_pins(Some(&pins)),
    );
    batch
        .texture_requests
        .iter()
        .filter(|request| {
            let path = request.path.to_ascii_lowercase();
            path.contains("uiworldmaparrow") || path.contains("partyraidblips")
        })
        .map(|request| {
            let first = request.vertex_start as usize;
            batch.vertices[first..first + request.vertex_count as usize].to_vec()
        })
        .collect()
}

fn pin_center(env: &WowLuaEnv) -> (f32, f32) {
    let (x, y): (f64, f64) = env
        .eval(
            r#"
            local map = C_Map.GetBestMapForUnit("player")
            return C_Map.GetPlayerMapPosition(map, "player"):GetXY()
            "#,
        )
        .unwrap();
    (50.0 + 200.0 * x as f32, 60.0 + 100.0 * y as f32)
}

fn assert_near(actual: [f32; 2], expected: [f32; 2]) {
    let near = |index: usize| (actual[index] - expected[index]).abs() < 0.01;
    assert!(near(0) && near(1), "{actual:?} is not {expected:?}");
}
