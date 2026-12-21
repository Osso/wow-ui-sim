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
        local c = CreateFrame('Frame', 0.1 + 0.2)
        assert(c:GetName() == tostring(0.1 + 0.2) and _G['0.3'] == c, 'numeric names use Lua number formatting')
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
fn nil_attributes_leave_wildcard_lookup_visible() {
    assert_lua_contract(
        r#"
        local f = CreateFrame('Frame')
        local function expect(want, ...)
            assert(select('#', ...) == 1 and (...) == want)
        end
        expect(nil, f:GetAttribute('precastpost'))
        assert(f:ClearAttribute('precastpost') == false)
        assert(f:ExecuteAttribute('precastpost') == false)
        f:SetAttribute('*cast*', 'wildcard')
        f:SetAttribute('precastpost', 'exact')
        expect('exact', f:GetAttribute('pre', 'cast', 'post'))
        f:SetAttribute('precastpost', nil)
        expect('wildcard', f:GetAttribute('pre', 'cast', 'post'))
        expect(nil, f:GetAttribute('precastpost'))
        assert(f:ClearAttribute('precastpost') == false)
        assert(f:ExecuteAttribute('precastpost') == false)
    "#,
    );
}

#[test]
fn parent_key_reads_raw_lua_aliases() {
    assert_lua_contract(
        r#"
        local parent = CreateFrame('Frame')
        local child = CreateFrame('Frame', nil, parent)
        rawset(parent, 9, child)
        rawset(parent, 'A_NotTheChild', { [0] = rawget(child, 0) })
        assert(child:GetParentKey() == nil, 'only raw-equal string aliases count')
        rawset(parent, 'lower', child)
        assert(child:GetParentKey() == 'lower', 'raw-only alias was missed')
        rawset(parent, 'Upper', child)
        assert(child:GetParentKey() == 'Upper', 'ASCII A-Z must win')
        rawset(parent, 'SecondUpper', child)
        for k, v in next, parent do
            if type(k) == 'string' and k:match('^[A-Z]') and rawequal(v, child) then
                assert(child:GetParentKey() == k, 'first uppercase alias in VM visit order wins')
                break
            end
        end
        rawset(parent, 'SecondUpper', nil)
        rawset(parent, 'Upper', nil)
        rawset(parent, 'lower', nil)
        assert(child:GetParentKey() == nil, 'removed aliases must not survive')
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
        assert(parent.Alias == child and rawequal(parent[child:GetParentKey()], child))
        child:SetParentKey('Alias', true)
        assert(parent.Original == nil and child:GetParentKey() == 'Alias')
        parent.Alias = nil
        assert(child:GetParentKey() == nil, 'cleared Lua key must not be returned')
        parent.Replacement = child
        assert(child:GetParentKey() == 'Replacement', 'new live alias must be returned')
        "#,
    );
}

#[test]
fn draw_layer_without_sublevel_resets_previous_sublevel() {
    assert_lua_contract(
        r#"
        local texture = CreateFrame('Frame'):CreateTexture()
        local function expect(layer, sublevel)
            local actualLayer, actualSublevel = texture:GetDrawLayer()
            assert(actualLayer == layer and actualSublevel == sublevel,
                ('expected %s,%d got %s,%d'):format(layer, sublevel, actualLayer, actualSublevel))
        end
        texture:SetDrawLayer('ARTWORK', 5)
        expect('ARTWORK', 5)
        texture:SetDrawLayer('ARTWORK')
        expect('ARTWORK', 0)
        texture:SetDrawLayer('BACKGROUND', -3)
        expect('BACKGROUND', -3)
        texture:SetDrawLayer('OVERLAY')
        expect('OVERLAY', 0)
        "#,
    );
}
