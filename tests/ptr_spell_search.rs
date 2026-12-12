//! PTR 70493 `C_Spell.IsRangedAutoAttackSpell` through the original
//! `SpellSearchUtil.GetActionbarStatusForSpellBookItemInfo` consumer.
//!
//! VERIFIED: PTR `SpellDocumentation.lua:838` declares the query with a
//! `bool` return; `client-ptr` enables the `retail-12-1-5` epoch. The
//! consumer at `Blizzard_SpellSearchUtil.lua:82` calls it for every
//! non-passive, non-off-spec `Spell` item and exempts only the shared
//! ranged ID from the action-bar status lookup.
//! INFERRED: PTR reuses Retail's shared ID and passive mask.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const CONSUMER_LUA: &str = r#"
assert(type(C_Spell.IsRangedAutoAttackSpell) == "function",
    'IsRangedAutoAttackSpell must be published on PTR')
assert(type(SpellSearchUtil.GetActionbarStatusForSpellBookItemInfo) == "function",
    'original SpellSearchUtil consumer must be loaded')
local source = debug.getinfo(SpellSearchUtil.GetActionbarStatusForSpellBookItemInfo, "S")
    .source:gsub("\\", "/")
assert(source:find("Blizzard_SpellSearch/Blizzard_SpellSearchUtil.lua", 1, true),
    'consumer must be the original PTR file, got ' .. source)
local statuses = ActionButtonUtil.ActionBarActionStatus
assert(statuses and statuses.NotMissing ~= nil and statuses.MissingFromAllBars ~= nil,
    'ActionButtonUtil statuses must be loaded')
local function status(spellID)
    return SpellSearchUtil.GetActionbarStatusForSpellBookItemInfo({
        itemType = Enum.SpellBookItemType.Spell,
        isPassive = false,
        isOffSpec = false,
        spellID = spellID,
        actionID = spellID,
    })
end
local function check(rangedID, otherID)
    assert(status(rangedID) == statuses.NotMissing,
        'supplied ranged ID must be exempt, got ' .. tostring(status(rangedID)))
    assert(status(otherID) == statuses.MissingFromAllBars,
        'other off-bar ID must be missing, got ' .. tostring(status(otherID)))
    assert(C_Spell.IsRangedAutoAttackSpell(rangedID) == true)
    assert(C_Spell.IsRangedAutoAttackSpell(otherID) == false)
end
__checkRanged = check
check(31337, 31338)
"#;

fn setup() -> WowLuaEnv {
    assert_eq!(ACTIVE, ClientProfile::Ptr);
    let env = WowLuaEnv::new().expect("create PTR Lua environment");
    {
        let ui = crate::common::blizzard_addon_harness::blizzard_ui_dir();
        env.state().borrow_mut().addon_base_paths = vec![ui];
    }
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    {
        let mut state = env.state().borrow_mut();
        state.set_input_interface_style(
            wow_ui_sim::c_api::c_input_interface_style::InputInterfaceStyle::Mkb,
        );
        state.action_bars.clear();
        state.ranged_auto_attack_spell_id = 31_337;
    }
    env
}

#[test]
fn ptr_spell_search_exempts_only_supplied_ranged_id_and_inverts() {
    let env = setup();
    env.exec(CONSUMER_LUA)
        .expect("supplied ranged ID exempt, other off-bar ID missing");
    env.state().borrow_mut().ranged_auto_attack_spell_id = 31_338;
    env.exec("__checkRanged(31338, 31337)")
        .expect("changing the shared ID inverts both");
    env.state().borrow_mut().ranged_auto_attack_spell_id = 0;
    env.exec("assert(C_Spell.IsRangedAutoAttackSpell(0) == true)")
        .expect("identifier zero matches the initial shared value");
    env.exec("assert(C_Spell.IsRangedAutoAttackSpell(31337) == false)")
        .expect("non-shared ID is not ranged at the initial value");
}

#[test]
fn ptr_action_bar_status_exempts_passive_spells() {
    let env = setup();
    for (mask, expected) in [(64, "NotMissing"), (32, "MissingFromAllBars")] {
        env.state()
            .borrow_mut()
            .spell_passive_attribute_masks
            .insert(35395, mask);
        env.exec(&format!(
            r#"
            local status = SpellSearchUtil.GetActionbarStatusForSpell(35395)
            assert(status == ActionButtonUtil.ActionBarActionStatus.{expected}, tostring(status))
        "#
        ))
        .unwrap();
    }
}
