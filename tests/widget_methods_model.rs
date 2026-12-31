//! Tests for PlayerModel and DressUpModel widget methods.

use wow_ui_sim::lua_api::WowLuaEnv;

fn frame_storage_estimate(env: &WowLuaEnv, name: &str) -> usize {
    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name(name)
        .unwrap_or_else(|| panic!("missing frame {name}"));
    state.widgets.get(id).unwrap().storage_estimate_bytes()
}

#[test]
fn model_storage_defaults_do_not_allocate_until_non_default_mutation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("CreateFrame('PlayerModel', 'OrdinaryModelMethodFrame', UIParent)")
        .unwrap();
    let initial = frame_storage_estimate(&env, "OrdinaryModelMethodFrame");

    env.exec(
        r#"
        local frame = OrdinaryModelMethodFrame
        local scale = frame:GetModelScale()
        local x, y, z = frame:GetPosition()
        local facing = frame:GetFacing()
        local displayInfo = frame:GetDisplayInfo()
        local fileID = frame:GetModelFileID()
        local alpha = frame:GetModelAlpha()
        local blend = frame:GetDoBlend()
        local keep = frame:GetKeepModelOnHide()
        local left, right, top, bottom = frame:GetViewInsets()
        assert(scale == 1 and x == 0 and y == 0 and z == 0 and facing == 0)
        assert(displayInfo == 0 and fileID == 0 and alpha == 1)
        assert(blend == true and keep == false)
        assert(left == 0 and right == 0 and top == 0 and bottom == 0)
        "#,
    )
    .unwrap();

    let after_default_reads = frame_storage_estimate(&env, "OrdinaryModelMethodFrame");
    assert_eq!(
        after_default_reads, initial,
        "default model getters should not allocate persistent state"
    );
    env.exec(
        r#"
        OrdinaryModelMethodFrame:SetModelScale(1)
        OrdinaryModelMethodFrame:SetPosition(0, 0, 0)
        OrdinaryModelMethodFrame:SetFacing(0)
        OrdinaryModelMethodFrame:SetModelAlpha(1)
        OrdinaryModelMethodFrame:SetDoBlend(false)
        OrdinaryModelMethodFrame:SetKeepModelOnHide(false)
        OrdinaryModelMethodFrame:SetViewInsets(0, 0, 0, 0)
        OrdinaryModelMethodFrame:ClearModel()
        "#,
    )
    .unwrap();
    assert_eq!(
        frame_storage_estimate(&env, "OrdinaryModelMethodFrame"),
        after_default_reads,
        "default-valued model operations should not allocate persistent state"
    );

    env.exec("OrdinaryModelMethodFrame:SetModelScale(2)")
        .unwrap();
    assert!(
        frame_storage_estimate(&env, "OrdinaryModelMethodFrame") > after_default_reads,
        "first non-default model mutation should allocate persistent state"
    );
}

/// Wrath has no `ModelScene`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn model_storage_counts_scene_actor_tags() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local untagged = CreateFrame("ModelScene", "UntaggedActorScene", UIParent)
        local tagged = CreateFrame("ModelScene", "TaggedActorScene", UIParent)
        untagged:CreateActor("")
        tagged:CreateActor("storage-accounting-actor-tag")
        "#,
    )
    .unwrap();

    assert!(
        frame_storage_estimate(&env, "TaggedActorScene")
            > frame_storage_estimate(&env, "UntaggedActorScene"),
        "actor tag vector and string storage should be counted"
    );
}

#[test]
fn model_storage_counts_player_model_owned_strings() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local model = CreateFrame("PlayerModel", "PlayerModelStorage", UIParent)
        model:SetModelScale(2)
        "#,
    )
    .unwrap();
    let payload_only = frame_storage_estimate(&env, "PlayerModelStorage");

    env.exec(
        r#"
        PlayerModelStorage:SetItem("item:19019:storage-accounting")
        PlayerModelStorage:SetItemAppearance("appearance:123456:storage-accounting")
        PlayerModelStorage:SetUnit("player-storage-accounting")
        "#,
    )
    .unwrap();

    assert!(
        frame_storage_estimate(&env, "PlayerModelStorage") > payload_only,
        "player-model owned strings should be counted"
    );
}

#[test]
fn test_player_model_methods_still_resolve() {
    let env = WowLuaEnv::new().unwrap();

    let result: (bool, bool, bool) = env
        .eval(
            r#"
            local pm = CreateFrame("PlayerModel", "TestPlayerModelMethods", UIParent)
            return type(pm.ApplySpellVisualKit) == "function",
                   type(pm.SetKeepModelOnHide) == "function",
                   type(pm.GetDisplayInfo) == "function"
            "#,
        )
        .unwrap();

    assert!(result.0, "PlayerModel should expose ApplySpellVisualKit");
    assert!(result.1, "PlayerModel should expose SetKeepModelOnHide");
    assert!(result.2, "PlayerModel should expose GetDisplayInfo");
}

#[test]
fn model_clear_fog_absorbs_the_visual_reset() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        CreateFrame("Model"):ClearFog()
        "#,
    )
    .unwrap();
}

#[test]
fn test_player_model_set_model_persists_path_and_clears_file_id() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local pm = CreateFrame("PlayerModel", "TestPlayerModelSetModel", UIParent)
        pm:SetModel("Creature/Dragon/Dragon.m2")
    "#,
    )
    .unwrap();

    let model_id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("TestPlayerModelSetModel")
        .unwrap();
    let state = env.state().borrow();
    let frame = state.widgets.get(model_id).unwrap();
    assert_eq!(
        frame.model_state().model_path.as_deref(),
        Some("Creature/Dragon/Dragon.m2")
    );
    assert_eq!(frame.model_state().model_file_id, None);
}

#[test]
fn test_player_model_transform_and_camera_methods_persist_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local pm = CreateFrame("PlayerModel", "TestPlayerModelTransformCamera", UIParent)
        pm:SetModelScale(1.75)
        pm:SetPosition(10.5, -2.25, 8.0)
        pm:SetFacing(1.125)
        pm:SetCameraDistance(23.5)
        pm:SetCameraFacing(0.875)
        pm:SetCameraTarget(4.0, 5.5, -6.25)
        pm:SetCameraRoll(0.375)
    "#,
    )
    .unwrap();

    let model_scale: f64 = env
        .eval("return TestPlayerModelTransformCamera:GetModelScale()")
        .unwrap();
    let position: (f64, f64, f64) = env
        .eval("return TestPlayerModelTransformCamera:GetPosition()")
        .unwrap();
    let facing: f64 = env
        .eval("return TestPlayerModelTransformCamera:GetFacing()")
        .unwrap();
    let camera_distance: f64 = env
        .eval("return TestPlayerModelTransformCamera:GetCameraDistance()")
        .unwrap();
    let camera_facing: f64 = env
        .eval("return TestPlayerModelTransformCamera:GetCameraFacing()")
        .unwrap();
    let camera_target: (f64, f64, f64) = env
        .eval("return TestPlayerModelTransformCamera:GetCameraTarget()")
        .unwrap();
    let camera_roll: f64 = env
        .eval("return TestPlayerModelTransformCamera:GetCameraRoll()")
        .unwrap();

    assert!((model_scale - 1.75).abs() < 0.001);
    assert!((position.0 - 10.5).abs() < 0.001);
    assert!((position.1 + 2.25).abs() < 0.001);
    assert!((position.2 - 8.0).abs() < 0.001);
    assert!((facing - 1.125).abs() < 0.001);
    assert!((camera_distance - 23.5).abs() < 0.001);
    assert!((camera_facing - 0.875).abs() < 0.001);
    assert!((camera_target.0 - 4.0).abs() < 0.001);
    assert!((camera_target.1 - 5.5).abs() < 0.001);
    assert!((camera_target.2 + 6.25).abs() < 0.001);
    assert!((camera_roll - 0.375).abs() < 0.001);

    let model_id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("TestPlayerModelTransformCamera")
        .unwrap();
    let state = env.state().borrow();
    let frame = state.widgets.get(model_id).unwrap();
    assert!((frame.model_state().model_transform.scale - 1.75).abs() < 0.001);
    assert!((frame.model_state().model_transform.position.0 - 10.5).abs() < 0.001);
    assert!((frame.model_state().model_transform.position.1 + 2.25).abs() < 0.001);
    assert!((frame.model_state().model_transform.position.2 - 8.0).abs() < 0.001);
    assert!((frame.model_state().model_transform.facing - 1.125).abs() < 0.001);
    assert!((frame.model_state().model_transform.camera.distance - 23.5).abs() < 0.001);
    assert!((frame.model_state().model_transform.camera.facing - 0.875).abs() < 0.001);
    assert!((frame.model_state().model_transform.camera.target.0 - 4.0).abs() < 0.001);
    assert!((frame.model_state().model_transform.camera.target.1 - 5.5).abs() < 0.001);
    assert!((frame.model_state().model_transform.camera.target.2 + 6.25).abs() < 0.001);
    assert!((frame.model_state().model_transform.camera.roll - 0.375).abs() < 0.001);
}

pub(crate) fn named_widget_id(env: &WowLuaEnv, name: &str) -> u64 {
    env.state().borrow().widgets.get_id_by_name(name).unwrap()
}

const ENTER_MODEL_ANIMATION: &str = r#"
        TestPlayerModelAppearanceState:SetCreature(5678)
        TestPlayerModelAppearanceState:SetAnimation(42)
        TestPlayerModelAppearanceState:SetSequence(7)
        TestPlayerModelAppearanceState:RefreshUnit()
        TestPlayerModelAppearanceState:RefreshCamera()
    "#;

fn advance_model_animation(env: &WowLuaEnv, model_id: u64) {
    env.exec(ENTER_MODEL_ANIMATION).unwrap();

    let has_animation: bool = env
        .eval("return TestPlayerModelAppearanceState:HasAnimation()")
        .unwrap();
    assert!(
        has_animation,
        "SetAnimation should make HasAnimation return true"
    );

    {
        let state = env.state().borrow();
        let frame = state.widgets.get(model_id).unwrap();
        assert_eq!(frame.model_state().model_appearance.display_info, None);
        assert_eq!(frame.model_state().model_appearance.creature_id, Some(5678));
        assert_eq!(frame.model_state().model_appearance.animation_id, Some(42));
        assert_eq!(frame.model_state().model_appearance.sequence_id, Some(7));
        assert_eq!(frame.model_state().model_appearance.sequence_time_ms, None);
        assert_eq!(frame.model_state().model_appearance.refresh_unit_count, 1);
        assert_eq!(frame.model_state().model_appearance.refresh_camera_count, 1);
    }
}

fn assert_model_sequence_time(env: &WowLuaEnv, model_id: u64) {
    env.exec("TestPlayerModelAppearanceState:SetSequenceTime(7, 250)")
        .unwrap();

    {
        let state = env.state().borrow();
        let frame = state.widgets.get(model_id).unwrap();
        assert_eq!(frame.model_state().model_appearance.sequence_id, Some(7));
        assert_eq!(
            frame.model_state().model_appearance.sequence_time_ms,
            Some(250)
        );
    }
}

fn clear_and_check_model_lua(env: &WowLuaEnv) {
    env.exec("TestPlayerModelAppearanceState:ClearModel()")
        .unwrap();

    let cleared: (i64, bool) = env
        .eval(
            r#"
            return TestPlayerModelAppearanceState:GetDisplayInfo(),
                   TestPlayerModelAppearanceState:HasAnimation()
        "#,
        )
        .unwrap();
    assert_eq!(cleared.0, 0);
    assert!(
        !cleared.1,
        "ClearModel should clear the active animation state"
    );
}

fn assert_model_cleared(env: &WowLuaEnv, model_id: u64) {
    let state = env.state().borrow();
    let frame = state.widgets.get(model_id).unwrap();
    assert_eq!(frame.model_state().model_path, None);
    assert_eq!(frame.model_state().model_file_id, None);
    assert_eq!(frame.model_state().model_appearance.display_info, None);
    assert_eq!(frame.model_state().model_appearance.creature_id, None);
    assert_eq!(frame.model_state().model_appearance.animation_id, None);
    assert_eq!(frame.model_state().model_appearance.sequence_id, None);
    assert_eq!(frame.model_state().model_appearance.sequence_time_ms, None);
    assert_eq!(frame.model_state().model_appearance.refresh_unit_count, 1);
    assert_eq!(frame.model_state().model_appearance.refresh_camera_count, 1);
}

fn create_player_model_with_display_info(env: &WowLuaEnv) -> u64 {
    env.exec(
        r#"
        local pm = CreateFrame("PlayerModel", "TestPlayerModelAppearanceState", UIParent)
        pm:SetModel("Creature/Dragon/Dragon.m2")
        pm:SetDisplayInfo(1234)
    "#,
    )
    .unwrap();

    let display_info: i64 = env
        .eval("return TestPlayerModelAppearanceState:GetDisplayInfo()")
        .unwrap();
    assert_eq!(display_info, 1234);

    let model_id = named_widget_id(env, "TestPlayerModelAppearanceState");
    let state = env.state().borrow();
    let model = state.widgets.get(model_id).unwrap().model_state();
    assert_eq!(model.model_path, None);
    assert_eq!(model.model_file_id, None);
    assert_eq!(model.model_appearance.display_info, Some(1234));
    assert_eq!(model.model_appearance.creature_id, None);
    model_id
}

#[test]
fn test_player_model_appearance_and_state_methods_persist_and_clear_state() {
    let env = WowLuaEnv::new().unwrap();
    let model_id = create_player_model_with_display_info(&env);
    advance_model_animation(&env, model_id);
    assert_model_sequence_time(&env, model_id);
    clear_and_check_model_lua(&env);
    assert_model_cleared(&env, model_id);
}

#[test]
fn test_player_model_rendering_flag_methods_persist_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local pm = CreateFrame("PlayerModel", "TestPlayerModelRenderingFlags", UIParent)
        pm:SetModelAlpha(0.35)
        pm:SetShadowEffect(0.8)
        pm:SetParticlesEnabled(true)
        pm:SetUseGBuffer(true)
    "#,
    )
    .unwrap();

    let render_state: (f64, f64) = env
        .eval(
            r#"
            return TestPlayerModelRenderingFlags:GetModelAlpha(),
                   TestPlayerModelRenderingFlags:GetShadowEffect()
        "#,
        )
        .unwrap();
    assert!((render_state.0 - 0.35).abs() < 0.001);
    assert!((render_state.1 - 0.8).abs() < 0.001);

    let model_id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("TestPlayerModelRenderingFlags")
        .unwrap();
    let state = env.state().borrow();
    let frame = state.widgets.get(model_id).unwrap();
    assert!((frame.model_state().model_rendering.alpha - 0.35).abs() < 0.001);
    assert!((frame.model_state().model_rendering.shadow_effect - 0.8).abs() < 0.001);
    assert!(frame.model_state().model_rendering.particles_enabled);
    assert!(frame.model_state().model_rendering.use_gbuffer);
}

const CONFIGURE_SPECIFIC_PLAYER_MODEL: &str = r#"
        local pm = CreateFrame("PlayerModel", "TestPlayerModelSpecificState", UIParent)
        pm:SetDoBlend(true)
        pm:SetKeepModelOnHide(true)
        pm:SetItem(19019)
        pm:SetItemAppearance(4242)
        pm:PlayAnimKit(777)
    "#;

fn assert_specific_player_model_lua(env: &WowLuaEnv) {
    let lua_state: (bool, bool, bool) = env
        .eval(
            r#"
            return TestPlayerModelSpecificState:CanSetUnit(),
                   TestPlayerModelSpecificState:GetDoBlend(),
                   TestPlayerModelSpecificState:GetKeepModelOnHide()
        "#,
        )
        .unwrap();
    assert!(
        lua_state.0,
        "PlayerModel should report unit assignment support"
    );
    assert!(
        lua_state.1,
        "SetDoBlend should round-trip through GetDoBlend"
    );
    assert!(
        lua_state.2,
        "SetKeepModelOnHide should round-trip through GetKeepModelOnHide"
    );
}

fn assert_specific_player_model_state(env: &WowLuaEnv, model_id: u64) {
    let state = env.state().borrow();
    let frame = state.widgets.get(model_id).unwrap();
    assert!(frame.model_state().player_model_state.do_blend);
    assert!(frame.model_state().player_model_state.keep_model_on_hide);
    assert_eq!(
        frame.model_state().player_model_state.last_item.as_deref(),
        Some("19019")
    );
    assert_eq!(
        frame
            .model_state()
            .player_model_state
            .last_item_appearance
            .as_deref(),
        Some("4242")
    );
    assert_eq!(
        frame.model_state().player_model_state.active_anim_kit,
        Some(777)
    );
}

#[test]
fn test_player_model_specific_methods_persist_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(CONFIGURE_SPECIFIC_PLAYER_MODEL).unwrap();
    assert_specific_player_model_lua(&env);
    let model_id = named_widget_id(&env, "TestPlayerModelSpecificState");
    assert_specific_player_model_state(&env, model_id);
    env.exec("TestPlayerModelSpecificState:StopAnimKit()")
        .unwrap();

    let state = env.state().borrow();
    let frame = state.widgets.get(model_id).unwrap();
    assert_eq!(frame.model_state().player_model_state.active_anim_kit, None);
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn model_switches_and_view_values_read_back() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ItemUtil = {CreateItemTransmogInfo = function(id) return {appearanceID = id} end}
        local model = CreateFrame("DressUpModel", nil, UIParent)
        assert(model:GetDoBlend() == true, "new model blends")
        model:SetDoBlend(false)
        assert(model:GetDoBlend() == false, "SetDoBlend(false) is kept")
        assert(model:GetAutoDress() == true, "a new model dresses")
        model:SetAutoDress(false)
        assert(model:GetAutoDress() == false)
        for _, name in ipairs({"ObeyHideInTransmogFlag", "UseTransmogChoices", "UseTransmogSkin"}) do
            assert(model["Get" .. name](model) == false, name)
            model["Set" .. name](model, true)
            assert(model["Get" .. name](model) == true, name)
        end
        model:SetViewTranslation(3, -4)
        local x, y = model:GetViewTranslation()
        assert(x == 3 and y == -4, "view translation")
        assert(model:GetModelDrawLayer() == "ARTWORK")
        model:SetModelDrawLayer("OVERLAY")
        local layer, sublayer = model:GetModelDrawLayer()
        assert(layer == "OVERLAY" and sublayer == 0, "draw layer")
        assert(#model:GetItemTransmogInfoList() == 19, "one entry for each slot")
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn actor_values_read_back() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local scene = CreateFrame("ModelScene", nil, UIParent)
        local actor = scene:CreateActor()
        assert(actor:GetAnimationBlendOperation() == 1, "a new actor blends animations")
        actor:SetAnimationBlendOperation(0)
        assert(actor:GetAnimationBlendOperation() == 0)
        assert(not pcall(actor.SetAnimationBlendOperation, actor, 2), "no such operation")
        actor:SetAnimation(69, 2)
        assert(actor:GetAnimation() == 69 and actor:GetAnimationVariation() == 2)
        actor:SetSpellVisualKit(1234)
        assert(actor:GetSpellVisualKit() == 1234)
        actor:SetSpellVisualKit()
        assert(actor:GetSpellVisualKit() == 0)
        actor:SetUseCenterForOrigin(true, false, true)
        local x, y, z = actor:IsUsingCenterForOrigin()
        assert(x == true and y == false and z == true, "center for origin")
        assert(actor:GetModelPath() == "", "no model")
        assert(actor:SetModelByPath("Creature\\Murloc\\Murloc.m2") == true)
        assert(actor:GetModelPath() == "Creature\\Murloc\\Murloc.m2")
        assert(actor:SetModelByPath(1234) == true and actor:GetModelFileID() == 1234)
        assert(actor:GetModelPath() == "", "the file ID replaces the path")
        local rider = scene:CreateActor()
        assert(actor:AttachToMount(rider, 91) == false, "no model to attach to")
        assert(actor:CalculateMountScale(rider) == 1)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn dress_restores_the_preview_after_undress_slot() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ItemUtil = {CreateItemTransmogInfo = function(id) return {appearanceID = id} end}
        local actor = CreateFrame("ModelScene", nil, UIParent):CreateActor()
        local info = {appearanceID = 77, secondaryAppearanceID = 0, illusionID = 0}
        assert(actor:SetItemTransmogInfo(info, 1) == 0)
        assert(actor:GetItemTransmogInfoList()[1].appearanceID == 77)
        actor:DressPlayerSlot(1)
        assert(actor:GetItemTransmogInfoList()[1].appearanceID == 0, "slot of the player")
        actor:SetItemTransmogInfo(info, 1)
        actor:Dress()
        assert(actor:GetItemTransmogInfoList()[1].appearanceID == 0, "all slots of the player")
        "#,
    )
    .unwrap();
}
