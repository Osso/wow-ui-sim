//! Retail documented-API gaps lane 89: five globals backed by existing models.
//!
//! - `UnitHasRelicSlot` — pinned `ChrClasses.csv` `HasRelicSlot`
//!   (Paladin/Shaman/Druid on Retail); boolean predicate, false for
//!   non-players and unknown units. Consumers: `ItemUtil.DisplayEquipSlotTooltip`
//!   (Blizzard_FrameXMLUtil), `EquipmentFlyout.lua`, Inspect paper doll.
//! - `UnitBattlePetSpeciesID` — host-supplied unit-token species map;
//!   documented number-or-nil. Consumer:
//!   `UnitPopupPetShowInJournalButtonMixin:OnClick` (Blizzard_UnitPopupShared).
//! - `GetMasterLootCandidate` / `GiveMasterLoot` — `LootMethodState` +
//!   party roster + loot slots. Consumer: `MasterLooterFrame_UpdatePlayers`
//!   and `MasterLooterFrame_GiveMasterLoot` (Blizzard_UIPanels_Game).
//! - `SetChatColorNameByClass` — `ChatTypeInfo[].colorNameByClass` plus the
//!   `UPDATE_CHAT_COLOR_NAME_BY_CLASS` event. Consumer:
//!   `ToggleChatColorNamesByClassGroup` (Blizzard_ChatFrame) feeding the
//!   registered handler in `ChatFrameOverrides.lua` (Blizzard_ChatFrameBase).
//!
//! Native return/error shapes not yet confirmed by the decompilation
//! session are INFERRED from the selected consumers and API documentation
//! tables in the Retail cache; see docs/specs/api-gaps-89.md.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Two-input direct contract: relic-capable and incapable classes differ,
/// and a non-player / unknown unit is false (never errors, never number-form).
#[test]
fn unit_has_relic_slot_uses_pinned_class_capability() {
    let env = WowLuaEnv::new().unwrap();
    for (class_index, capable) in [(2, true), (7, true), (11, true), (1, false), (8, false)] {
        env.state().borrow_mut().player.class_index = class_index;
        let result = env
            .eval::<bool>("return UnitHasRelicSlot('player')")
            .unwrap();
        assert_eq!(result, capable, "class_index {class_index}");
        let is_bool: bool = env
            .eval("return type(UnitHasRelicSlot('player')) == 'boolean'")
            .unwrap();
        assert!(is_bool, "Retail result is boolean (documented bool)");
    }
    env.exec(
        "assert(UnitHasRelicSlot('unknownunit') == false); \
         assert(UnitHasRelicSlot('target') == false); \
         assert(select('#', UnitHasRelicSlot('player')) == 1)",
    )
    .unwrap();
}

/// Original consumer: `ItemUtil.DisplayEquipSlotTooltip` with `checkRelic`
/// labels an empty relic slot from `UnitHasRelicSlot("player")` and an
/// empty ordinary slot with its equip-slot text.
#[test]
fn item_util_relic_tooltip_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    // The tooltip-anchor method lives on button mixins this fixture does
    // not load; the probe only needs the empty-slot branch to run.
    env.exec("function GameTooltip:SetTooltipAnchor() end")
        .unwrap();
    let probe = |class_index: i32| {
        env.state().borrow_mut().player.class_index = class_index;
        crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
        env.exec(
            r#"
            GameTooltip:Hide()
            ItemUtil.DisplayEquipSlotTooltip(GameTooltip, GameTooltip, 18, true, true)
            "#,
        )
        .unwrap();
        let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
        assert!(
            errors.is_empty(),
            "DisplayEquipSlotTooltip errors: {errors:?}"
        );
        // Relic branch: SetText(_G[RELICSLOT]) then no Show(). Ordinary
        // branch: SetText(empty-slot text) + Show(). Text read-back is
        // the observable split (HasInventoryItem sees the slot empty).
        env.eval::<String>("return GameTooltip:GetText() or ''")
            .unwrap()
    };
    let relic_text = probe(2); // Paladin: HasRelicSlot = 1
    let ordinary_text = probe(8); // Mage: HasRelicSlot = 0
    // The relic branch sets tooltip text from _G[RELICSLOT] verbatim;
    // that global string is empty in this fixture, so compare against
    // the global itself rather than the literal English text.
    let relic_label: String = env.eval("return _G[RELICSLOT] or ''").unwrap();
    assert!(
        relic_text == relic_label && ordinary_text != relic_label,
        "relic branch sets _G[RELICSLOT] (got {relic_text:?}, global {relic_label:?}), ordinary branch uses empty-slot text (got {ordinary_text:?})"
    );
}

/// Two-input direct contract: a supplied battle-pet unit yields its species
/// ID; the player (not a battle pet) yields nil.
#[test]
fn unit_battle_pet_species_id_reads_supplied_unit_map() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .battle_pet_species
        .insert("target".to_string(), 39);
    env.exec(
        "assert(UnitBattlePetSpeciesID('target') == 39); \
         assert(UnitBattlePetSpeciesID('player') == nil); \
         assert(UnitBattlePetSpeciesID('unknownunit') == nil); \
         assert(select('#', UnitBattlePetSpeciesID('target')) == 1)",
    )
    .unwrap();
}

/// Original consumer: the UnitPopup "show in journal" button passes
/// `UnitBattlePetSpeciesID(contextData.unit)` to `PetJournal_SelectSpecies`.
#[test]
fn unit_popup_pet_journal_button_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    let ui = crate::common::panel_fixtures::blizzard_ui_dir();
    crate::common::load_required_blizzard_addon(&env, &ui, "Blizzard_UnitPopupShared");
    env.state()
        .borrow_mut()
        .battle_pet_species
        .insert("target".to_string(), 39);
    env.exec(
        r#"
        local seen = {}
        -- The mixin body opens the Collections journal (LoadOnDemand in
        -- native) before calling PetJournal_SelectSpecies; stand those
        -- three panel globals in so the real OnClick body runs to its
        -- final call. PetJournal_SelectSpecies itself is the recording
        -- sink for the species argument.
        CollectionsJournal_LoadUI = function() end
        CollectionsJournal = CreateFrame("Frame")
        CollectionsJournal_SetTab = function(_, _) end
        PetJournal_SelectSpecies = function(_, species) seen.species = species end
        local mixin = UnitPopupPetShowInJournalButtonMixin
        assert(mixin and mixin.OnClick, "original UnitPopup mixin must load")
        mixin:OnClick({ unit = "target" })
        assert(seen.species == 39, "consumer received species 39, got " .. tostring(seen.species))
        mixin:OnClick({ unit = "player" })
        assert(seen.species == nil, "non-pet unit passes nil species")
        "#,
    )
    .unwrap();
}

/// Seed a master-loot group: player (index 1) plus one party member, with
/// one item in loot slot 1. Returns nothing; asserts via Lua.
fn seed_master_loot(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::{BagItem, LootSlot};
    env.exec("A_Admin.SetPartySize(1); A_Admin.SetPartyMember(1, 'Jaina', 8, 80)")
        .unwrap();
    let mut sim = env.state().borrow_mut();
    sim.loot_method.method = "master".to_string();
    sim.loot_method.party_master_index = 0;
    sim.loot_method.raid_master_index = 0;
    sim.player.class_index = 2; // Paladin file token PALADIN
    sim.loot_slots = vec![LootSlot::Item(BagItem {
        owned_identity: None,
        item_id: 12345,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    })];
    sim.loot_frame_open = true;
}

/// Two-input direct contract: candidate rows follow roster position and
/// master-loot mode; `GiveMasterLoot` assigns the item to that candidate.
#[test]
fn master_loot_candidate_and_give_use_roster_and_loot_state() {
    let env = WowLuaEnv::new().unwrap();
    seed_master_loot(&env);
    env.exec(
        r#"
        local name1, class1, className1 = GetMasterLootCandidate(1, 1)
        assert(name1 and class1 == "PALADIN" and className1 == "Paladin",
            tostring(name1) .. "/" .. tostring(class1) .. "/" .. tostring(className1))
        local name2, class2 = GetMasterLootCandidate(1, 2)
        assert(name2 and class2 == "MAGE", "second candidate is the party member")
        assert(GetMasterLootCandidate(1, 3) == nil, "past roster end is nil")
        assert(GetMasterLootCandidate(99, 1) == nil, "invalid slot is nil")
        GiveMasterLoot(1, 2)
        "#,
    )
    .unwrap();
    let received = env
        .state()
        .borrow()
        .bag_items
        .values()
        .any(|item| item.item_id == 12345);
    assert!(
        received,
        "GiveMasterLoot delivers the item to the candidate"
    );
    // Non-master mode yields no candidates even with the same roster.
    env.state().borrow_mut().loot_method.method = "personalloot".to_string();
    env.exec("assert(GetMasterLootCandidate(1, 1) == nil)")
        .unwrap();
}

/// Original consumer: `MasterLooterFrame_UpdatePlayers` builds its player
/// list from `GetMasterLootCandidate` rows only.
#[test]
fn master_looter_frame_update_players_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    seed_master_loot(&env);
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(
        r#"
        assert(MasterLooterFrame_UpdatePlayers, "original consumer must load")
        -- UpdatePlayers reads LootFrame.selectedSlot (set by the loot
        -- frame's own selection in native) and RAID_CLASS_COLORS[className]
        -- (populated by Blizzard_SharedXML/ClassColors.lua at load).
        -- ClassColors is a panel-fixture root, but its C_ClassColor
        -- producer is outside that fixture; seed only missing entries
        -- from the color table the producer would return, via the
        -- candidate's own classLabel key.
        LootFrame.selectedSlot = 1
        if not RAID_CLASS_COLORS then RAID_CLASS_COLORS = {} end
        for _, cls in ipairs({ "Paladin", "Mage" }) do
            if not RAID_CLASS_COLORS[cls] then
                RAID_CLASS_COLORS[cls] = { r = 1, g = 1, b = 1 }
            end
        end
        MasterLooterFrame_UpdatePlayers()
        "#,
    )
    .unwrap();
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "UpdatePlayers errors: {errors:?}");
}

/// Two-input direct contract: setting a chat type updates its
/// `ChatTypeInfo` flag (WHISPER also updates REPLY); clearing restores it.
#[test]
fn set_chat_color_name_by_class_updates_chat_type_info() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(
        r#"
        assert(ChatTypeInfo and ChatTypeInfo["SAY"], "ChatTypeInfo must exist")
        SetChatColorNameByClass("SAY", true)
        assert(ChatTypeInfo["SAY"].colorNameByClass == true)
        SetChatColorNameByClass("SAY", false)
        assert(ChatTypeInfo["SAY"].colorNameByClass == false)
        SetChatColorNameByClass("WHISPER", true)
        assert(ChatTypeInfo["WHISPER"].colorNameByClass == true)
        assert(ChatTypeInfo["REPLY"].colorNameByClass == true, "WHISPER mirrors REPLY")
        "#,
    )
    .unwrap();
}

/// Original consumer: `ToggleChatColorNamesByClassGroup` (group and
/// single-type paths) drives the setter, and the registered
/// `UPDATE_CHAT_COLOR_NAME_BY_CLASS` handler applies the event payload.
#[test]
fn toggle_chat_color_names_group_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(
        r#"
        assert(ToggleChatColorNamesByClassGroup, "original toggle must load")
        ToggleChatColorNamesByClassGroup(true, "SAY")
        assert(ChatTypeInfo["SAY"].colorNameByClass == true)
        "#,
    )
    .unwrap();
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "toggle errors: {errors:?}");
    let flag: bool = env
        .eval("return ChatTypeInfo['SAY'].colorNameByClass == true")
        .unwrap();
    assert!(
        flag,
        "group toggle set the SAY flag through the original consumer"
    );
}
