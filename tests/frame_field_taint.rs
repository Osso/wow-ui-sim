//! Table fields of frames take and lose taint as fields of plain tables do
//! (clean-room request 89): no `__newindex` in the client, `Mixin` is `rawset`.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::{
    XmlElement, clear_templates, parse_xml, register_font_string_template, register_template,
};

fn env_with_helpers() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        function as_addon(body)
            debug.setobjecttaint(body, 'FieldAddon')
            return select(2, assert(securecall(pcall, body)))
        end
        function assert_tainted(object, key)
            local secure, source = issecurevariable(object, key)
            assert(not secure and source == 'FieldAddon', 'not tagged: ' .. tostring(key))
        end
        function assert_secure(object, key)
            assert(issecurevariable(object, key), 'tagged: ' .. tostring(key))
        end
        "#,
    )
    .expect("helpers");
    env
}

#[test]
fn new_frame_field_takes_the_writer_taint() {
    env_with_helpers()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame.own = 1
            as_addon(function() frame.added, frame[7] = 1, 1 end)
            assert_secure(frame, 'own')
            assert_tainted(frame, 'added')
            assert_tainted(frame, 7)
            "#,
        )
        .unwrap();
}

#[test]
fn tainted_overwrite_and_nil_write_tag_a_secure_field() {
    env_with_helpers()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            frame.over, frame.gone, frame.raw = 1, 1, 1
            as_addon(function()
                frame.over = 2
                frame.gone = nil
                rawset(frame, 'raw', 2)
                rawset(frame, 'rawNew', 2)
            end)
            for _, key in ipairs({ 'over', 'gone', 'raw', 'rawNew' }) do
                assert_tainted(frame, key)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn secure_store_clears_the_tag() {
    env_with_helpers()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            as_addon(function() frame.set, frame.raw, frame.gone = 1, 1, 1 end)
            frame.set = 2
            rawset(frame, 'raw', 2)
            frame.gone = nil
            for _, key in ipairs({ 'set', 'raw', 'gone' }) do
                assert_secure(frame, key)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn secure_reader_of_a_new_frame_field_becomes_tainted() {
    env_with_helpers()
        .exec(
            r#"
            local frame = CreateFrame('Frame')
            as_addon(function() frame.added = 1 end)
            local function read()
                assert(issecure(), 'secure before the read')
                local value = frame.added
                return debug.getstacktaint()
            end
            assert(read() == 'FieldAddon', 'the read did not taint the reader')
            assert(debug.getstacktaint() == 'FieldAddon', 'the taint stays with the caller')
            "#,
        )
        .unwrap();
}

#[test]
fn mixin_by_an_addon_tags_frame_and_table_fields() {
    env_with_helpers()
        .exec(
            r#"
            local methods = { OnShow = function() end, value = 1 }
            local frame, object = CreateFrame('Frame'), {}
            local secureFrame, made = CreateFrame('Frame'), nil
            Mixin(secureFrame, methods)
            as_addon(function()
                Mixin(frame, methods)
                Mixin(object, methods)
                made = CreateFromMixins(methods)
            end)
            for _, target in ipairs({ frame, object, made }) do
                assert_tainted(target, 'OnShow')
                assert_tainted(target, 'value')
            end
            assert_secure(secureFrame, 'OnShow')
            assert_secure(CreateFromMixins(methods), 'value')
            "#,
        )
        .unwrap();
}

#[test]
fn a_tagged_mixin_field_spreads_its_source() {
    env_with_helpers()
        .exec(
            r#"
            local methods = {}
            as_addon(function() methods.value = 1 end)
            local object = CreateFromMixins(methods)
            assert_tainted(object, 'value')
            assert(debug.getstacktaint() == 'FieldAddon', 'the taint stays with the caller')
            "#,
        )
        .unwrap();
}

const SECURE_TEMPLATE: &str = r#"<Ui>
    <Frame name="FieldSecureTemplate" parentKey="FromTemplate" virtual="true">
        <KeyValues><KeyValue key="fromKeyValue" value="yes"/></KeyValues>
        <Frames><Frame parentKey="Child"/></Frames>
    </Frame>
</Ui>"#;

const ADDON_XML: &str = r#"<Ui>
    <Script file="FieldAddon.lua"/>
    <Frame name="FieldAddonFrame" parent="UIParent" parentKey="FieldAddonKey" mixin="FieldAddonMixin">
        <KeyValues><KeyValue key="fromKeyValue" value="yes"/></KeyValues>
        <Layers><Layer><Texture parentKey="Art"/></Layer></Layers>
        <Frames><Frame parentKey="Child"/></Frames>
    </Frame>
</Ui>"#;

/// Write an addon into a folder with its name: the source of an addon.
fn load_field_addon(env: &WowLuaEnv) {
    let addons = tempfile::tempdir().unwrap();
    let dir = addons.path().join("FieldAddon");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("FieldAddon.toc"), "FieldAddon.xml\n").unwrap();
    std::fs::write(dir.join("FieldAddon.xml"), ADDON_XML).unwrap();
    std::fs::write(
        dir.join("FieldAddon.lua"),
        "FieldAddonMixin = { Ping = function() end }",
    )
    .unwrap();
    load_addon(&env.loader_env(), &dir.join("FieldAddon.toc")).unwrap();
}

#[test]
fn addon_xml_stores_are_tagged_with_the_addon() {
    let env = env_with_helpers();
    load_field_addon(&env);
    env.exec(
        r#"
        assert_tainted(UIParent, 'FieldAddonKey')
        for _, key in ipairs({ 'Child', 'Art', 'fromKeyValue', 'Ping' }) do
            assert_tainted(FieldAddonFrame, key)
        end
        assert(issecure(), 'the loader restores its own source')
        "#,
    )
    .unwrap();
}

#[test]
fn secure_template_of_an_addon_constructor_stays_secure() {
    clear_templates();
    let env = env_with_helpers();
    let ui = parse_xml(SECURE_TEMPLATE).unwrap();
    let XmlElement::Frame(frame) = &ui.elements[0] else {
        panic!("Expected a frame");
    };
    register_template("FieldSecureTemplate", "Frame", frame.clone());
    env.exec(
        r#"
        local parent = CreateFrame('Frame')
        local made = as_addon(function()
            return CreateFrame('Frame', nil, parent, 'FieldSecureTemplate')
        end)
        assert_secure(parent, 'FromTemplate')
        assert_secure(made, 'fromKeyValue')
        assert_secure(made, 'Child')
        "#,
    )
    .unwrap();
}

const SLOT_TEMPLATES: &str = r#"<Ui>
    <Button name="FieldButtonTemplate" virtual="true">
        <NormalTexture parentKey="NormalTexture"/>
    </Button>
    <StatusBar name="FieldBarTemplate" virtual="true">
        <BarTexture parentKey="Bar"/>
    </StatusBar>
    <FontString name="FieldFontTemplate" virtual="true" mixin="FieldRegionMixin"/>
</Ui>"#;

const SLOT_ADDON_XML: &str = r#"<Ui>
    <Button name="FieldSlotButton" inherits="FieldButtonTemplate"/>
    <StatusBar name="FieldSlotBar" inherits="FieldBarTemplate"/>
    <Frame name="FieldSlotRegion">
        <Layers><Layer>
            <FontString parentKey="Label" inherits="FieldFontTemplate"/>
        </Layer></Layers>
    </Frame>
</Ui>"#;

/// Declare the slot templates as secure code does.
fn register_slot_templates(env: &WowLuaEnv) {
    clear_templates();
    for element in &parse_xml(SLOT_TEMPLATES).unwrap().elements {
        match element {
            XmlElement::Button(button) => {
                register_template("FieldButtonTemplate", "Button", button.clone())
            }
            XmlElement::StatusBar(bar) => {
                register_template("FieldBarTemplate", "StatusBar", bar.clone())
            }
            XmlElement::FontString(font) => {
                register_font_string_template("FieldFontTemplate", font.clone())
            }
            _ => panic!("unexpected element"),
        }
    }
    env.exec("FieldRegionMixin = { Trim = function() end }")
        .unwrap();
}

#[test]
fn inherited_slots_of_an_addon_constructor_stay_secure() {
    let env = env_with_helpers();
    register_slot_templates(&env);
    env.exec(
        r#"
        local button, bar, holder, label = as_addon(function()
            local holder = CreateFrame('Frame')
            return CreateFrame('Button', nil, nil, 'FieldButtonTemplate'),
                CreateFrame('StatusBar', nil, nil, 'FieldBarTemplate'),
                holder, holder:CreateFontString(nil, 'ARTWORK', 'FieldFontTemplate')
        end)
        assert(button.NormalTexture and bar.Bar and label.Trim, 'slots are missing')
        assert_secure(button, 'NormalTexture')
        assert_secure(bar, 'Bar')
        assert_secure(label, 'Trim')
        "#,
    )
    .unwrap();
}

#[test]
fn inherited_slots_of_addon_xml_stay_secure() {
    let env = env_with_helpers();
    register_slot_templates(&env);
    let addons = tempfile::tempdir().unwrap();
    let dir = addons.path().join("FieldSlots");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("FieldSlots.toc"), "FieldSlots.xml\n").unwrap();
    std::fs::write(dir.join("FieldSlots.xml"), SLOT_ADDON_XML).unwrap();
    load_addon(&env.loader_env(), &dir.join("FieldSlots.toc")).unwrap();
    env.exec(
        r#"
        assert(FieldSlotRegion.Label.Trim, 'region mixin is missing')
        assert(FieldSlotButton.NormalTexture and FieldSlotBar.Bar, 'slots are missing')
        assert_secure(FieldSlotButton, 'NormalTexture')
        assert_secure(FieldSlotBar, 'Bar')
        assert_secure(FieldSlotRegion.Label, 'Trim')
        "#,
    )
    .unwrap();
}

#[test]
fn addon_xml_mixin_without_key_values_is_tagged() {
    let env = env_with_helpers();
    let addons = tempfile::tempdir().unwrap();
    let dir = addons.path().join("FieldPlain");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("FieldPlain.toc"), "FieldPlain.xml\n").unwrap();
    std::fs::write(
        dir.join("FieldPlain.xml"),
        r#"<Ui><Frame name="FieldPlainFrame" mixin="FieldPlainMixin"/></Ui>"#,
    )
    .unwrap();
    env.exec("FieldPlainMixin = { Ping = function() end }")
        .unwrap();
    load_addon(&env.loader_env(), &dir.join("FieldPlain.toc")).unwrap();
    env.exec(
        r#"
        local secure, source = issecurevariable(FieldPlainFrame, 'Ping')
        assert(not secure and source == 'FieldPlain', 'the XML mixin was not tagged')
        "#,
    )
    .unwrap();
}

#[test]
fn hooksecurefunc_keeps_the_tag_of_the_hooked_key() {
    env_with_helpers()
        .exec(
            r#"
            as_addon(function() function AddonHookTarget() end end)
            BlizzardHookTarget = function() end
            local frame = CreateFrame('Frame')
            hooksecurefunc('AddonHookTarget', function() end)
            as_addon(function()
                hooksecurefunc('BlizzardHookTarget', function() end)
                hooksecurefunc(frame, 'GetName', function() end)
            end)
            assert_tainted(_G, 'AddonHookTarget')
            assert_secure(_G, 'BlizzardHookTarget')
            assert_secure(frame, 'GetName')
            "#,
        )
        .unwrap();
}

#[test]
fn secure_write_over_an_addon_global_clears_its_tag() {
    env_with_helpers()
        .exec(
            r#"
            BlizzardGlobal = 1
            as_addon(function() BlizzardGlobal = 2 end)
            assert_tainted(_G, 'BlizzardGlobal')
            BlizzardGlobal = 3
            assert_secure(_G, 'BlizzardGlobal')
            "#,
        )
        .unwrap();
}

#[test]
fn a_function_without_a_tag_stores_under_the_source_of_its_caller() {
    env_with_helpers()
        .exec(
            r#"
            local frame, plain = CreateFrame('Frame'), {}
            local function store(key)
                frame[key], plain[key] = 1, 1
            end
            store('secure')
            as_addon(function() store('addon') end)
            assert_secure(frame, 'secure')
            assert_secure(plain, 'secure')
            assert_tainted(frame, 'addon')
            assert_tainted(plain, 'addon')
            assert(issecure(), 'the taint ends with the call')
            "#,
        )
        .unwrap();
}

#[test]
fn an_addon_hook_does_not_taint_the_original() {
    env_with_helpers()
        .exec(
            r#"
            local fields = {}
            function HookedStore(key) fields[key] = 1 end
            as_addon(function()
                hooksecurefunc('HookedStore', function() end)
                hooksecurefunc('HookedStore', function() end)
            end)
            HookedStore('stored')
            assert_secure(fields, 'stored')
            "#,
        )
        .unwrap();
}

/// The source of the add-on in `as_addon` reaches a function without a tag that it registers.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn timer_and_event_callbacks_run_under_the_source_of_their_registration() {
    let env = env_with_helpers();
    env.exec(
        r#"
        SeenSources = {}
        local function note(key)
            return function() SeenSources[key] = debug.getstacktaint() or 'secure' end
        end
        local callbacks = {}
        for _, key in ipairs({ 'secure timer', 'secure event', 'addon timer', 'addon event' }) do
            callbacks[key] = note(key)
        end
        local function register(owner)
            C_Timer.After(0, callbacks[owner .. ' timer'])
            RegisterEventCallback('ENCOUNTER_STATE_CHANGED', callbacks[owner .. ' event'])
        end
        register('secure')
        as_addon(function() register('addon') end)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.fire_event("ENCOUNTER_STATE_CHANGED").unwrap();
    env.exec(
        r#"
        assert(issecure(), 'the host stays secure')
        for key, expected in pairs({
            ['secure timer'] = 'secure', ['secure event'] = 'secure',
            ['addon timer'] = 'FieldAddon', ['addon event'] = 'FieldAddon',
        }) do
            local seen = SeenSources[key]
            assert(seen == expected, key .. ': ' .. tostring(seen))
        end
        "#,
    )
    .unwrap();
}

#[test]
fn a_hook_runs_under_its_installer_and_the_caller_keeps_its_source() {
    env_with_helpers()
        .exec(
            r#"
            local seen = {}
            local function note(key) seen[key] = debug.getstacktaint() or 'secure' end
            function SourceHooked() note('original') end
            local function hook() note('hook') end
            as_addon(function() hooksecurefunc('SourceHooked', hook) end)
            SourceHooked()
            assert(issecure(), 'the caller has its source again')
            assert(seen.original == 'secure', seen.original)
            assert(seen.hook == 'FieldAddon', seen.hook)
            "#,
        )
        .unwrap();
}

#[test]
fn securecallmethod_keeps_the_source_of_the_caller_and_takes_the_tag_of_the_method() {
    env_with_helpers()
        .exec(
            r#"
            local function source() return debug.getstacktaint() or 'secure' end
            local object = { Source = source }
            assert(securecallmethod(object, 'Source') == 'secure')
            as_addon(function()
                assert(securecallmethod(object, 'Source') == 'FieldAddon')
            end)
            as_addon(function() object.Source = source end)
            assert(securecallmethod(object, 'Source') == 'FieldAddon', 'the tag of the method')
            assert(issecure(), 'the caller has its source again')
            "#,
        )
        .unwrap();
}
