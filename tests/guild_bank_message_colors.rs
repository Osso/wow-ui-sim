#![cfg(all(
    any(feature = "client-wowforever", feature = "client-retail"),
    feature = "gui"
))]

use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::render::{GlyphAtlas, WowFontSystem};

#[test]
fn original_guild_bank_item_and_money_logs_render_inline_colors() {
    let env = guild_bank_env();
    env.exec(LOGS).unwrap();
    for (tab, actor, withdrawal) in [(2, "Cara", true), (3, "Bob", false)] {
        env.exec(&format!("GuildBankFrameTab{tab}:Click(); assert(GuildBankMessageFrame:IsVisible()); assert(GuildBankMessageFrame:GetMessageInfo(1):find('{actor}', 1, true))")).unwrap();
        env.exec(RESOLVE_LOG_LINES).unwrap();
        let colors = log_glyph_colors(&env);
        assert!(
            colors
                .iter()
                .any(|&[r, g, b, _]| r > g && g > 0.4 && b < 0.01),
            "gold actor missing from tab {tab}"
        );
        assert!(
            colors
                .iter()
                .any(|&[r, g, b, _]| r < 0.01 && g > 0.15 && (g - b).abs() < 0.01),
            "teal age missing from tab {tab}"
        );
        assert_eq!(
            colors
                .iter()
                .any(|&[r, g, b, _]| r > 0.8 && g < 0.2 && b < 0.2),
            withdrawal,
            "withdrawal color on tab {tab}"
        );
    }
}

fn guild_bank_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env
}

fn log_glyph_colors(env: &WowLuaEnv) -> Vec<[f32; 4]> {
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let sim = env.state().borrow();
    let log = sim.widgets.get_id_by_name("GuildBankMessageFrame").unwrap();
    let log = sim.widgets.get(log).unwrap();
    let container = sim
        .widgets
        .get(log.children_keys["FontStringContainer"])
        .unwrap();
    let buckets = [container.children.clone()];
    let params = RegistryQuadBatchParams::new(&sim.widgets, (1600.0, 1200.0), &buckets)
        .root_name(Some("GuildBankMessageFrame"))
        .text_ctx(Some((&mut fonts, &mut glyphs)));
    build_quad_batch_for_registry(params)
        .vertices
        .into_iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|vertex| vertex.color)
        .collect()
}

const RESOLVE_LOG_LINES: &str = r#"
    A_Admin.AdvanceTime(0.1)
    local regions = {GuildBankMessageFrame.FontStringContainer:GetRegions()}
    local visible = 0
    for _, line in ipairs(regions) do
        if line:IsVisible() then
            local x, y, width, height = line:GetRect()
            assert(x and y and width > 0 and height > 0)
            visible = visible + 1
        end
    end
    assert(visible > 0, 'the original message frame did not create a visible line')
"#;

const LOGS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetGuildInfo('Vault Keepers', 'Banker', 12)
    A_Admin.AddGuildBankTab('General', 'Interface/Icons/INV_Misc_Bag_10', true, true, -1, -1, false)
    A_Admin.SetGuildBankLogs([=[{
        "items":{"1":[{"action":"withdraw","name":"Cara","itemLink":"|Hitem:2840|h[Copper Bar]|h","count":3,"elapsed":[0,0,0,1]}]},
        "money":[{"action":"deposit","name":"Bob","amount":12345,"elapsed":[0,0,0,2]}]
    }]=])
    A_Admin.OpenGuildBank()
"#;
