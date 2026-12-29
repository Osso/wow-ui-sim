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

/// `__newindex` is a simulator key that mirrors the child keys.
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
                assert(key == "__index" or key == "__newindex", name .. " " .. tostring(key))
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
