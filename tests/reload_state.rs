//! State that does and does not survive `ReloadUI()`.
//!
//! See `docs/specs/reload-ui.md`.

use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, EquippedItem};

/// Each call of `spin` takes longer than the short limit (200 ms) and much less than the long
/// one (19000 ms).
const SLOW_ADDON: &str = r#"
local function spin()
    local from = debugprofilestop()
    while debugprofilestop() - from < 300 do end
end
spin()
SlowFileRan = true
SlowHandlers = {}
local frame = CreateFrame("Frame")
frame:RegisterEvent("PLAYER_ENTERING_WORLD")
frame:RegisterEvent("PLAYER_REGEN_ENABLED")
frame:SetScript("OnEvent", function(_, event)
    spin()
    SlowHandlers[event] = true
end)
"#;

fn request_reload(env: &WowLuaEnv) {
    env.exec("ReloadUI()").expect("request the reload");
}

#[test]
fn a_reload_uses_the_load_phase_script_limit() {
    let addon = tempfile::tempdir().expect("temporary addon directory");
    let toc = addon.path().join("SlowReload.toc");
    std::fs::write(addon.path().join("main.lua"), SLOW_ADDON).expect("write Lua file");
    std::fs::write(&toc, "## AllowLoad: 1\nmain.lua\n").expect("write TOC");
    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_reload_loader(move |env, _| {
        load_addon(&env.loader_env(), &toc)
            .map(|_| ())
            .map_err(|error| wow_ui_sim::Error::Other(error.to_string()))
    });
    // The session is in the world, so the short limit applies.
    env.fire_event("PLAYER_ENTERING_WORLD")
        .expect("first world entry");

    request_reload(&env);
    assert!(env.service_headless_reload(&mut None).expect("reload"));

    let file_ran: bool = env.eval("return SlowFileRan == true").unwrap();
    assert!(file_ran, "addon files load under the long limit");
    let entered: bool = env
        .eval("return SlowHandlers.PLAYER_ENTERING_WORLD == true")
        .unwrap();
    // Mists, Era, Anniversary and Wrath keep the short limit for this event.
    assert_eq!(entered, ACTIVE.shares_retail_12_api());

    env.fire_event("PLAYER_REGEN_ENABLED")
        .expect("a later event");
    let later: bool = env
        .eval("return SlowHandlers.PLAYER_REGEN_ENABLED == true")
        .unwrap();
    assert!(!later, "the short limit applies after world entry");
}

fn reload(env: &mut WowLuaEnv) {
    request_reload(env);
    assert!(env.service_reload(&mut None).expect("reload"));
}

/// A Hearthstone in the backpack and a main-hand weapon.
fn env_with_items() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.insert(
            (0, 5),
            BagItem {
                item_id: 6948,
                stack_count: 1,
                hyperlink: None,
                durability: None,
                applied_transmog: None,
                owned_identity: None,
            },
        );
        sim.player
            .equipped_items
            .insert(16, EquippedItem::new(19019));
    }
    env
}

#[test]
fn a_reload_returns_a_held_item_to_its_slot() {
    for pickup in [
        "C_Container.PickupContainerItem(0, 5)",
        "PickupInventoryItem(16)",
    ] {
        let mut env = env_with_items();
        env.exec(pickup).expect("pick up");
        env.exec("assert(CursorHasItem())").expect("item held");

        reload(&mut env);

        env.exec("assert(not CursorHasItem() and GetCursorInfo() == nil)")
            .expect("empty cursor");
        let sim = env.state().borrow();
        assert_eq!(sim.bag_items[&(0, 5)].item_id, 6948, "{pickup}");
        assert_eq!(sim.player.equipped_items[&16].item_id, 19019, "{pickup}");
    }
}

#[test]
fn a_reload_drops_a_held_spell_or_macro_and_returns_held_money() {
    for pickup in [
        "local pickup = (C_Spell and C_Spell.PickupSpell) or PickupSpell; pickup(853)",
        "PickupMacro(CreateMacro('Greet', 1, '/wave'))",
        "PickupPlayerMoney(10)",
    ] {
        let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
        env.state().borrow_mut().player.money = 100;
        env.exec(pickup).expect("pick up");
        env.exec("assert(GetCursorInfo() ~= nil)").expect("held");

        reload(&mut env);

        env.exec("assert(GetCursorInfo() == nil)")
            .expect("empty cursor");
        assert_eq!(env.state().borrow().player.money, 100, "{pickup}");
    }
}

/// An account conversion holds the item on the cursor while it stays in its slot, locked.
#[cfg(feature = "client-retail")]
#[test]
fn a_reload_unlocks_a_held_item_that_stayed_in_its_slot() {
    use wow_ui_sim::c_api::item_spell::item_equip::OwnedItemEquipInputs;

    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.bag_items.insert(
            (0, 1),
            BagItem {
                item_id: 7005,
                stack_count: 1,
                hyperlink: None,
                durability: None,
                applied_transmog: None,
                owned_identity: Some(42),
            },
        );
        let inputs = OwnedItemEquipInputs {
            account_conversion: true,
            ..Default::default()
        };
        sim.item_equip.inputs.insert(42, inputs);
    }
    env.exec(
        r#"
        C_Item.EquipItemByName(7005)
        assert(CursorHasItem() and C_Container.GetContainerItemInfo(0, 1).isLocked)
        "#,
    )
    .expect("held and locked");

    reload(&mut env);

    env.exec(
        r#"
        assert(not CursorHasItem())
        assert(not C_Container.GetContainerItemInfo(0, 1).isLocked)
        "#,
    )
    .expect("unlocked");
}

#[test]
fn a_reload_loads_the_saved_bindings_and_drops_unsaved_changes() {
    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(
        r#"
        SetBinding('F9', 'SPELL Fireball')
        SetBinding('F10', 'SPELL Frostbolt')
        SaveBindings(1)
        SetBinding('F9', 'SPELL Polymorph')
        SetBinding('F10')
        SetBinding('F11', 'SPELL Blink')
        "#,
    )
    .expect("save two keys, then change them");

    reload(&mut env);

    env.exec(
        r#"
        assert(GetBindingAction('F9') == 'SPELL Fireball')
        assert(GetBindingAction('F10') == 'SPELL Frostbolt')
        assert(GetBindingAction('F11') == '')
        "#,
    )
    .expect("the saved set is back");
}

/// Wrath 3.3.5a has a set for each character; while it exists it is the current set.
#[cfg(feature = "client-wrath")]
#[test]
fn a_reload_loads_the_saved_bindings_of_the_character() {
    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(
        r#"
        SetBinding('F9', 'SPELL Fireball')
        SaveBindings(2)
        SetBinding('F9', 'SPELL Polymorph')
        "#,
    )
    .expect("save the character set, then change it");

    reload(&mut env);

    env.exec("assert(GetCurrentBindingSet() == 2 and GetBindingAction('F9') == 'SPELL Fireball')")
        .expect("the character set is back");
}

/// The new UI listens for the frame; the tracked target is not set again.
#[cfg(feature = "client-retail")]
#[test]
fn a_reload_creates_the_navigation_frame_again_at_a_valid_position() {
    let cases = [
        (
            "InRange",
            10,
            "C_SuperTrack.SetSuperTrackedContent(2, 80002)",
            1,
        ),
        (
            "Occluded",
            0,
            "C_SuperTrack.SetSuperTrackedContent(2, 80002)",
            0,
        ),
        ("InRange", 10, "", 0),
    ];
    for (target_state, screen_x, tracking, created) in cases {
        let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
        env.set_reload_loader(|env, _| {
            env.exec(
                r#"
                CreatedFrames = {}
                local frame = CreateFrame("Frame")
                frame:RegisterEvent("NAVIGATION_FRAME_CREATED")
                frame:SetScript("OnEvent", function(_, _, navigationFrame)
                    table.insert(CreatedFrames, navigationFrame)
                end)
                "#,
            )
        });
        env.exec(&format!(
            "{tracking}
            A_Admin.SetNavigationTarget({{state=Enum.NavigationState.{target_state},
                distance=125, clamped=false, screenX={screen_x}, screenY=0}})"
        ))
        .expect("supply the target");

        reload(&mut env);
        env.fire_on_update(0.016).expect("navigation update");
        env.fire_on_update(0.016).expect("second navigation update");

        env.exec(&format!(
            "assert(#CreatedFrames == {created}, #CreatedFrames)
            assert(CreatedFrames[1] == C_Navigation.GetFrame())
            assert((C_Navigation.GetFrame() ~= nil) == ({created} == 1))"
        ))
        .expect("frame event after the reload");
    }
}
