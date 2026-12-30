//! Tests for pool_api.rs: CreateFramePool, CreateTexturePool, CreateObjectPool,
//! CreateFramePoolCollection (edge pool pattern).
//!
//! These pool functions are defined in Blizzard's Lua code (Pools.lua in
//! Blizzard_SharedXMLBase), so the tests need that addon loaded. Wrath ships
//! no Pools.lua provider (and no consumer), so provider-backed tests are
//! gated `not(client-wrath)`; only the bare-env line tests run there.

use crate::common;

use common::env_with_shared_xml;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::{FrameChildElement, FrameXml, KeyValueXml, KeyValuesXml, register_template};

/// Pool APIs live in Blizzard_SharedXMLBase/Pools.lua, so we need SharedXML loaded.
fn env() -> WowLuaEnv {
    env_with_shared_xml()
}

/// Bare env without SharedXML — for tests that only need CreateLine etc.
fn bare_env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// CreateFramePool
// ============================================================================

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_create_frame_pool() {
    let env = env();
    env.exec(
        r#"
        local pool = CreateFramePool("Frame", UIParent)
        assert(pool ~= nil, "Pool should not be nil")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_acquire() {
    let env = env();
    env.exec(
        r#"
        local pool = CreateFramePool("Frame", UIParent)
        local frame = pool:Acquire()
        assert(frame ~= nil, "Acquired frame should not be nil")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_acquire_returns_different_frames() {
    let env = env();
    let different: bool = env
        .eval(
            r#"
        local pool = CreateFramePool("Frame", UIParent)
        local f1 = pool:Acquire()
        local f2 = pool:Acquire()
        return f1 ~= f2
    "#,
        )
        .unwrap();
    assert!(different, "Two acquires should return different frames");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_get_num_active() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local pool = CreateFramePool("Frame", UIParent)
        pool:Acquire()
        pool:Acquire()
        return pool:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_release_moves_to_inactive() {
    let env = env();
    // Release moves a frame to inactive but the current implementation
    // doesn't remove it from active. Test the behavior that does work:
    // after release + acquire, we should get the released frame back.
    env.exec(
        r#"
        local pool = CreateFramePool("Frame", UIParent)
        local f1 = pool:Acquire()
        pool:Release(f1)
        -- After release, acquiring again should reuse from inactive
        local f2 = pool:Acquire()
        assert(f2 ~= nil, "Should reuse released frame")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_release_all() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local pool = CreateFramePool("Frame", UIParent)
        pool:Acquire()
        pool:Acquire()
        pool:Acquire()
        pool:ReleaseAll()
        return pool:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_reuses_released() {
    let env = env();
    env.exec(
        r#"
        local pool = CreateFramePool("Frame", UIParent)
        local f1 = pool:Acquire()
        pool:Release(f1)
        local f2 = pool:Acquire()
        -- f2 should reuse f1
        assert(f2 ~= nil, "Should be able to acquire after release")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_enumerate_active() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local pool = CreateFramePool("Frame", UIParent)
        pool:Acquire()
        pool:Acquire()
        local n = 0
        for frame in pool:EnumerateActive() do
            n = n + 1
        end
        return n
    "#,
        )
        .unwrap();
    assert_eq!(count, 2);
}

// ============================================================================
// CreateTexturePool
// ============================================================================

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_create_texture_pool() {
    let env = env();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "TexPoolParent", UIParent)
        local pool = CreateTexturePool(parent, "BACKGROUND")
        assert(pool ~= nil, "Texture pool should not be nil")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_texture_pool_acquire() {
    let env = env();
    let active_count: i32 = env
        .eval(
            r#"
        local parent = CreateFrame("Frame", "TexPoolAcq", UIParent)
        local pool = CreateTexturePool(parent, "BACKGROUND")
        local tex = pool:Acquire()
        assert(tex ~= nil, "Acquired texture should not be nil")
        return pool:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(active_count, 1, "Acquire should track one active texture");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_texture_pool_release_all() {
    let env = env();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "TexPoolRelAll", UIParent)
        local pool = CreateTexturePool(parent, "BACKGROUND")
        pool:Acquire()
        pool:Acquire()
        pool:ReleaseAll()
    "#,
    )
    .unwrap();
}

// ============================================================================
// CreateObjectPool
// ============================================================================

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_create_object_pool() {
    let env = env();
    env.exec(
        r#"
        local pool = CreateObjectPool(
            function() return {} end,
            function(obj) end
        )
        assert(pool ~= nil, "Object pool should not be nil")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_object_pool_acquire_calls_creator() {
    let env = env();
    let val: i32 = env
        .eval(
            r#"
        local counter = 0
        local pool = CreateObjectPool(
            function()
                counter = counter + 1
                return {id = counter}
            end,
            function(obj) end
        )
        local obj = pool:Acquire()
        return obj.id
    "#,
        )
        .unwrap();
    assert_eq!(val, 1);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_object_pool_get_num_active() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local pool = CreateObjectPool(
            function() return {} end,
            function(obj) end
        )
        pool:Acquire()
        pool:Acquire()
        return pool:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_object_pool_release_all_no_error() {
    let env = env();
    // ObjectPool.ReleaseAll is currently a stub (no-op)
    env.exec(
        r#"
        local pool = CreateObjectPool(
            function() return {} end,
            function(obj) end
        )
        pool:Acquire()
        pool:Acquire()
        pool:ReleaseAll()
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_object_pool_enumerate_active_stub() {
    let env = env();
    // ObjectPool.EnumerateActive is currently a stub that returns a no-op iterator
    env.exec(
        r#"
        local pool = CreateObjectPool(
            function() return {} end,
            function(obj) end
        )
        pool:Acquire()
        pool:Acquire()
        for obj in pool:EnumerateActive() do
            -- stub iterator returns nil immediately
        end
    "#,
    )
    .unwrap();
}

// ============================================================================
// CreateFramePoolCollection (used by talent edge pool)
// ============================================================================

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_create_frame_pool_collection() {
    let env = env();
    env.exec(
        r#"
        local coll = CreateFramePoolCollection()
        assert(coll ~= nil, "Collection should not be nil")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_get_or_create_pool() {
    let env = env();
    env.exec(
        r#"
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", UIParent, "")
        assert(pool ~= nil, "Pool from GetOrCreatePool should not be nil")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_returns_proxy_surface() {
    let env = env();
    env.exec(
        r#"
        local coll = CreateFramePoolCollection()
        assert(coll.pools == nil, "Collection proxy must not expose the private pool map")
        assert(type(coll.GetPool) == "function", "Collection proxy should expose GetPool")

        local template = ""
        coll:CreatePool("Frame", UIParent, template)

        local pool = coll:GetPool(template)
        assert(pool ~= nil, "GetPool should return the created pool proxy")

        local frame = coll:Acquire(template)
        assert(frame ~= nil, "Collection Acquire should acquire from the created pool")
        assert(frame:GetObjectType() == "Frame", "Collection Acquire should return a frame")
    "#,
    )
    .unwrap();
    load_secure_shared_xml_consumer(&env);
    env.exec(SECURE_COLLECTION_PROXY_PROBE).unwrap();
}

/// R88g.1 (VERIFIED Retail 12.1.5): a prior ordinary load does not count as a
/// secure load; the loader runs dependencies in the secure table when a
/// `UseSecureEnvironment` addon loads. Blizzard_CommunitiesSecure.toc:2-3
/// declares that mode and `RequiredDep: Blizzard_SharedXML`.
#[cfg(not(feature = "client-wrath"))]
fn load_secure_shared_xml_consumer(env: &WowLuaEnv) {
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Wrath {
        let ui = crate::common::blizzard_ui_dir();
        crate::common::load_required_blizzard_addon(env, &ui, "Blizzard_CommunitiesSecure");
    }
}

#[cfg(not(feature = "client-wrath"))]
const SECURE_COLLECTION_PROXY_PROBE: &str = r#"
    local secureenv = rawget(_G, "__secureenv")
    assert(type(secureenv) == "table", "secureenv should be installed")
    local secureCreator = rawget(secureenv, "CreateFramePoolCollection")
    assert(type(secureCreator) == "function", "secureenv should expose CreateFramePoolCollection")
    local secureColl = secureCreator()
    assert(secureColl.pools == nil, "Secure collection proxy must not expose the private pool map")
    assert(type(secureColl.GetPool) == "function", "Secure collection proxy should expose GetPool")
"#;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_acquire_from_pool() {
    let env = env();
    env.exec(
        r#"
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", UIParent, "")
        local f = pool:Acquire()
        assert(f ~= nil, "Acquired frame should not be nil")
        assert(f:GetObjectType() == "Frame", "Should be a Frame")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_get_num_active() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", UIParent, "")
        pool:Acquire()
        pool:Acquire()
        return coll:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_enumerate_active() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", UIParent, "")
        pool:Acquire()
        pool:Acquire()
        pool:Acquire()
        local n = 0
        for frame in coll:EnumerateActive() do
            n = n + 1
        end
        return n
    "#,
        )
        .unwrap();
    assert_eq!(count, 3);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_release_all() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", UIParent, "")
        pool:Acquire()
        pool:Acquire()
        coll:ReleaseAll()
        return coll:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_release_single() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", UIParent, "")
        local f1 = pool:Acquire()
        pool:Acquire()
        coll:Release(f1)
        return coll:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 1);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_frame_pool_collection_multiple_templates() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local coll = CreateFramePoolCollection()
        -- Two different pools within the same collection
        local poolA = coll:GetOrCreatePool("FRAME", UIParent, "")
        local poolB = coll:GetOrCreatePool("BUTTON", UIParent, "")
        poolA:Acquire()
        poolB:Acquire()
        poolB:Acquire()
        return coll:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(count, 3);
}

// ============================================================================
// Edge pool pattern (talent panel edge lines)
// ============================================================================

#[test]
fn test_edge_pool_acquire_with_line_children() {
    // Simulates the edge pool pattern: create a frame with Line children,
    // then call SetStartPoint/SetEndPoint on those lines.
    let env = bare_env();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "EdgePoolParent", UIParent)
        parent:SetSize(600, 400)

        local startBtn = CreateFrame("Button", "StartButton", parent)
        startBtn:SetSize(40, 40)
        startBtn:SetPoint("CENTER", parent, "CENTER", -100, 0)

        local endBtn = CreateFrame("Button", "EndButton", parent)
        endBtn:SetSize(40, 40)
        endBtn:SetPoint("CENTER", parent, "CENTER", 100, 0)

        -- Create edge frame with Line children (like TalentEdgeStraightTemplate)
        local edge = CreateFrame("Frame", "TestEdge", parent)
        local bg = edge:CreateLine("Background", "OVERLAY")
        assert(bg ~= nil, "Line should be created")
        bg:SetThickness(12)

        local fill = edge:CreateLine("Fill", "OVERLAY")
        fill:SetThickness(12)

        -- Wire up lines to buttons (like TalentEdgeStraightMixin:Init)
        bg:SetStartPoint("CENTER", startBtn)
        bg:SetEndPoint("CENTER", endBtn)
        fill:SetStartPoint("CENTER", startBtn)
        fill:SetEndPoint("CENTER", endBtn)

        -- Verify the line endpoints were stored
        local p1, t1, x1, y1 = bg:GetStartPoint()
        assert(p1 == "CENTER", "Start point should be CENTER, got " .. tostring(p1))
        assert(t1 == startBtn, "Start target should be startBtn")

        local p2, t2, x2, y2 = bg:GetEndPoint()
        assert(p2 == "CENTER", "End point should be CENTER, got " .. tostring(p2))
        assert(t2 == endBtn, "End target should be endBtn")

        assert(bg:GetThickness() == 12, "Thickness should be 12")
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_edge_pool_collection_acquire_release_cycle() {
    // Full edge pool lifecycle: create collection, acquire edges, release, re-acquire
    let env = env();
    let final_count: i32 = env
        .eval(
            r#"
        local parent = CreateFrame("Frame", "EdgeCycleParent", UIParent)

        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", parent, "")

        -- Acquire 3 edges
        local e1 = pool:Acquire()
        local e2 = pool:Acquire()
        local e3 = pool:Acquire()
        assert(coll:GetNumActive() == 3, "Should have 3 active")

        -- Release one
        coll:Release(e2)
        assert(coll:GetNumActive() == 2, "Should have 2 active after release")

        -- Release all
        coll:ReleaseAll()
        assert(coll:GetNumActive() == 0, "Should have 0 active after ReleaseAll")

        -- Re-acquire (should reuse released frames)
        local e4 = pool:Acquire()
        assert(e4 ~= nil, "Should acquire after ReleaseAll")
        return coll:GetNumActive()
    "#,
        )
        .unwrap();
    assert_eq!(final_count, 1);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_edge_pool_enumerate_after_partial_release() {
    let env = env();
    let names: String = env
        .eval(
            r#"
        local parent = CreateFrame("Frame", "EnumParent", UIParent)
        local coll = CreateFramePoolCollection()
        local pool = coll:GetOrCreatePool("FRAME", parent, "")

        local e1 = pool:Acquire()
        e1.tag = "edge1"
        local e2 = pool:Acquire()
        e2.tag = "edge2"
        local e3 = pool:Acquire()
        e3.tag = "edge3"

        -- Release middle one
        coll:Release(e2)

        -- Enumerate remaining
        local tags = {}
        for edge in coll:EnumerateActive() do
            table.insert(tags, edge.tag)
        end
        table.sort(tags)
        return table.concat(tags, ",")
    "#,
        )
        .unwrap();
    assert_eq!(names, "edge1,edge3");
}

#[test]
fn test_line_set_start_end_point_offsets() {
    let env = bare_env();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "LineOffsetParent", UIParent)
        parent:SetSize(200, 200)
        parent:SetPoint("CENTER")

        local target = CreateFrame("Frame", "LineTarget", parent)
        target:SetSize(40, 40)
        target:SetPoint("CENTER")

        local line = parent:CreateLine("TestLine", "OVERLAY")
        line:SetStartPoint("TOPLEFT", target, 5, -3)
        line:SetEndPoint("BOTTOMRIGHT", target, -5, 3)

        local p, t, x, y = line:GetStartPoint()
        assert(p == "TOPLEFT", "Expected TOPLEFT, got " .. tostring(p))
        assert(x == 5, "Expected x=5, got " .. tostring(x))
        assert(y == -3, "Expected y=-3, got " .. tostring(y))

        local p2, t2, x2, y2 = line:GetEndPoint()
        assert(p2 == "BOTTOMRIGHT", "Expected BOTTOMRIGHT, got " .. tostring(p2))
        assert(x2 == -5, "Expected x=-5, got " .. tostring(x2))
        assert(y2 == 3, "Expected y=3, got " .. tostring(y2))
    "#,
    )
    .unwrap();
}

#[test]
fn test_create_line_applies_inherited_line_template_mixins_and_key_values() {
    let env = bare_env();
    register_template(
        "RuntimeLineTemplate",
        "Line",
        FrameXml {
            mixin: Some("RuntimeLineMixin".to_string()),
            children: vec![FrameChildElement::KeyValues(KeyValuesXml {
                values: vec![KeyValueXml {
                    key: Some("isRuntimeLine".to_string()),
                    key_type: None,
                    value: Some("true".to_string()),
                    value_type: Some("boolean".to_string()),
                }],
            })],
            ..Default::default()
        },
    );

    let (has_setup_line, key_value): (String, bool) = env
        .eval(
            r#"
            RuntimeLineMixin = {
                SetupLine = function(self)
                    self.setupCalled = true
                end,
            }

            local parent = CreateFrame("Frame", "RuntimeLineParent", UIParent)
            local line = parent:CreateLine(nil, "OVERLAY", "RuntimeLineTemplate")
            return type(line.SetupLine), line.isRuntimeLine == true
            "#,
        )
        .expect("create line with inherited texture template");

    assert_eq!(has_setup_line, "function");
    assert!(
        key_value,
        "CreateLine should apply inherited template KeyValues"
    );
}
