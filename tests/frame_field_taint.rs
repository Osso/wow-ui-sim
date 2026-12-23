//! Table fields of frames take and lose taint as fields of plain tables do
//! (clean-room request 89): no `__newindex` in the client, `Mixin` is `rawset`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_helpers() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        function as_addon(body)
            debug.setobjecttaint(body, 'FieldAddon')
            return body()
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
            assert(issecure(), 'the taint left the reading call')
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
            assert(issecure(), 'the taint left the Mixin call')
            "#,
        )
        .unwrap();
}
