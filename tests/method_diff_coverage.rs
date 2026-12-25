//! Each widget type has the methods of the native client: no extra ones, and the missing ones
//! are in `docs/wow-client-diff/missing-methods/`. Wrath has no native method list.
#![cfg(not(feature = "client-wrath"))]

use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use sim_data_profile::native_widget::NativeWidget;
use sim_data_profile::widget_methods::WIDGETS;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Listed types that only other types inherit from.
const ABSTRACT_TYPES: [&str; 13] = [
    "AnimatableObject",
    "FontInstance",
    "LayeredRegion",
    "POIFrame",
    "ParentedObject",
    "ParentedObjectBase",
    "Region",
    "RegionBase",
    "ScriptObject",
    "ScriptObjectBase",
    "TextureBase",
    "TranslationBase",
    "UIObject",
];

/// The way to create this type natively is unknown.
const TYPES_WITHOUT_FACTORY: [&str; 1] = ["VectorGraphics"];

/// Reads `NATIVE`: type name to space-separated method names.
const COMPARE_LUA: &str = r#"
local parent = CreateFrame("Frame")
local group = parent:CreateAnimationGroup()
local factories = {
    Actor = function() return CreateFrame("ModelScene"):CreateActor() end,
    AnimationGroup = function() return group end,
    ControlPoint = function() return group:CreateAnimation("Path"):CreateControlPoint() end,
    Font = function() return CreateFont("MethodDiffCoverageFont") end,
    FontString = function() return parent:CreateFontString() end,
    Line = function() return parent:CreateLine() end,
    MaskTexture = function() return parent:CreateMaskTexture() end,
    Texture = function() return parent:CreateTexture() end,
    TextureCoord = function() return group:CreateAnimation("TextureCoordTranslation") end,
}
for _, kind in ipairs({
    "Alpha", "Animation", "FlipBook", "LineScale", "LineTranslation", "Path",
    "RadialProgress", "Rotation", "Scale", "Translation", "VertexColor",
}) do
    factories[kind] = function() return group:CreateAnimation(kind) end
end

local rows = {}
local function compare(kind, object, names)
    local native = {}
    for name in names:gmatch("%S+") do
        native[name] = true
        if object[name] == nil then rows[#rows + 1] = "missing " .. kind .. ":" .. name end
    end
    for name in pairs(getmetatable(object).__index) do
        if not native[name] then rows[#rows + 1] = "extra " .. kind .. ":" .. name end
    end
end

for kind, names in pairs(NATIVE) do
    local create = factories[kind] or function() return CreateFrame(kind) end
    local created, object = pcall(create)
    if created and object then
        compare(kind, object, names)
    else
        rows[#rows + 1] = "uncreated " .. kind
    end
end
return table.concat(rows, "\n")
"#;

fn collect_methods(widget: &NativeWidget, methods: &mut BTreeSet<&'static str>) {
    methods.extend(widget.methods);
    for parent in widget.parents {
        let parent = NativeWidget::find(parent).expect("each parent has a list");
        collect_methods(parent, methods);
    }
}

fn native_lists_lua() -> String {
    let mut lua = String::from("local NATIVE = {\n");
    for widget in WIDGETS {
        let mut methods = BTreeSet::new();
        collect_methods(widget, &mut methods);
        let names = methods.into_iter().collect::<Vec<_>>().join(" ");
        writeln!(lua, "{} = '{names}',", widget.name).unwrap();
    }
    lua.push_str("}\n");
    lua
}

/// The rows of one kind (`missing`, `extra` or `uncreated`), without that word.
fn rows(kind: &str) -> BTreeSet<String> {
    let env = WowLuaEnv::new().unwrap();
    let report: String = env
        .eval(&format!("{}{COMPARE_LUA}", native_lists_lua()))
        .unwrap();
    report
        .lines()
        .filter_map(|row| row.strip_prefix(kind)?.strip_prefix(' '))
        .map(str::to_string)
        .collect()
}

fn known_missing_methods() -> BTreeSet<String> {
    let client = wow_ui_sim::client_profile::ACTIVE.cache_subdir();
    let path = Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"))
        .join("docs/wow-client-diff/missing-methods")
        .join(format!("{client}.txt"));
    let list = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    list.lines().map(str::to_string).collect()
}

fn difference(left: &BTreeSet<String>, right: &BTreeSet<String>) -> String {
    let rows: Vec<&str> = left.difference(right).map(String::as_str).collect();
    rows.join("\n")
}

#[test]
fn no_widget_type_has_a_method_that_the_native_type_lacks() {
    let extra = rows("extra");
    assert!(extra.is_empty(), "{}", difference(&extra, &BTreeSet::new()));
}

#[test]
fn missing_native_methods_are_the_known_ones() {
    let (missing, known) = (rows("missing"), known_missing_methods());
    assert!(
        missing == known,
        "methods that the simulator lost:\n{}\n\nmethods that it has now; delete these rows:\n{}",
        difference(&missing, &known),
        difference(&known, &missing),
    );
}

#[test]
fn each_concrete_native_type_can_be_created() {
    let listed: BTreeSet<String> = ABSTRACT_TYPES
        .into_iter()
        .chain(TYPES_WITHOUT_FACTORY)
        .filter(|name| NativeWidget::find(name).is_some())
        .map(str::to_string)
        .collect();
    assert_eq!(rows("uncreated"), listed);
}
