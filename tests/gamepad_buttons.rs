#[cfg(not(feature = "client-wrath"))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn virtual_gamepad_configuration_and_outputs() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
        &["Blizzard_SharedXML"],
        &[],
        |env, _| {
            env.exec(include_str!("gamepad_runtime_contract.lua"))
                .unwrap();
        },
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn issue52_gamepad_button_scripts_register_on_every_frame_type_only() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        for _, kind in ipairs({'Frame','Button','CheckButton'}) do
            local frame = CreateFrame(kind)
            for _, script in ipairs({'OnGamePadButtonDown','OnGamePadButtonUp'}) do
                assert(frame:HasScript(script), kind .. ':' .. script)
                local handler = function() error('registration must not dispatch') end
                frame:SetScript(script, handler)
                assert(frame:GetScript(script) == handler)
                frame:SetScript(script, nil)
                assert(frame:GetScript(script) == nil)
            end
        end
        local frame = CreateFrame('Frame')
        for _, object in ipairs({frame:CreateTexture(), frame:CreateFontString(), frame:CreateLine(), frame:CreateAnimationGroup()}) do
            assert(not object:HasScript('OnGamePadButtonDown'))
            assert(not object:HasScript('OnGamePadButtonUp'))
        end
    "#).unwrap();
}
