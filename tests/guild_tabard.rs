//! The design of the guild tabard and its stock consumers.

use crate::common::panel_fixtures::started_panel_env;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Emblem 0 with color 0, border 0 with color 0, background color 49.
const DESIGN: &str = "A_Admin.SetGuildTabardDesign(0, 0, 0, 0, 49)";

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_design_gives_the_six_files_and_a_guild_without_one_gives_none() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(select('#', GetGuildTabardFiles()) == 0)")
        .unwrap();
    env.exec(DESIGN).unwrap();
    let files: String = env
        .eval("return table.concat({GetGuildTabardFiles()}, ' ')")
        .unwrap();
    assert_eq!(files, "180159 180158 180399 180398 180163 180162");
    env.exec("assert(not pcall(A_Admin.SetGuildTabardDesign, 9999, 0, 0, 0, 0))")
        .unwrap();
}

#[cfg(feature = "client-wrath")]
#[test]
fn a_design_gives_the_names_of_the_six_files() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(DESIGN).unwrap();
    let names: String = env
        .eval("return table.concat({GetGuildTabardFileNames()}, ' ')")
        .unwrap();
    let folder = r"Textures\GuildEmblems\";
    let expected = [
        "Background_49_TU_U",
        "Background_49_TL_U",
        "Emblem_00_00_TU_U",
        "Emblem_00_00_TL_U",
        "Border_00_00_TU_U",
        "Border_00_00_TL_U",
    ];
    assert_eq!(
        names,
        expected.map(|name| format!("{folder}{name}")).join(" ")
    );
}

#[test]
fn the_shipped_character_has_a_guild_with_a_tabard() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec("assert(select(10, GetGuildLogoInfo()) ~= '')")
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_guild_button_takes_the_background_color() {
    let env = started_panel_env();
    env.exec(DESIGN).unwrap();
    env.exec(
        r#"
        GuildMicroButton:UpdateTabard(true)
        local red, green, blue = GuildMicroButton:GetNormalTexture():GetVertexColor()
        local color = C_GuildInfo.GetGuildTabardInfo('player').backgroundColor
        assert(math.abs(red - color.r) < 0.01 and math.abs(green - color.g) < 0.01)
        assert(math.abs(blue - color.b) < 0.01 and red + green + blue < 2.99)
    "#,
    )
    .unwrap();
}

#[cfg(not(any(vanilla_client_api, feature = "client-wrath")))]
#[test]
fn the_guild_bank_shows_the_emblem() {
    let env = started_panel_env();
    env.exec(DESIGN).unwrap();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_GuildBankUI'))
        GuildBankFrame:UpdateTabard()
        local emblem = GuildBankFrame.Emblem
        assert(emblem.BackgroundUL:GetTexture() == 180159, tostring(emblem.BackgroundUL:GetTexture()))
        assert(emblem.UL:GetTexture() == 180399 and emblem.BR:GetTexture() == 180398)
        assert(emblem.BorderUR:GetTexture() == 180163 and emblem.BorderBL:GetTexture() == 180162)
    "#,
    )
    .unwrap();
}
