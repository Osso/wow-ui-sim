//! Observable widget contracts from the upstream Wowless uiobjects suite.

use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_lua_contract(script: &str) {
    WowLuaEnv::new().unwrap().exec(script).unwrap();
}

#[test]
fn numeric_frame_names_publish_under_string_keys() {
    assert_lua_contract(
        r#"
        local owner = CreateFrame('Frame')
        local a = CreateFrame('Frame', 732891)
        local b = CreateFrame('Frame', 732892, owner)
        assert(a:GetName() == '732891' and _G['732891'] == a, 'numeric name was not published')
        assert(b:GetName() == '732892' and _G['732892'] == b, 'second numeric name was not published')
        assert(b:GetParent() == owner and a ~= b, 'naming must keep the supplied parent and identity')
        assert(_G[732891] == nil and _G[732892] == nil, 'numeric globals must not be created')
        "#,
    );
}

#[test]
fn attribute_lookup_distinguishes_an_explicit_nil_suffix_from_omission() {
    assert_lua_contract(
        r#"
        local frame = CreateFrame('Frame')
        frame:SetAttribute('plain', 'marker')
        frame:SetAttribute('off', false)
        frame:SetAttribute('*action*', 'wildcard')
        assert(frame:GetAttribute('plain', nil) == 'marker', 'single name with trailing nil')
        assert(frame:GetAttribute('off', nil, nil) == false, 'trailing nils must preserve false')
        assert(frame:GetAttribute(nil, 'plain', nil) == 'marker', 'explicit empty prefix and suffix')
        assert(frame:GetAttribute(nil, 'action', nil) == 'wildcard', 'empty edges must honor wildcards')
        assert(not pcall(frame.GetAttribute, frame, nil, 'plain'), 'absent suffix is not a nil slot')
        "#,
    );
}

#[test]
fn parent_key_follows_live_lua_aliases() {
    assert_lua_contract(
        r#"
        local parent = CreateFrame('Frame')
        local child = CreateFrame('Frame', nil, parent)
        parent.Original = child
        child:SetParentKey('Alias')
        assert(parent.Alias == child and child:GetParentKey() == 'Original')
        child:SetParentKey('Alias', true)
        assert(parent.Original == nil and child:GetParentKey() == 'Alias')
        parent.Alias = nil
        assert(child:GetParentKey() == nil, 'cleared Lua key must not be returned')
        parent.Replacement = child
        assert(child:GetParentKey() == 'Replacement', 'new live alias must be returned')
        "#,
    );
}
