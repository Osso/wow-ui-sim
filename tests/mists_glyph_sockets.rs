//! Glyph sockets, the clear spell and both glyph dialogs of the original Mists frames.
#![cfg(feature = "client-mists")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};
use wow_ui_sim::lua_api::WowLuaEnv;

/// Socket 2 is major and socket 1 is minor. Both glyphs of the list are major.
const SETUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetPlayerLevel(90)
    HOLY_LIGHT, HOLY_SHOCK = 5001, 706
    function Results(...) return select('#', ...), ... end
    function SocketGlyph(id) return (select(6, GetGlyphSocketInfo(id))) end
"#;

/// Places Holy Light through the glyph list, and opens each dialog with a click on its socket.
const PANEL: &str = r#"
    ToggleGlyphFrame()
    assert(GlyphFrame and GlyphFrame:IsVisible(), 'the glyph frame did not open')
    events = {}
    local recorder = CreateFrame('Frame')
    for _, name in ipairs({'GLYPH_ADDED', 'GLYPH_REMOVED', 'GLYPH_UPDATED'}) do
        recorder:RegisterEvent(name)
    end
    recorder:SetScript('OnEvent', function(_, event, id) table.insert(events, event .. ':' .. id) end)
    function ClickGlyph(glyphID)
        for _, button in ipairs(GlyphFrame.scrollFrame.buttons) do
            if button:IsShown() and button.glyphID == glyphID then
                button:Click('LeftButton')
                return
            end
        end
        error('glyph ' .. glyphID .. ' is not in the list')
    end
    function OpenRemoval()
        A_Admin.SetShiftKeyDown(true)
        GlyphFrameGlyph2:Click('RightButton')
        A_Admin.SetShiftKeyDown(false)
        return assert(StaticPopup_FindVisible('CONFIRM_REMOVE_GLYPH'), 'no removal dialog')
    end
    function OpenPlacement()
        ClickGlyph(HOLY_SHOCK)
        GlyphFrameGlyph2:Click('LeftButton')
        return assert(StaticPopup_FindVisible('CONFIRM_GLYPH_PLACEMENT'), 'no placement dialog')
    end
    function CheckCost(dialog, format, name, color, enabled)
        local text = dialog:GetTextFontString():GetText()
        local expected = format:format(name, color, 1, 'Tome of the Clear Mind')
        assert(text == expected, tostring(text))
        assert(dialog:GetButton1():IsEnabled() == enabled, 'state of the Yes button')
    end
    ClickGlyph(HOLY_LIGHT)
    GlyphFrameGlyph2:Click('LeftButton')
    assert(SocketGlyph(2) == HOLY_LIGHT and table.concat(events, ' ') == 'GLYPH_ADDED:2')
"#;

fn with_env(check: impl FnOnce(&WowLuaEnv) + Send + 'static) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(SETUP).unwrap();
        check(&env);
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    });
}

fn run(script: &'static str) {
    with_env(move |env| env.exec(script).unwrap());
}

fn run_in_panel(script: &'static str) {
    with_env(move |env| {
        env.exec(PANEL).unwrap();
        env.exec(script).unwrap();
    });
}

#[test]
fn the_player_level_selects_the_clear_spell() {
    run(r#"
        local powder = {'Vanishing Powder', 133849, 89964}
        local dust = {'Dust of Disappearance', 236758, 90647}
        local tome = {'Tome of the Clear Mind', 633139, 111621}
        for level, clear in pairs({[80] = powder, [81] = dust, [85] = dust, [86] = tome, [90] = tome}) do
            A_Admin.SetPlayerLevel(level)
            local results, name, count, icon, spell, cost = Results(GetGlyphClearInfo())
            assert(results == 5, level)
            assert(name == clear[1] and icon == clear[2] and spell == clear[3], level .. ' ' .. name)
            assert(count == 0 and cost == 1, level)
        end
        A_Admin.AddBagItem(0, 1, 79249, 3)
        assert(select(2, GetGlyphClearInfo()) == 3)
    "#);
}

#[test]
fn socket_functions_check_their_argument() {
    run(r#"
        for _, name in ipairs({'PlaceGlyphInSocket', 'RemoveGlyphFromSocket'}) do
            for _, call in ipairs({function() _G[name]() end, function() _G[name]({}) end}) do
                local ok, message = pcall(call)
                assert(not ok and message:find('Usage: ' .. name, 1, true), tostring(message))
            end
            assert(Results(_G[name](0)) == 0 and Results(_G[name](7)) == 0, name)
        end
        assert(C_GlyphInfo.UseGlyph(HOLY_LIGHT))
        assert(PlaceGlyphInSocket(2.9) == true and SocketGlyph(2) == HOLY_LIGHT)
        assert(Results(RemoveGlyphFromSocket(2.9)) == 0 and SocketGlyph(2) == nil)
        assert(Results(RemoveGlyphFromSocket(2)) == 0)
    "#);
}

#[test]
fn a_glyph_needs_a_free_use_and_a_socket_of_its_type() {
    run(r#"
        local results, placed = Results(PlaceGlyphInSocket(2))
        assert(results == 1 and placed == false, 'no pending glyph')
        assert(select(2, GetGlyphInfo(1)) == 1, 'the glyph is major')
        for id = 1, 6 do
            assert(select(2, GetGlyphSocketInfo(id)) == (id % 2 == 0 and 1 or 2), id)
        end
        C_GlyphInfo.UseGlyph(HOLY_LIGHT)
        assert(not GlyphMatchesSocket(1) and PlaceGlyphInSocket(1) == false, 'minor socket')
        assert(SocketGlyph(1) == nil and HasPendingGlyphCast())
        assert(GlyphMatchesSocket(2) and PlaceGlyphInSocket(2) == true)
        C_GlyphInfo.UseGlyph(HOLY_LIGHT)
        assert(PlaceGlyphInSocket(4) == false and SocketGlyph(4) == nil, 'glyph used two times')
    "#);
}

#[test]
fn the_removal_dialog_needs_the_clear_item() {
    run_in_panel(
        r#"
        local name = GetSpellInfo(635)
        local dialog = OpenRemoval()
        CheckCost(dialog, CONFIRM_REMOVE_GLYPH, name, RED_FONT_COLOR_CODE, false)
        dialog:GetButton1():Click()
        assert(SocketGlyph(2) == HOLY_LIGHT, 'the disabled button removed the glyph')
        dialog:Hide()

        A_Admin.AddBagItem(0, 1, 79249, 1)
        dialog = OpenRemoval()
        CheckCost(dialog, CONFIRM_REMOVE_GLYPH, name, GREEN_FONT_COLOR_CODE, true)
        dialog:GetButton1():Click()
        assert(SocketGlyph(2) == nil and not GlyphFrameGlyph2.spell)
        assert(table.concat(events, ' ') == 'GLYPH_ADDED:2 GLYPH_REMOVED:2', table.concat(events, ' '))
    "#,
    );
}

#[test]
fn the_placement_dialog_needs_the_clear_item() {
    run_in_panel(
        r#"
        local dialog = OpenPlacement()
        CheckCost(dialog, CONFIRM_GLYPH_PLACEMENT, 'Glyph of Holy Shock', RED_FONT_COLOR_CODE, false)
        dialog:GetButton1():Click()
        assert(SocketGlyph(2) == HOLY_LIGHT, 'the disabled button replaced the glyph')
        dialog:Hide()

        A_Admin.AddBagItem(0, 1, 79249, 1)
        dialog = OpenPlacement()
        CheckCost(dialog, CONFIRM_GLYPH_PLACEMENT, 'Glyph of Holy Shock', GREEN_FONT_COLOR_CODE, true)
        dialog:GetButton1():Click()
        assert(SocketGlyph(2) == HOLY_SHOCK and GlyphFrameGlyph2.spell == 63224)
        assert(table.concat(events, ' ') == 'GLYPH_ADDED:2 GLYPH_UPDATED:2', table.concat(events, ' '))
    "#,
    );
}

#[test]
fn quest_quality_and_follower_state_constants_have_the_client_values() {
    run(r#"
        assert(LE_WORLD_QUEST_QUALITY_COMMON == 1 and LE_WORLD_QUEST_QUALITY_RARE == 2)
        assert(LE_WORLD_QUEST_QUALITY_EPIC == 3 and NUM_LE_WORLD_QUEST_QUALITYS == 3)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_ALIVE == 1)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_DEAD == 2)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_SAVED == 3)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_OUT_OF_DURABILITY == 4)
        assert(NUM_LE_FOLLOWER_MISSION_COMPLETE_STATES == 4)
        local color = ITEM_QUALITY_COLORS[LE_ITEM_QUALITY_RARE]
        assert(WORLD_QUEST_QUALITY_COLORS[LE_WORLD_QUEST_QUALITY_RARE] == color)
    "#);
}
