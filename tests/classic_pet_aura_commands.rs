//! The functions behind the pet, aura, duel and item slash commands of Mists, Era and Anniversary.
//! Wrath: `tests/wrath_macro_commands.rs`, through the original chat code.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common::{panel_fixtures::setup_env, with_timeout};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{EquippedItem, PetOrder};

const HEARTHSTONE: u32 = 6948;

fn env_with_pet() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    env
}

#[test]
fn pet_stances_and_orders_change_the_shared_pet_state() {
    let env = env_with_pet();
    for (call, reaction) in [
        ("PetAggressiveMode()", 2),
        ("PetDefensiveMode()", 1),
        ("PetPassiveMode()", 0),
    ] {
        env.exec(call).unwrap();
        assert_eq!(env.state().borrow().pet.reaction, reaction, "{call}");
    }
    env.exec("PetFollow()").unwrap();
    assert!(matches!(
        env.state().borrow().pet.order,
        Some(PetOrder::Follow)
    ));
    env.exec("PetWait()").unwrap();
    assert!(matches!(
        env.state().borrow().pet.order,
        Some(PetOrder::Stay)
    ));
}

#[test]
fn assist_stance_move_order_and_dismissal_reach_the_shared_pet_state() {
    let env = env_with_pet();
    env.exec("PetDefensiveAssistMode() PetMoveTo()").unwrap();
    assert_eq!(env.state().borrow().pet.reaction, 4);
    assert!(env.state().borrow().pet.move_to_pending);
    let assist: bool = env.eval("return IsPetAssistAvailable()").unwrap();
    assert_eq!(assist, cfg!(feature = "client-mists"));

    env.state().borrow_mut().pet.dismissal_restricted = true;
    env.exec("assert(not PetCanBeDismissed() and not PetCanBeAbandoned()) PetDismiss()")
        .unwrap();
    assert!(!env.state().borrow().pet.dismiss_requested);
    env.state().borrow_mut().pet.dismissal_restricted = false;
    env.exec("assert(PetCanBeDismissed()) PetDismiss()")
        .unwrap();
    assert!(env.state().borrow().pet.dismiss_requested);
}

/// The condition is the one of `UnitPopupSharedButtonMixins.lua:1070`.
#[test]
fn a_pet_needs_both_capabilities_for_a_new_name() {
    let env = env_with_pet();
    for (can_abandon, can_rename) in [(false, false), (true, false), (false, true), (true, true)] {
        {
            let mut sim = env.state().borrow_mut();
            sim.pet.can_abandon = can_abandon;
            sim.pet.can_rename = can_rename;
        }
        let shown: bool = env
            .eval("return PetCanBeAbandoned() and PetCanBeRenamed()")
            .unwrap();
        assert_eq!(shown, can_abandon && can_rename);
    }
    env.state().borrow_mut().pet.icon = None;
    env.exec("assert(PetCanBeRenamed() == false)").unwrap();
}

/// `PetFrame` stays hidden, because `PetUsesPetFrame` has no model; its name text updates.
#[test]
fn the_original_dialogs_rename_and_abandon_the_pet() {
    with_timeout(120, || {
        let env = setup_env();
        {
            let mut sim = env.state().borrow_mut();
            sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
            sim.pet.can_abandon = true;
            sim.pet.can_rename = true;
        }
        env.exec(
            r#"
            local menu = { unit = "pet" }
            local function confirm(which)
                assert(StaticPopup_FindVisible(which), which):GetButton1():Click()
            end
            A_Admin.SetPetActionSlot(1, "Growl", "icon", 2649)
            assert(UnitPopupPetRenameButtonMixin:CanShow(menu))
            UnitPopupPetRenameButtonMixin:OnClick(menu)
            StaticPopup_FindVisible("RENAME_PET"):GetEditBox():SetText("Rex")
            confirm("RENAME_PET")
            confirm("PETRENAMECONFIRM")
            assert(UnitName("pet") == "Rex" and PetName:GetText() == "Rex", PetName:GetText())
            assert(UnitName("player") ~= "Rex")
            assert(not UnitPopupPetRenameButtonMixin:CanShow(menu))

            assert(UnitPopupPetAbandonButtonMixin:CanShow(menu))
            UnitPopupPetAbandonButtonMixin:OnClick(menu)
            confirm("ABANDON_PET")
            assert(not UnitExists("pet") and not UnitIsVisible("pet"))
            assert(not UnitPopupPetAbandonButtonMixin:CanShow(menu))
            "#,
        )
        .unwrap();
    });
}

#[test]
fn spell_autocast_changes_the_named_pet_action() {
    env_with_pet()
        .exec(
            r#"
            A_Admin.SetPetActionSlot(4, "Growl", "icon", 2649)
            EnableSpellAutocast("Growl")
            local allowed, enabled = GetSpellAutocast("Growl")
            assert(allowed and enabled)
            ToggleSpellAutocast("Growl")
            assert(not select(2, GetSpellAutocast("Growl")))
            ToggleSpellAutocast("Growl")
            DisableSpellAutocast("Growl")
            assert(not select(2, GetSpellAutocast("Growl")))
            "#,
        )
        .unwrap();
}

#[test]
fn auras_are_cancelled_by_index_name_and_id() {
    env_with_pet()
        .exec(
            r#"
            A_Admin.ClearBuffs()
            A_Admin.AddBuff(1459, "Arcane Intellect", 135932, 60, 0)
            A_Admin.AddBuff(1243, "Power Word: Fortitude", 135987, 120, 0)
            A_Admin.AddBuff(139, "Renew", 135953, 15, 0)
            CancelUnitBuff("player", 2, "HELPFUL")
            assert(not C_UnitAuras.GetPlayerAuraBySpellID(1243))
            CancelSpellByName("Renew")
            assert(not C_UnitAuras.GetPlayerAuraBySpellID(139))
            assert(C_UnitAuras.GetPlayerAuraBySpellID(1459))
            C_Spell.CancelSpellByID(1459)
            assert(not C_UnitAuras.GetPlayerAuraBySpellID(1459))
            "#,
        )
        .unwrap();
}

#[test]
fn a_duel_request_and_an_equipped_item_reach_their_models() {
    let env = env_with_pet();
    {
        let mut sim = env.state().borrow_mut();
        sim.pending_duel = Some("Rival".into());
        let trinket = EquippedItem {
            owned_identity: Some(82),
            item_id: HEARTHSTONE,
            enchant_id: 0,
            gem_ids: [0; 3],
            applied_transmog: None,
        };
        sim.player.equipped_items.insert(13, trinket);
        sim.container_actions.usable_items.insert(HEARTHSTONE);
    }
    env.exec("CancelDuel() UseInventoryItem(13)").unwrap();
    let sim = env.state().borrow();
    assert!(sim.pending_duel.is_none());
    let requests = &sim.container_actions.equipped_use_requests;
    assert_eq!(requests.len(), 1);
    assert_eq!((requests[0].slot, requests[0].item_id), (13, HEARTHSTONE));
}
