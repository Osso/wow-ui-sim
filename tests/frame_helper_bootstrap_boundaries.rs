use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn bare_frames_have_no_stock_mixin_methods() {
    let env = WowLuaEnv::new().unwrap();
    let found: String = env
        .eval(
            r#"
            local found = {}
            for _, frameType in ipairs({'Frame', 'Button', 'GameTooltip'}) do
                local frame = CreateFrame(frameType, nil, UIParent)
                for _, name in ipairs({
                    'AddDataProvider', 'RemoveDataProvider', 'SetTitle', 'SetPortraitToAsset',
                    'SetInterpolateScroll', 'CanInterpolateScroll', 'Update', 'SetDirtyMethod',
                    'MarkDirty', 'IsDirty', 'AddModule', 'RemoveModule', 'RemoveAllModules',
                    'HasModule', 'IsInitialized', 'IsInDefaultPosition',
                }) do
                    if frame[name] ~= nil then found[#found + 1] = frameType .. ':' .. name end
                end
            end
            return table.concat(found, ' ')
            "#,
        )
        .unwrap();
    assert_eq!(found, "");
}
