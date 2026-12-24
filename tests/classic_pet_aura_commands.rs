//! The functions behind the pet, aura, duel and item slash commands of Mists, Era and Anniversary.
//! Wrath: `tests/wrath_macro_commands.rs`, through the original chat code.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common::{event_log, panel_fixtures::setup_env, with_timeout};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, EquippedItem, PetOrder};

const HEARTHSTONE: u32 = 6948;
const SKINNING_KNIFE: u32 = 7005;

const TYPE_CHAT_LINES: &str = r#"
    function typeLine(text)
        local errors = {}
        local previous = geterrorhandler()
        seterrorhandler(function(message) errors[#errors + 1] = tostring(message) end)
        local editBox = DEFAULT_CHAT_FRAME.editBox
        editBox:SetText(text)
        editBox:SendText()
        seterrorhandler(previous)
        assert(#errors == 0, errors[1])
    end
"#;

const COUNT_PET_BAR_UPDATES: &str = r#"
    updates = 0
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("PET_BAR_UPDATE")
    watcher:SetScript("OnEvent", function() updates = updates + 1 end)
"#;

fn env_with_pet() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    env
}

#[test]
fn pet_stances_and_orders_change_the_shared_pet_state() {
    let env = env_with_pet();
    env.exec(COUNT_PET_BAR_UPDATES).unwrap();
    // VERIFIED on Mists (clean room answer 113): `PetAggressiveMode` does nothing there. An
    // accepted call sends one event, also without a change.
    let (aggressive, updates) = if cfg!(feature = "client-mists") {
        (1, 3)
    } else {
        (2, 4)
    };
    for (call, reaction) in [
        ("PetDefensiveMode()", 1),
        ("PetAggressiveMode()", aggressive),
        ("PetPassiveMode()", 0),
        ("PetPassiveMode()", 0),
    ] {
        env.exec(call).unwrap();
        assert_eq!(env.state().borrow().pet.reaction, reaction, "{call}");
    }
    assert_eq!(env.eval::<i64>("return updates").unwrap(), updates);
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

/// The original `/petassist` of `Classic/SlashCommandsOverrides.lua:17-21`. INFERRED: only Mists
/// has the assist stance.
#[test]
fn petassist_line_sets_the_assist_stance_on_mists_only() {
    with_timeout(120, || {
        let env = setup_env();
        {
            let mut sim = env.state().borrow_mut();
            sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
            sim.pet.reaction = 0;
        }
        env.exec(TYPE_CHAT_LINES).unwrap();
        env.exec(r#"typeLine("/petassist")"#).unwrap();
        let expected = if cfg!(feature = "client-mists") { 3 } else { 0 };
        assert_eq!(env.state().borrow().pet.reaction, expected);
    });
}

/// The original `/petpassive`, `/petstay`, `/petfollow` and `/cancelaura` of
/// `Shared/SlashCommands.lua:397-407,666-689`.
#[test]
fn typed_pet_and_aura_lines_reach_the_models() {
    with_timeout(120, || {
        let env = setup_env();
        {
            let mut sim = env.state().borrow_mut();
            sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
            sim.pet.reaction = 1;
        }
        env.exec(TYPE_CHAT_LINES).unwrap();
        env.exec(r#"typeLine("/petpassive") typeLine("/petstay")"#)
            .unwrap();
        {
            let sim = env.state().borrow();
            assert_eq!(sim.pet.reaction, 0);
            assert!(matches!(sim.pet.order, Some(PetOrder::Stay)));
        }
        env.exec(
            r#"
            typeLine("/petfollow")
            A_Admin.ClearBuffs()
            A_Admin.AddBuff(139, "Renew", 135953, 15, 0)
            A_Admin.AddBuff(1459, "Arcane Intellect", 135932, 60, 0)
            typeLine("/cancelaura Renew")
            assert(not C_UnitAuras.GetPlayerAuraBySpellID(139))
            typeLine("/cancelaura 1459")
            assert(not C_UnitAuras.GetPlayerAuraBySpellID(1459))
            "#,
        )
        .unwrap();
        let sim = env.state().borrow();
        assert!(matches!(sim.pet.order, Some(PetOrder::Follow)));
    });
}

/// `CancelUnitBuff` and `CancelSpellByName` are refused for an addon in combat only.
#[test]
fn a_tainted_caller_cancels_no_aura_in_combat() {
    let env = env_with_pet();
    env.exec(
        r#"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(139, "Renew", 135953, 15, 0)
        function cancelAsAddon()
            debug.setstacktaint("AuraAddon")
            CancelUnitBuff("player", 1, "HELPFUL")
            CancelSpellByName("Renew")
            debug.setstacktaint(nil)
        end
        "#,
    )
    .unwrap();
    env.state().borrow_mut().player.in_combat = true;
    env.exec("cancelAsAddon() assert(C_UnitAuras.GetPlayerAuraBySpellID(139))")
        .unwrap();
    env.state().borrow_mut().player.in_combat = false;
    env.exec("cancelAsAddon() assert(not C_UnitAuras.GetPlayerAuraBySpellID(139))")
        .unwrap();
}

#[test]
fn spell_autocast_changes_the_named_pet_action() {
    let env = env_with_pet();
    env.exec(COUNT_PET_BAR_UPDATES).unwrap();
    env.exec(
        r#"
            A_Admin.SetPetActionSlot(4, "Growl", "icon", 2649)
            A_Admin.SetPetActionSlot(5, "Bite", "icon", 17253, true)
            updates = 0
            EnableSpellAutocast("Growl")
            local allowed, enabled = GetSpellAutocast("Growl")
            assert(allowed and enabled)
            ToggleSpellAutocast("Growl")
            assert(not select(2, GetSpellAutocast("Growl")))
            ToggleSpellAutocast("Growl")
            DisableSpellAutocast("Growl")
            assert(not select(2, GetSpellAutocast("Growl")))
            DisableSpellAutocast("Growl")
            assert(updates == 5, "each accepted call sends one event: " .. updates)
            EnableSpellAutocast("Growl", "No Such Rank")
            EnableSpellAutocast("Bite")
            assert(updates == 5, "a refused call sends no event: " .. updates)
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
            hyperlink: None,
            applied_transmog: None,
        };
        sim.player.equipped_items.insert(13, trinket);
        sim.container_actions.usable_items.insert(HEARTHSTONE);
    }
    event_log::install(&env);
    // INFERRED: the end of the duel is a later server message. An empty slot gives no error.
    env.exec(
        r##"
        local finished = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("DUEL_FINISHED")
        watcher:SetScript("OnEvent", function() finished = finished + 1 end)
        assert(select("#", CancelDuel()) == 0 and finished == 0)
        CancelDuel()
        assert(select("#", UseInventoryItem(13)) == 0 and select("#", UseInventoryItem(14)) == 0)
        "##,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "DUEL_FINISHED"), 1);
    let sim = env.state().borrow();
    assert!(sim.pending_duel.is_none());
    let requests = &sim.container_actions.equipped_use_requests;
    assert_eq!(requests.len(), 1);
    assert_eq!((requests[0].slot, requests[0].item_id), (13, HEARTHSTONE));
}

/// The original `/equip` and `/equipslot` of `Shared/SlashCommands.lua:415-440` give slot numbers
/// as text.
#[test]
fn typed_equip_lines_request_the_carried_item() {
    with_timeout(120, || {
        let env = setup_env();
        env.exec(TYPE_CHAT_LINES).unwrap();
        for line in [
            "/equip Skinning Knife",
            "/equip 0 3",
            "/equipslot 16 Skinning Knife",
        ] {
            carry_knife(&env);
            env.exec(&format!(r#"typeLine("{line}")"#)).unwrap();
            let sim = env.state().borrow();
            assert_eq!(
                sim.player.equipped_items[&16].item_id, SKINNING_KNIFE,
                "{line}"
            );
        }
        let sim = env.state().borrow();
        let requests: Vec<_> = sim
            .item_equip
            .requests
            .iter()
            .map(|request| (request.item_id, request.destination))
            .collect();
        assert_eq!(
            requests,
            [
                (SKINNING_KNIFE, None),
                (SKINNING_KNIFE, None),
                (SKINNING_KNIFE, Some(16)),
            ]
        );
    });
}

/// Put the knife back into its bag slot and empty the equipment.
fn carry_knife(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.bag_items.clear();
    sim.player.equipped_items.clear();
    let knife = BagItem {
        owned_identity: Some(91),
        item_id: SKINNING_KNIFE,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    };
    sim.bag_items.insert((0, 3), knife);
}

/// Clean room answer 119, item 4 (Mists).
#[test]
fn a_pet_keeps_its_name_after_a_refused_name() {
    let env = env_with_pet();
    env.state().borrow_mut().pet.can_rename = true;
    env.exec(
        r#"
        PetRename()
        PetRename("")
        PetRename("Thirteenchars")
        assert(PetCanBeRenamed(), "a refused name keeps the permission")
        PetRename("Twelve chars")
        assert(UnitName("pet") == "Twelve chars" and not PetCanBeRenamed())
        "#,
    )
    .unwrap();
}

/// `PetAbandon` does not test the capability that the menu reads.
#[test]
fn a_pet_is_not_abandoned_in_an_arena() {
    let env = env_with_pet();
    env.state().borrow_mut().pet.can_abandon = false;
    env.exec(
        r#"
        A_Admin.SetInstanceInfo("Nagrand Arena", "arena", 0, 10)
        PetAbandon()
        assert(UnitExists("pet"))
        A_Admin.SetInInstance(false)
        PetAbandon()
        assert(not UnitExists("pet"))
        "#,
    )
    .unwrap();
}
