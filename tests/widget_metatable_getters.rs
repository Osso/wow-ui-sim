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
