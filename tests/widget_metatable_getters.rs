//! Widget metatable getters allocate nothing.
//! Contract: `docs/specs/widget-metatable-queries.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Only Retail, PTR and Forever publish `GetTextureMetatable`.
const HAS_TEXTURE_GETTER: bool = cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
));

/// One object of each type, made before the widgets are counted.
const OBJECTS: &str = r#"
    local parent = CreateFrame("Frame")
    ProbeObjects = {
        GetFrameMetatable = parent,
        GetButtonMetatable = CreateFrame("Button"),
        GetEditBoxMetatable = CreateFrame("EditBox"),
        GetFontStringMetatable = parent:CreateFontString(),
    }
    if HAS_TEXTURE_GETTER then
        ProbeObjects.GetTextureMetatable = parent:CreateTexture()
    end
"#;

const REPEATED_CALLS: &str = r#"
    for name, object in pairs(ProbeObjects) do
        local getter = assert(_G[name], name)
        for call = 1, 10 do
            assert(getter() == getmetatable(object), name .. " call " .. call)
        end
    end
"#;

fn widget_count(env: &WowLuaEnv) -> usize {
    env.state().borrow().widgets.iter_ids().count()
}

#[test]
fn ten_calls_return_the_type_metatable_and_create_no_widget() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(&format!("HAS_TEXTURE_GETTER = {HAS_TEXTURE_GETTER}"))
        .expect("select getters");
    env.exec(OBJECTS).expect("create one object per type");
    let before = widget_count(&env);
    env.exec(REPEATED_CALLS).expect("shared metatables");
    assert_eq!(widget_count(&env), before);
}

#[test]
fn the_metatable_holds_no_method_and_its_index_serves_existing_objects() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        local parent = CreateFrame("Frame")
        local objects = {
            Frame = parent,
            Texture = parent:CreateTexture(),
            FontString = parent:CreateFontString(),
            AnimationGroup = parent:CreateAnimationGroup(),
            WorldFrame = WorldFrame,
        }
        for name, object in pairs(objects) do
            local meta = getmetatable(object)
            for key in pairs(meta) do
                assert(key == "__index", name .. " " .. tostring(key))
            end
            local kind = object:GetObjectType()
            assert(type(kind) == "string" and meta.__index.GetObjectType(object) == kind, name)
            meta.__index.AddedByAnAddon = function(self) return self end
            assert(object:AddedByAnAddon() == object, name)
        end
        local later = CreateFrame("Frame")
        assert(later:AddedByAnAddon() == later, "a later frame")
    "#,
    )
    .expect("metatable keys and index methods");
}

/// The registry mirrors `parent.Key = child` whatever metatable the frame has. An own `__newindex`
/// of an addon takes the assignment, and `rawset` is no assignment.
#[test]
fn child_keys_are_mirrored_without_a_newindex_key() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "MirrorParent")
        local native = getmetatable(parent)
        parent.Plain = CreateFrame("Frame", nil, parent)
        rawset(parent, "Raw", CreateFrame("Frame", nil, parent))

        setmetatable(parent, { __index = native.__index })
        parent.Replaced = CreateFrame("Frame", nil, parent)

        local seen
        setmetatable(parent, {
            __index = native.__index,
            __newindex = function(_, key) seen = key end,
        })
        parent.Taken = CreateFrame("Frame", nil, parent)
        assert(seen == "Taken" and parent.Taken == nil)
    "#,
    )
    .expect("assign child frames");
    let state = env.state().borrow();
    let parent = state
        .widgets
        .get_id_by_name("MirrorParent")
        .expect("parent");
    let keys = &state.widgets.get(parent).expect("frame").children_keys;
    let mirrored = ["Plain", "Raw", "Replaced", "Taken"].map(|key| keys.contains_key(key));
    assert_eq!(mirrored, [true, false, true, false]);
}
