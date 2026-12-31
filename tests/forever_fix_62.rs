#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    // The expected amounts are those with 100 spell power, which is the intellect here.
    env.state().borrow_mut().player.stats.intellect = 100.0;
    env
}

fn replay(script: &str) {
    replay_env().exec(script).unwrap();
}

const HOLY_LIGHT: &str = r#"
    local function hover(spell)
        A_Admin.SetActionSlot(12, spell)
        local b = ActionButton12
        A_Admin.SetMouseOverFrame(b)
        b:GetScript('OnEnter')(b, true)
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[#lines + 1] = GameTooltip:GetLeftLine(i):GetText() or ''
        end
        b:GetScript('OnLeave')(b)
        return table.concat(lines, ' || ')
    end
    local light = hover(82326)
    assert(not light:find('35000', 1, true), 'Holy Light invented amount: ' .. light)
    local fireball = hover(133)
    assert(fireball:find('57 to 66 Fire damage', 1, true), 'Fireball control amount missing: ' .. fireball)
"#;

#[test]
fn holy_light_tooltip_omits_invented_amount() {
    replay(HOLY_LIGHT);
}

const HOLY_SHOCK: &str = r#"
    local function hover(spell)
        A_Admin.SetActionSlot(12, spell)
        local b = ActionButton12
        A_Admin.SetMouseOverFrame(b)
        b:GetScript('OnEnter')(b, true)
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[#lines + 1] = GameTooltip:GetLeftLine(i):GetText() or ''
        end
        b:GetScript('OnLeave')(b)
        return table.concat(lines, ' || ')
    end
    local shock = hover(20473)
    assert(shock:find('Blasts the target with Holy energy', 1, true), 'Holy Shock text: ' .. shock)
    -- The rows have 175 to 189 damage and 150 to 162 healing, and both add spell power.
    local damage = shock:match('causing (%d+) to %d+ Holy damage')
    local healing = shock:match('or (%d+) to %d+ healing')
    assert(damage and healing, 'Holy Shock amounts: ' .. shock)
    assert(tonumber(damage) > tonumber(healing), 'damage above healing: ' .. shock)
    assert(damage ~= healing, 'amounts move independently: ' .. shock)
    assert(not shock:find('10000', 1, true), 'Holy Shock invented amount: ' .. shock)
    assert(not shock:find('Holy Power', 1, true), 'Holy Shock Holy Power sentence: ' .. shock)
    local fireball = hover(133)
    assert(fireball:find('57 to 66 Fire damage', 1, true), 'Fireball control amount missing: ' .. fireball)
"#;

#[test]
fn holy_shock_tooltip_uses_evidenced_amounts() {
    replay(HOLY_SHOCK);
}

const ITEM_NAMES: &str = r#"
    local function check(id, name, level)
        assert(C_Item.GetItemNameByID(id) == name, 'name for ' .. id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        assert(GameTooltip:SetItemByID(id), 'tooltip for ' .. id)
        assert(GameTooltip:NumLines() > 0, 'lines for ' .. id)
        assert(GameTooltip:GetLeftLine(1):GetText() == name, 'first line for ' .. id)
        local second = GameTooltip:GetLeftLine(2):GetText() or ''
        local level_row = second:match('^Item Level (%d+)$')
        assert(tonumber(level_row) == level, 'level line for ' .. id .. ': ' .. second)
        GameTooltip:Hide()
    end
    -- Only equipment, projectiles and reagents show their level (answer 583).
    check(118, 'Minor Healing Potion', nil)
    check(2444, 'Ornate Buckler', 50)
"#;

#[test]
fn catalog_items_render_name_and_level_lines() {
    replay(ITEM_NAMES);
}

const HEARTHSTONE_USE: &str = r#"
    local function lines_for(id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetItemByID(id)
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[#lines + 1] = GameTooltip:GetLeftLine(i):GetText() or ''
        end
        GameTooltip:Hide()
        return lines
    end
    local hearth = table.concat(lines_for(6948), ' || ')
    assert(hearth:find('Use: Returns you to Stormwind City', 1, true),
        'Hearthstone Use line: ' .. hearth)
    local sword = table.concat(lines_for(19168), ' || ')
    assert(not sword:find('Use:', 1, true), 'sword must have no Use line: ' .. sword)
"#;

#[test]
fn usable_item_tooltip_carries_use_line() {
    replay(HEARTHSTONE_USE);
}

const MACRO_ACTION_INFO: &str = r#"
    A_Admin.SetManualClock(100)
    local function place(body)
        local id = CreateMacro('Audit62', 134400, body, false)
        A_Admin.SetMacroActionSlot(201, id)
        local kind, actual, sub = GetActionInfo(201)
        A_Admin.ClearActionSlot(201)
        DeleteMacro(id)
        return kind, actual, sub
    end
    local kind, id, sub = place('/say Hello')
    assert(kind == 'macro' and id == 1 and sub == '', 'unresolved macro keeps index: ' .. tostring(id))
    -- The name selects the highest known rank: Flash of Light Rank 6 at level 60.
    kind, id, sub = place('#showtooltip Flash of Light\n/cast Flash of Light')
    assert(kind == 'macro' and id == 19943 and sub == 'spell', 'resolved /cast macro projects spell: ' .. tostring(id))
"#;

#[test]
fn macro_action_info_separates_resolved_from_unresolved() {
    replay(MACRO_ACTION_INFO);
}
