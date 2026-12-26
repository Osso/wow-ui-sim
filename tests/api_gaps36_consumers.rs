#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::PetActionSlot;

fn full_ui() -> WowLuaEnv {
    prefork_full_ui_preload::load_full_game_ui().unwrap()
}

#[test]
fn original_color_mixin_formats_two_colors() {
    let env = full_ui();
    env.exec(
        r#"
        local a = CreateColor(1, 0.5, 0, 0.25)
        local b = CreateColor(0, 0, 1, 0.75)
        assert(a:GenerateHexColor() == 'ffff7f00')
        assert(b:GenerateHexColor() == 'ff0000ff')
        assert(a:WrapTextInColorCode('Ready') == '|cffff7f00Ready|r')
        assert(WrapTextInColor('Wait', b) == '|cff0000ffWait|r')
        assert(WrapTextInColorCode('Ready', 'ff112233') == '|cff112233Ready|r')
        assert(WrapTextInColorCode('Wait', 'ff998877') == '|cff998877Wait|r')
        assert(WrapTextInColorCode('Loot', '7E01aBcD') == '|c7E01aBcDLoot|r')
        assert(WrapTextInColorCode('Ready', '|c7E01aBcD') == '|c|c7E01aBcDReady|r')
        assert(WrapTextInColorCode('Wait', '|cff998877') == '|c|cff998877Wait|r')
        assert(a:WrapTextInColorCode('Loot') == '|cffff7f00Loot|r')
        assert(b:WrapTextInColorCode('Ready') == '|cff0000ffReady|r')
        assert(a:WrapTextInColorCode(2750) == '|cffff7f002750|r')
        assert(WrapTextInColor(75, b) == '|cff0000ff75|r')
        assert(WrapTextInColorCode(0, 'ff112233') == '|cff1122330|r')
        assert(WrapTextInColorCode(12.5, 'ff998877') == '|cff99887712.5|r')
    "#,
    )
    .unwrap();
}

#[test]
fn original_summon_dialog_consumes_two_requests() {
    let env = full_ui();
    check_summon(&env, "Thrall", "Orgrimmar", true);
    check_summon(&env, "Jaina", "Boralus", false);
}

fn check_summon(env: &WowLuaEnv, name: &str, area: &str, accept: bool) {
    {
        let mut sim = env.state().borrow_mut();
        sim.summon_request.active = true;
        sim.summon_request.target_name = name.into();
        sim.summon_request.area_name = area.into();
        sim.summon_request.time_left_seconds = 30;
        sim.summon_request.response = None;
    }
    let callback = if accept { "OnAccept" } else { "OnCancel" };
    env.exec(&format!(
        r#"
        local info = StaticPopupDialogs.CONFIRM_SUMMON
        local text = info.GetExpirationText({{dialogInfo=info}}, nil, 30)
        assert(text:find('{name}', 1, true) and text:find('{area}', 1, true))
        info.{callback}()
        assert(not C_IncomingSummon.HasIncomingSummon('player'))
    "#
    ))
    .unwrap();
    assert_eq!(env.state().borrow().summon_request.response, Some(accept));
}

#[test]
fn original_edit_mode_dialog_validates_supplied_names() {
    let env = full_ui();
    env.exec(
        r#"
        local manager = EditModeManagerFrame
        local function validate(name)
            local dialog = {GetEditBoxText = function() return name end}
            return manager:ValidateLayoutNameFromDialog(dialog)
        end
        assert(validate('Raid Layout'))
        assert(validate('Dungeon Layout'))
        assert(not validate('Raid\nLayout'))
        assert(not validate('|cffff0000Raid|r'))
    "#,
    )
    .unwrap();
}

#[test]
fn original_pet_autocast_commands_change_only_eligible_spells() {
    let env = full_ui();
    seed_pet_autocast(&env);
    env.exec(PET_AUTOCAST_COMMANDS).unwrap();
}

fn seed_pet_autocast(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.pet_actions[0] = PetActionSlot {
        has_action: true,
        name: Some("Bite".into()),
        spell_id: Some(17253),
        auto_cast_allowed: true,
        ..PetActionSlot::default()
    };
    sim.pet_actions[1] = PetActionSlot {
        has_action: true,
        name: Some("Growl".into()),
        spell_id: Some(2649),
        ..PetActionSlot::default()
    };
    drop(sim);
    crate::common::named_spells::name_spell(env, 17253, "Bite");
    crate::common::named_spells::name_spell(env, 2649, "Growl");
}

const PET_AUTOCAST_COMMANDS: &str = r#"
local commands
for i = 1, 20 do
    local key, value = debug.getupvalue(SlashCommandUtil.CheckAddSecureSlashCommand, i)
    if not key then break end
    if key == 'addonTbl' then commands = value.SecureCmdList end
end
local on = assert(commands[SLASH_COMMAND.PET_AUTOCASTON])
local off = assert(commands[SLASH_COMMAND.PET_AUTOCASTOFF])
local toggle = assert(commands[SLASH_COMMAND.PET_AUTOCASTTOGGLE])
local function verify(spell, allowed, enabled)
    local a, e = C_Spell.GetSpellAutoCast(spell)
    assert(a == allowed and e == enabled)
end
verify(17253, true, false)
on('Bite'); verify(17253, true, true)
off('Bite'); verify(17253, true, false)
toggle('Bite'); verify(17253, true, true)
on('Growl'); verify(2649, false, false)
toggle('Growl'); verify(2649, false, false)
"#;
