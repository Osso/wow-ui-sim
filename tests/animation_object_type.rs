//! Animation ancestry comes from registered animation state, not Lua methods.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn animation_object_type_recognizes_registered_subtypes_and_preserves_exact_names() {
    let env = WowLuaEnv::new().unwrap();
    let wrath = cfg!(feature = "client-wrath");
    env.exec(&format!("HAS_NO_NATIVE_LIST = {wrath}")).unwrap();
    env.exec(
        r#"
        local owner = CreateFrame('Frame')
        local group = owner:CreateAnimationGroup()
        for _, kind in ipairs({'Animation', 'Alpha', 'Translation', 'Scale', 'Rotation',
            'LineTranslation', 'LineScale', 'Path', 'FlipBook', 'VertexColor'}) do
            local animation = group:CreateAnimation(kind)
            assert(animation:GetObjectType() == kind)
            assert(animation:IsObjectType(kind))
            assert(animation:IsObjectType('Animation'), kind .. ' must inherit Animation')
            assert(animation:IsObjectType('aNiMaTiOn'))
            assert(select('#', animation:IsObjectType('Animation')) == 1)
            assert(not animation:IsObjectType('AnimationGroup'))
            assert(not animation:IsObjectType('Button'))
            assert(animation:IsObjectType('Region') == HAS_NO_NATIVE_LIST)
        end
        assert(group:GetObjectType() == 'AnimationGroup')
        assert(group:IsObjectType('AnimationGroup'))
        assert(not group:IsObjectType('Animation'))
        local point = group:CreateAnimation('Path'):CreateControlPoint()
        assert(point:GetObjectType() == 'ControlPoint')
        assert(not point:IsObjectType('Animation'))
        local lookalike = CreateFrame('Frame')
        lookalike.GetObjectType = function() return 'Translation' end
        lookalike.GetDuration = function() return 1 end
        assert(not lookalike:IsObjectType('Animation'), 'methods do not create animation state')
        assert(not owner:IsObjectType('Animation'))
        "#,
    )
    .unwrap();
}

/// Wowless `generated.uiobjects.*.isa`. Wrath has no native list.
#[test]
#[cfg(not(feature = "client-wrath"))]
fn object_type_names_follow_the_native_type_tree() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local names = { 'Object', 'Region', 'SimpleRegion', 'Frame', 'Button', 'Texture', 'FontString',
            'Animation', 'Scale', 'UIObject', 'ScriptObject', 'LayeredRegion', 'TextureBase' }
        local function check(object, expected)
            local found = {}
            for _, name in ipairs(names) do
                local matches = object:IsObjectType(name)
                assert(matches == object:IsObjectType(name:lower()), name)
                if matches then found[#found + 1] = name end
            end
            found = table.concat(found, ' ')
            assert(found == expected, object:GetObjectType() .. ': ' .. found)
        end
        local frame = CreateFrame('Frame')
        local group = frame:CreateAnimationGroup()
        check(frame, 'Object Region Frame')
        check(CreateFrame('CheckButton'), 'Object Region Frame Button')
        check(frame:CreateTexture(), 'Object Region SimpleRegion Texture')
        check(frame:CreateLine(), 'Object Region SimpleRegion Texture')
        check(frame:CreateFontString(), 'Object Region SimpleRegion FontString')
        check(group, 'Object')
        check(group:CreateAnimation('LineScale'), 'Object Animation Scale')
        check(WorldFrame, 'Object Region')
        "#,
    )
    .unwrap();
}

/// The Classic clients do not have this animation type.
#[test]
#[cfg(modern_retail_api)]
fn radial_progress_is_an_animation_type_of_the_retail_clients() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local animation = CreateFrame('Frame'):CreateAnimationGroup():CreateAnimation('RadialProgress')
        assert(animation:GetObjectType() == 'RadialProgress')
        assert(animation:IsObjectType('RadialProgress'))
        assert(animation:IsObjectType('Animation'))
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn animation_object_type_selected_aura_container_adopts_translation_group() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &ui,
        &["Blizzard_AuraContainer"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_AuraContainer"));
    env.exec(
        r#"
        local util = assert(__secureenv.AuraContainerUtil, 'selected AuraContainerUtil is missing')
        local source = debug.getinfo(util.InitializeInboundAnimationGroup, 'S').source
        assert(source:find('Blizzard_AuraContainerUtil.lua', 1, true), source)
        local owner = CreateFrame('AuraButton', nil, UIParent, 'CustomAuraButtonTemplate')
        assert(rawget(owner, '__wowUseForbiddenObjectTable') == true,
            'the selected native owner uses forbidden-object references')
        local target = owner:CreateTexture()
        local group = target:CreateAnimationGroup()
        local translation = group:CreateAnimation('Translation')
        translation:SetTarget(target)
        local alpha = group:CreateAnimation('Alpha')
        alpha:SetTarget(target)
        local inboundGroup = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(group)
        local inboundOwner = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(owner)
        local requireAnimation = util.RequireObjectType('Animation')
        local valid, validationError = pcall(requireAnimation, (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(translation))
        assert(valid, 'Translation validation failed: ' .. tostring(validationError))
        assert(not pcall(requireAnimation, inboundOwner), 'reject constant true')
        assert(not pcall(requireAnimation, inboundGroup), 'group is not an Animation')
        local adopted = util.InitializeInboundAnimationGroup(inboundGroup, inboundOwner)
        assert((__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(adopted) == inboundGroup,
            'adoption must return the supplied animation group across the environment boundary')
        assert(translation:GetObjectType() == 'Translation', 'Translation exact type changed')
        assert(alpha:GetObjectType() == 'Alpha', 'Alpha exact type changed')
        "#,
    )
    .expect("selected original inbound validator must accept genuine animation subclasses");
    assert!(env.state().borrow().lua_errors.is_empty());
}
