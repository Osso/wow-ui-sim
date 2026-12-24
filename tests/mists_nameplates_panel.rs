#![cfg(feature = "client-mists")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

#[test]
fn mists_nameplate_driver_acquires_renderable_unit_frame() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path())
        .args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            if type(NamePlateDriverFrame) ~= "table" then
                error("NamePlateDriverFrame missing")
            end
            if tonumber(GetCVar("NamePlateVerticalScale")) == nil then
                error("NamePlateVerticalScale default is not numeric")
            end

            -- The path of NamePlatePreviewMixin:OnShow (Blizzard_SettingsDefinitions_Frame/Nameplates.lua).
            local plate = CreateFrame("Button", "MistsNamePlateRenderProbe", UIParent, "NamePlateScriptBaseTemplate")
            plate:SetPoint("CENTER")
            plate.explicitUnitToken = "player"
            plate.explicitEnemyFrameOptions = true
            local token = NamePlateConstants.PREVIEW_UNIT_TOKEN
            NamePlateDriverFrame:RegisterScriptNamePlate(plate, token)
            NamePlateDriverFrame:OnEvent("NAME_PLATE_CREATED", plate)
            NamePlateDriverFrame:OnEvent("NAME_PLATE_UNIT_ADDED", token)
            NamePlateDriverFrame:UpdateNamePlateOptions()

            local unitFrame = plate.UnitFrame
            if unitFrame == nil then
                error("driver did not acquire UnitFrame")
            end
            if plate:GetWidth() <= 0 or plate:GetHeight() <= 0 then
                error("driver did not set the plate size")
            end
            if math.abs(unitFrame:GetWidth() - plate:GetWidth()) > 0.01
                or math.abs(unitFrame:GetHeight() - plate:GetHeight()) > 0.01 then
                error("UnitFrame does not fill nameplate: " .. unitFrame:GetWidth() .. "x" .. unitFrame:GetHeight())
            end

            local healthBar = unitFrame.healthBar
            if healthBar == nil or healthBar:GetWidth() <= 0 or healthBar:GetHeight() <= 0 then
                error("health bar is not renderable")
            end
            if healthBar:GetStatusBarTexture() == nil or healthBar:GetStatusBarTexture():GetTexture() == nil then
                error("health bar texture missing")
            end

            local castBars = unitFrame.CastBarsContainer
            if castBars:GetWidth() <= 0 or castBars.castBar:GetHeight() <= 0 then
                error("cast bar is not renderable")
            end
            "#,
            "lua-errors",
        ])
        )
        .expect("failed to run wow-sim");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "wow-sim failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors("Nameplate rendering probe", &stdout, &stderr);
}
