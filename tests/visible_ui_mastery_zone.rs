#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn game_env(class: Option<u32>) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    if let Some(class) = class {
        env.exec(&format!("A_Admin.SetPlayerClass({class})"))
            .unwrap();
        #[cfg(feature = "client-retail")]
        env.exec("A_Admin.SetSpec(2)").unwrap();
    }
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

const OPEN_PAPER_DOLL: &str = r#"
    A_Admin.SetManualClock(100)
    ToggleCharacter('PaperDollFrame')
    A_Admin.AdvanceTime(0.1)
    assert(PaperDollFrame:IsVisible())
    function FindMasteryRow()
        local row = EnumerateFrames()
        while row do
            if row:IsVisible() and row.Label and row.Label.GetText
                and row.Label:GetText() == STAT_MASTERY .. ':' then
                return row
            end
            row = EnumerateFrames(row)
        end
    end
"#;

#[cfg(feature = "client-retail")]
const HOVER_MASTERY: &str = r#"
    function HoverMastery()
        GameTooltip:Hide()
        local row = assert(FindMasteryRow(), 'visible Mastery row missing')
        A_Admin.SetMouseOverFrame(row)
        row:GetScript('OnEnter')(row, true)
        assert(GameTooltip:IsVisible(), 'Mastery tooltip is hidden')
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[i] = _G['GameTooltipTextLeft' .. i]:GetText() or ''
        end
        return table.concat(lines, '\n')
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_mastery_hover_names_fire_and_marksmanship() {
    for (class, title) in [(8, "Mastery: Ignite"), (3, "Mastery: Sniper Training")] {
        let env = game_env(Some(class));
        env.exec(OPEN_PAPER_DOLL).unwrap();
        env.exec(HOVER_MASTERY).unwrap();
        let lines: String = env.eval("return HoverMastery()").unwrap();
        assert!(lines.contains(title), "missing {title}: {lines}");
        assert!(lines.contains("[+"), "missing rating line: {lines}");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_mastery_hover_shows_linear_rating_contribution() {
    let env = game_env(Some(2));
    env.exec(OPEN_PAPER_DOLL).unwrap();
    env.exec(HOVER_MASTERY).unwrap();
    for (rating, expected) in [
        (184, "Mastery: 184 [+4.00%]"),
        (368, "Mastery: 368 [+8.00%]"),
    ] {
        let mut sim = env.state().borrow_mut();
        sim.player.level = 90;
        sim.player.stats.mastery_rating = rating;
        drop(sim);
        let lines: String = env.eval("return HoverMastery()").unwrap();
        assert!(lines.contains(expected), "missing {expected}: {lines}");
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_camelot_paper_doll_has_no_mastery_row() {
    for class in [8, 3, 2] {
        let env = game_env(Some(class));
        env.exec(OPEN_PAPER_DOLL).unwrap();
        env.exec("assert(not FindMasteryRow(), 'unexpected visible Mastery row')")
            .unwrap();
    }
}

#[test]
fn original_minimap_caption_updates_for_zone_and_subzone() {
    let env = game_env(None);
    env.exec(MINIMAP_TRANSITIONS).unwrap();
}

const MINIMAP_TRANSITIONS: &str = r#"
    assert(MinimapZoneText:IsVisible())
    local function caption(expected)
        assert(MinimapZoneText:GetText() == expected,
            'expected ' .. expected .. ', got ' .. tostring(MinimapZoneText:GetText()))
    end
    caption(GetZoneText() == 'Westfall' and 'Sentinel Hill' or 'The Forgegrounds')
    A_Admin.SetSubZone('Old Town')
    caption('Old Town')
    for _, zone in ipairs({{'Dalaran', 4395}, {'Orgrimmar', 1637}}) do
        A_Admin.SetZone(zone[1], zone[2])
        caption(zone[1])
    end
    for _, subzone in ipairs({'Valley of Strength', 'Valley of Honor'}) do
        A_Admin.SetSubZone(subzone)
        caption(subzone)
    end
"#;
