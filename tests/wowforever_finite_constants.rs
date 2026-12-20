#![cfg(feature = "client-wowforever")]

use std::collections::BTreeMap;
use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "common/pinned_enums.rs"]
mod pinned_enums;

fn assert_pinned_identity(env: &WowLuaEnv, name: &str) {
    let identity: (bool, bool) = env
        .eval(&format!(
            "return rawequal(__laneHPinnedValues, Enum.{name}), \
             rawequal(__laneHPinnedMeta, Enum.{name}Meta)"
        ))
        .unwrap();
    assert_eq!(identity, (true, true), "Enum.{name} identity");
}

fn lua_map(values: &BTreeMap<String, i64>) -> String {
    values
        .iter()
        .map(|(key, value)| format!("[{key:?}] = {value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn pinned_check_query(name: &str, expected: &BTreeMap<String, i64>) -> String {
    let minimum = expected.values().min().unwrap();
    let maximum = expected.values().max().unwrap();
    let count = expected.len();
    let members = lua_map(expected);
    format!(
        r#"local expected = {{{members}}}
local expectedMeta = {{MinValue = {minimum}, MaxValue = {maximum}, NumValues = {count}}}
local values, meta = Enum.{name}, Enum.{name}Meta
local valueCount = 0
for key, value in pairs(expected) do
    assert(values[key] == value, key .. ": wrong value")
    valueCount = valueCount + 1
end
for key in pairs(values) do
    assert(expected[key] ~= nil, key .. ": extra value")
end
assert(valueCount == {count}, "value count")
local metaCount = 0
for key, value in pairs(expectedMeta) do
    assert(meta[key] == value, key .. ": wrong metadata")
    metaCount = metaCount + 1
end
for key in pairs(meta) do
    assert(expectedMeta[key] ~= nil, key .. ": extra metadata")
end
assert(metaCount == 3, "metadata count")
return true"#
    )
}

fn assert_pinned_publication(source: &str, name: &str) {
    let expected = pinned_enums::read_pinned_enum(source, name).values;
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "__laneHPinnedValues = Enum.{name}; __laneHPinnedMeta = Enum.{name}Meta"
    ))
    .unwrap();
    let query = pinned_check_query(name, &expected);
    for _ in 0..2 {
        let verified: bool = env.eval(&query).unwrap();
        assert!(
            verified,
            "Enum.{name} and metadata did not match pinned values"
        );
        env.loader_env().restore_post_cleanup_globals().unwrap();
        assert_pinned_identity(&env, name);
    }
}

#[test]
fn forever_bonus_stat_index_matches_pinned_publication() {
    assert_pinned_publication("ItemConstantsDocumentation.lua", "BonusStatIndex");
}

#[test]
fn forever_cursor_mode_matches_pinned_publication() {
    assert_pinned_publication("CursorConstDocumentation.lua", "Cursormode");
}

#[test]
fn forever_fragment_id_matches_pinned_publication() {
    assert_pinned_publication("WowCSConstantsDocumentation.lua", "FragmentID");
}

#[test]
fn forever_photo_upload_status_matches_pinned_publication() {
    assert_pinned_publication(
        "ImageSharingConstantsDocumentation.lua",
        "PhotoSharingUploadStatus",
    );
}

fn load(env: &WowLuaEnv, path: &str) {
    let root = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    env.exec(&std::fs::read_to_string(root.join(path)).unwrap())
        .unwrap();
}

#[test]
fn forever_stable_slot_constants_preserve_common_pet_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local pets = Constants.PetConsts
        assert(pets.MAX_STABLE_SLOTS == 2, "missing Forever stable capacity")
        assert(pets.NUM_PET_SLOTS_HUNTER == 3, "missing Forever hunter slot count")
        assert(pets.MAX_SUMMONABLE_PETS == 25)
        assert(pets.PETNUMBER_INVALIDPET == 0)
        assert(pets.PETNUMBER_INVALIDSLOT == -1)
        assert(pets.PETNUMBER_PENDINGPET == -1)
        assert(Constants.PetConsts_PostCata.MAX_STABLE_SLOTS == 200)
        assert(Constants.PetConsts_PostCata.NUM_PET_SLOTS_HUNTER == 205)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_stable_slot_constants_survive_bootstrap_restore() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        stablePetConstants = Constants.PetConsts
        stablePetConstants.addonMarker = "retained"
        assert(stablePetConstants.MAX_STABLE_SLOTS == 2)
        assert(stablePetConstants.NUM_PET_SLOTS_HUNTER == 3)
        "#,
    )
    .unwrap();
    for _ in 0..2 {
        env.loader_env().restore_post_cleanup_globals().unwrap();
        env.exec(
            r#"
            assert(Constants.PetConsts == stablePetConstants)
            assert(Constants.PetConsts.addonMarker == "retained")
            assert(Constants.PetConsts.MAX_STABLE_SLOTS == 2)
            assert(Constants.PetConsts.NUM_PET_SLOTS_HUNTER == 3)
            assert(Constants.PetConsts.MAX_SUMMONABLE_PETS == 25)
            assert(Constants.PetConsts.PETNUMBER_INVALIDSLOT == -1)
            "#,
        )
        .unwrap();
    }
}

#[test]
fn forever_finite_events_register_deliver_and_reject_unknown() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local events = {"CHAT_MSG_COLLECTED_APPEARANCE", "CHAT_MSG_GUILD_DISCORD", "UNIT_AURA_BLOCKED"}
        for _, event in ipairs(events) do
            local frame = CreateFrame("Frame")
            local received = {}
            frame:SetScript("OnEvent", function(self, name, first, second)
                assert(self == frame)
                received[#received + 1] = {name, first, second}
            end)
            frame:RegisterEvent(event)
            assert(frame:IsEventRegistered(event), event)
            A_Admin.FireEvent(event, "player", 42)
            assert(#received == 1, event .. " callback missing")
            assert(received[1][1] == event)
            assert(received[1][2] == "player" and received[1][3] == 42)
            frame:UnregisterEvent(event)
            A_Admin.FireEvent(event, "player", 43)
            assert(#received == 1, event .. " callback after unregister")
        end
        local frame = CreateFrame("Frame")
        local unknown = "WOW_SIM_INVENTED_FOREVER_EVENT"
        assert(not pcall(frame.RegisterEvent, frame, unknown))
        assert(not frame:IsEventRegistered(unknown))
        "#,
    )
    .unwrap();
}

#[test]
fn forever_aura_block_list_cleared_register_event_delivers_unit_payload() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local event = "UNIT_AURA_BLOCK_LIST_CLEARED"
        local frame = CreateFrame("Frame")
        local received = {}
        frame:SetScript("OnEvent", function(self, name, ...)
            assert(self == frame and name == event)
            assert(select('#', ...) == 1, "cleared event must deliver one unit")
            received[#received + 1] = ...
        end)
        frame:RegisterEvent(event)
        assert(frame:IsEventRegistered(event), "cleared event registration missing")
        A_Admin.FireEvent(event, "player")
        A_Admin.FireEvent(event, "target")
        assert(#received == 2, "unfiltered cleared event must deliver both units")
        assert(received[1] == "player" and received[2] == "target")
        frame:UnregisterEvent(event)
        assert(not frame:IsEventRegistered(event))
        A_Admin.FireEvent(event, "player")
        assert(#received == 2, "cleared event delivered after unregister")
        "#,
    )
    .expect("Forever RegisterEvent must accept and deliver the declared cleared event");
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
fn forever_aura_block_list_cleared_register_unit_event_filters_target() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local event = "UNIT_AURA_BLOCK_LIST_CLEARED"
        local frame = CreateFrame("Frame")
        local received = {}
        frame:SetScript("OnEvent", function(self, name, ...)
            assert(self == frame and name == event)
            assert(select('#', ...) == 1, "cleared event must deliver one unit")
            received[#received + 1] = ...
        end)
        frame:RegisterUnitEvent(event, "player")
        local registered, unit = frame:IsEventRegistered(event)
        assert(registered and unit == "player", "player unit registration missing")
        A_Admin.FireEvent(event, "target")
        assert(#received == 0, "player registration received mismatched target")
        A_Admin.FireEvent(event, "player")
        assert(#received == 1 and received[1] == "player", "player delivery missing")
        A_Admin.FireEvent(event, "target")
        assert(#received == 1, "player registration received subsequent target")
        frame:UnregisterEvent(event)
        assert(not frame:IsEventRegistered(event))
        A_Admin.FireEvent(event, "player")
        assert(#received == 1, "unit event delivered after unregister")
        "#,
    )
    .expect("Forever RegisterUnitEvent must accept the cleared event and filter units");
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
fn forever_aura_block_list_cleared_unknown_event_control_rejects_both_methods() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local unknown = "WOW_SIM_INVENTED_FOREVER_REGISTRATION_CONTROL"
        for _, method in ipairs({"RegisterEvent", "RegisterUnitEvent"}) do
            local frame = CreateFrame("Frame")
            local ok, message = pcall(frame[method], frame, unknown, "player")
            assert(not ok, method .. " must reject unrelated unknown events")
            assert(type(message) == "string" and string.find(message, unknown, 1, true),
                method .. " rejection must identify the unknown name")
            assert(not frame:IsEventRegistered(unknown), "unknown registration retained")
        end
        "#,
    )
    .expect("Forever registration must remain strict for unrelated unknown events");
}

#[test]
fn forever_player_swing_preserves_payload_order_and_rejects_unknown_events() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        local received = {}
        frame:SetScript("OnEvent", function(self, event, ...)
            assert(self == frame and event == "PLAYER_SWING")
            assert(select('#', ...) == 2, "swing payload arity changed")
            local duration, swingType = ...
            assert(type(duration) == "number" and type(swingType) == "number")
            received[#received + 1] = {duration, swingType}
        end)
        frame:RegisterEvent("PLAYER_SWING")
        local payloads = {{1.60, 0}, {0.80, 1}, {2.091, 2}}
        for index, payload in ipairs(payloads) do
            A_Admin.FireEvent("PLAYER_SWING", payload[1], payload[2])
            assert(#received == index, "swing callback was not synchronous")
            assert(received[index][1] == payload[1], "duration moved or changed")
            assert(received[index][2] == payload[2], "swing type moved or changed")
        end
        frame:UnregisterEvent("PLAYER_SWING")
        A_Admin.FireEvent("PLAYER_SWING", 3.0, 0)
        assert(#received == 3, "swing callback ran after unregister")
        local unknown = "WOW_SIM_INVENTED_PLAYER_SWING"
        assert(not pcall(frame.RegisterEvent, frame, unknown))
        assert(not frame:IsEventRegistered(unknown))
        "#,
    )
    .unwrap();
}

#[test]
fn forever_player_swing_range_preserves_boolean_payloads() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        local received = {}
        frame:SetScript("OnEvent", function(self, event, ...)
            assert(self == frame and event == "PLAYER_SWING_RANGE_UPDATE")
            assert(select('#', ...) == 3)
            local swingType, isInRange, checksRange = ...
            assert(type(swingType) == "number")
            assert(type(isInRange) == "boolean" and type(checksRange) == "boolean")
            received[#received + 1] = {swingType, isInRange, checksRange}
        end)
        frame:RegisterEvent("PLAYER_SWING_RANGE_UPDATE")
        local types = Enum.PlayerSwingType
        local payloads = {
            {types.MainHand, false, true},
            {types.OffHand, true, true},
            {types.Ranged, false, false},
        }
        for index, payload in ipairs(payloads) do
            A_Admin.FireEvent("PLAYER_SWING_RANGE_UPDATE", unpack(payload))
            assert(#received == index, "range callback was not synchronous")
            for field = 1, 3 do assert(received[index][field] == payload[field]) end
        end
        frame:UnregisterEvent("PLAYER_SWING_RANGE_UPDATE")
        A_Admin.FireEvent("PLAYER_SWING_RANGE_UPDATE", types.MainHand, true, false)
        assert(#received == 3)
        assert(not pcall(frame.RegisterEvent, frame, "WOW_SIM_INVENTED_SWING_RANGE"))
        "#,
    )
    .unwrap();
}

#[test]
fn forever_player_swing_enum_and_registration_survive_bootstrap_cleanup() {
    let env = WowLuaEnv::new().unwrap();
    let check = r#"
        local types = assert(Enum.PlayerSwingType, "missing player swing enum")
        assert(types.MainHand == 0 and types.OffHand == 1 and types.Ranged == 2)
        local count = 0
        for _ in pairs(types) do count = count + 1 end
        assert(count == 3)
        local meta = assert(Enum.PlayerSwingTypeMeta, "missing player swing metadata")
        assert(meta.MinValue == 0 and meta.MaxValue == 2 and meta.NumValues == 3)
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("PLAYER_SWING")
        assert(frame:IsEventRegistered("PLAYER_SWING"))
        frame:UnregisterEvent("PLAYER_SWING")
        frame:RegisterEvent("PLAYER_SWING_RANGE_UPDATE")
        assert(frame:IsEventRegistered("PLAYER_SWING_RANGE_UPDATE"))
        frame:UnregisterEvent("PLAYER_SWING_RANGE_UPDATE")
    "#;
    env.exec(check).unwrap();
    env.exec("Enum.PlayerSwingType = nil; Enum.PlayerSwingTypeMeta = nil")
        .unwrap();
    env.loader_env().restore_post_cleanup_globals().unwrap();
    env.exec(check).unwrap();
}

#[test]
fn forever_aura_sound_trigger_values_survive_cleanup() {
    let env = WowLuaEnv::new().unwrap();
    let check = r#"
        local triggers = assert(Enum.UnitAuraSoundTrigger, "missing aura sound triggers")
        assert(triggers.Added == 0)
        assert(triggers.ApplicationsIncreased == 1)
        assert(triggers.Removed == 2)
        local count = 0
        for _ in pairs(triggers) do count = count + 1 end
        assert(count == 3)
        local meta = assert(Enum.UnitAuraSoundTriggerMeta)
        assert(meta.MinValue == 0 and meta.MaxValue == 2 and meta.NumValues == 3)
    "#;
    env.exec(check).unwrap();
    for _ in 0..2 {
        env.exec("Enum.UnitAuraSoundTrigger = nil; Enum.UnitAuraSoundTriggerMeta = nil")
            .unwrap();
        env.loader_env().restore_post_cleanup_globals().unwrap();
        env.exec(check).unwrap();
    }
}

#[test]
fn forever_bag_index_enumerates_disjoint_bank_tabs() {
    let env = WowLuaEnv::new().unwrap();
    // Exact enumeration loop from BetterBags core/constants.lua at 411a6f6ee1ea.
    // Expected IDs come from Forever 69913 BagIndexConstantsDocumentation.
    env.exec(
        r#"
        local function enumerateBagIndices(prefix)
            local ids = {}
            local n = 1
            while Enum.BagIndex[prefix .. n] ~= nil do
                ids[#ids + 1] = Enum.BagIndex[prefix .. n]
                n = n + 1
            end
            return ids
        end
        local seen = {}
        for prefix, first in pairs({CharacterBankTab_ = 6, AccountBankTab_ = 15}) do
            local ids = enumerateBagIndices(prefix)
            assert(#ids == 9, prefix .. " must enumerate nine tabs")
            assert(Enum.BagIndex[prefix .. 10] == nil, "unexpected tenth tab")
            for index, id in ipairs(ids) do
                assert(id == first + index - 1, prefix .. index .. " has wrong ID")
                assert(not seen[id], "bank tab IDs overlap")
                seen[id] = true
            end
        end
        for id = 6, 23 do assert(seen[id], "missing bank tab ID " .. id) end
        "#,
    )
    .unwrap();
}

#[test]
fn forever_bag_index_preserves_non_bank_values_and_exact_metadata() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local expected = {
            Accountbanktab = -3, Characterbanktab = -2, Keyring = -1,
            Backpack = 0, Bag_1 = 1, Bag_2 = 2, Bag_3 = 3, Bag_4 = 4,
            ReagentBag = 5,
        }
        for name, value in pairs(expected) do
            assert(Enum.BagIndex[name] == value, name)
        end
        local count = 0
        for _ in pairs(Enum.BagIndex) do count = count + 1 end
        assert(count == 27, "BagIndex must publish exactly 27 members")
        local meta = Enum.BagIndexMeta
        assert(meta.MinValue == -3)
        assert(meta.MaxValue == 23)
        assert(meta.NumValues == 27)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_finite_constants_publish_legacy_and_level_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local legacy = Constants.LegacyConsts
        assert(legacy, "missing LegacyConsts")
        assert(legacy.LEGACY_REWARD_TRACK_FACTION_ID == 2802)
        assert(legacy.LEGACY_POINTS_TRAIT_CURRENCY_ID == 4225)
        assert(legacy.LEGACY_TREE_PROFESSIONS_ID == 1187)
        assert(legacy.LEGACY_TREE_ADVENTURE_ID == 1188)
        assert(legacy.LEGACY_TREE_PROGRESSION_ID == 1189)
        assert(legacy.LEGACY_TREE_ADVENTURE_TALENTED_NODE_ID == 110298)
        local level = Constants.LevelConstsExposed
        assert(level.MIN_RES_SICKNESS_LEVEL == 10)
        assert(level.MIN_ACHIEVEMENT_LEVEL == 10)
        assert(level.MIN_TALENT_LEVEL == 10)
    "#,
    )
    .unwrap();
}

#[test]
fn forever_finite_constants_camelot_talent_unlock_without_config() {
    let env = WowLuaEnv::new().unwrap();
    // The override file extends these mixin tables; no API or consumer is mocked.
    env.exec(
        r#"
        PlayerSpellsMicroButtonMixin = {}
        CharacterMicroButtonMixin = {}
        ProfessionMicroButtonMixin = {}
        LFDMicroButtonMixin = {}
        "#,
    )
    .unwrap();
    load(
        &env,
        "Blizzard_MicroMenu/Camelot/MainMenuBarMicroButtonsOverrides.lua",
    );
    env.exec(
        r#"
        local config = assert(C_Traits.GetConfigIDByTreeID(1188))
        for _, rank in ipairs({0, 1, 2}) do
            A_Admin.SetTalentRank(110298, rank)
            assert(C_Traits.GetNodeInfo(config, 110298).activeRank == rank)
            assert(PlayerSpellsMicroButtonMixin:GetTalentUnlockLevel() == 10 - rank)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn forever_finite_constants_construct_minimap_filters() {
    let env = WowLuaEnv::new().unwrap();
    load(&env, "Blizzard_Minimap/Camelot/MinimapConstants.lua");
    env.exec("assert(MinimapConstants.OPTIONAL_FILTERS[8388608] == true); assert(Enum.MinimapTrackingFilter.VendorAmmo == 16777216)").unwrap();
}

#[test]
fn forever_finite_constants_load_ping_and_transmog_consumers() {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    // Blizzard_TransmogShared.lua:1 writes StaticPopupDialogs, owned by its TOC
    // dependency closure (Blizzard_StaticPopup_Game); c1b07efb79 retired the
    // R/F placeholder table.
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_StaticPopup_Game", "Blizzard_GameTooltip"],
        &[],
    );
    load(&env, "Blizzard_PingUI/Blizzard_PingManager.lua");
    load(&env, "Blizzard_TransmogShared/Blizzard_TransmogShared.lua");
    env.exec("assert(type(PingManager.SetupDefaultPingOptions) == 'function'); assert(type(TransmogUtil.GetInfoForEquippedSlot) == 'function')").unwrap();
}

// Supply the page owner's anchor contract without loading its unrelated UI.
const STANCE_PAGE_ANCHORS: &str = r#"
    GamepadActionBarMixin = {}
    GamepadActionBarPageUnitMixin = {
        GetTopAnchorFrame = function(self) return self.top end,
        GetLeftAnchorFrame = function(self) return self.left end,
        GetRightAnchorFrame = function(self) return self.right end,
        GetBottomAnchorFrame = function(self) return self.bottom end,
    }
"#;

const STANCE_MAPPING_PROBE: &str = r#"
        local page = CreateFrame("Frame")
        for _, name in ipairs({"top", "left", "right", "bottom"}) do
            page[name] = CreateFrame("Frame", nil, page)
            page[name].Bar = CreateFrame("Frame", nil, page[name])
        end
        local bar = CreateFrame("Frame", nil, page)
        Mixin(bar, GamepadStanceBarMixin)
        bar.overrideMap = {}
        bar.overrideCVar = "GamepadStanceBarOverride"
        bar.isOverrideBarActive = false
        bar.pagingUnitOwner = page
        page.actionBars = {stanceBar = bar}
        GamepadActionBarPageUnitMixin.InitializeStanceBar(page)
        assert(bar:GetParent() == page.right, "Page1RightBar selects the right anchor")
        assert(bar:GetActionBarLinkedWithOverrideBar() == page.right.Bar)
        local anchors = {false, page.left, page.right, page.bottom,
            page.top, page.left, page.right, page.bottom,
            page.top, page.left, page.right, page.bottom}
        for value = 1, 12 do
            assert(bar:GetLinkedOverrideBarAnchorFrame(value) == (anchors[value] or nil))
            assert(bar:GetLinkedOverrideBarPage(value) == math.floor((value - 1) / 4) + (value == 1 and 0 or 1))
        end
        assert(SetCVar("GamepadStanceBarOverride", "1"))
        bar:ApplyInitialOverridePositioning()
        assert(bar:GetParent() == nil)
        assert(bar:GetActionBarLinkedWithOverrideBar() == bar)
        local names = {"None", "Page1LeftBar", "Page1RightBar", "Page1BottomBar",
            "Page2TopBar", "Page2LeftBar", "Page2RightBar", "Page2BottomBar",
            "Page3TopBar", "Page3LeftBar", "Page3RightBar", "Page3BottomBar"}
        for value, name in ipairs(names) do assert(Enum.GamepadStanceBarOverride[name] == value) end
        local meta = Enum.GamepadStanceBarOverrideMeta
        assert(meta.MinValue == 1 and meta.MaxValue == 12 and meta.NumValues == 12)
"#;

#[test]
fn forever_stance_override_initializes_vendor_mapping() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow()
        .cvars
        .set_imported("GamepadStanceBarOverride", "3");
    env.exec(STANCE_PAGE_ANCHORS).unwrap();
    load(
        &env,
        "Blizzard_GamepadActionBars/GamepadOverrideBarMixin.lua",
    );
    load(&env, "Blizzard_GamepadActionBars/StanceBar.lua");
    env.exec(STANCE_MAPPING_PROBE).unwrap();
}

#[test]
fn forever_finite_constants_publish_source_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(Enum.PingResult.FailedSilent == 8)
        assert(Constants.Transmog.NoTransmogID == 0)
        local names = {"SpecialPageTopBar", "Page1LeftBar", "Page1RightBar", "Page1BottomBar", "Page2TopBar", "Page2LeftBar", "Page2RightBar", "Page2BottomBar", "Page3TopBar", "Page3LeftBar", "Page3RightBar", "Page3BottomBar"}
        for index, name in ipairs(names) do assert(Enum.GamepadPossessBarOverride[name] == index, name) end
        assert(Enum.GamepadPossessBarOverrideMeta.NumValues == 12)
        assert(Enum.PingResultMeta.MaxValue == 8)
    "#).unwrap();
}

#[test]
fn forever_provider_experience_enums_match_raw_documented_scalars() {
    let env = WowLuaEnv::new().unwrap();
    assert_enums_match_documentation(
        &env,
        &["VoiceProviderID", "ForeverExperiencePreset"],
        &["VoiceChatDocumentation.lua", "GameRulesDocumentation.lua"],
    );
}

#[test]
fn forever_lfg_voice_mode_enum_drives_original_voice_chat_labels() {
    let env = WowLuaEnv::new().unwrap();
    assert_enums_match_documentation(
        &env,
        &["LFGEntryVoiceMode"],
        &["LFGConstantsDocumentation.lua"],
    );
    env.exec(
        r#"
        VOICE_CHAT_MODE_NONE = "none"
        VOICE_CHAT_MODE_LEGACY = "legacy"
        VOICE_CHAT_MODE_DISCORD = "discord"
        VOICE_CHAT_MODE_CUSTOM = "custom"
        "#,
    )
    .unwrap();
    let root = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let source = std::fs::read_to_string(
        root.join("Blizzard_GroupFinder_VanillaStyle/Blizzard_LFGVanilla_VoiceChat.lua"),
    )
    .unwrap();
    env.exec(&format!("LFGVoiceChat = (function()\n{source}\nend)()"))
        .unwrap();
    env.exec(
        r#"
        local values = Enum.LFGEntryVoiceMode
        local labels = LFGVoiceChat.VoiceModeLabels
        assert(labels[values.None] == "none")
        assert(labels[values.Legacy] == "legacy")
        assert(labels[values.Discord] == "discord")
        assert(labels[values.Custom] == "custom")
        "#,
    )
    .unwrap();
}

#[test]
fn forever_item_subclass_enums_match_raw_documented_scalars() {
    let env = WowLuaEnv::new().unwrap();
    assert_enums_match_documentation(
        &env,
        &["ItemContainerSubclass", "ItemQuiverSubclass"],
        &["ItemConstantsDocumentation.lua"],
    );
}

#[test]
fn forever_container_and_quiver_subclass_names_match_item_subclass_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local containers = {"Bag", "Soul Bag", "Herb Bag", "Enchanting Bag", "Engineering Bag",
            "Gem Bag", "Mining Bag", "Leatherworking Bag", "Inscription Bag", "Tackle Box",
            "Cooking Bag", "Reagent Bag"}
        for subclass, expected in ipairs(containers) do
            local name, isArmor = C_Item.GetItemSubClassInfo(Enum.ItemClass.Container, subclass - 1)
            assert(name == expected, "container subclass " .. (subclass - 1) .. ": " .. tostring(name))
            assert(isArmor == false)
        end
        assert(C_Item.GetItemSubClassInfo(Enum.ItemClass.Container, 12) == nil)
        local quivers = {"Quiver(OBSOLETE)", "Bolt(OBSOLETE)", "Quiver", "Ammo Pouch"}
        for subclass, expected in ipairs(quivers) do
            local name, isArmor = C_Item.GetItemSubClassInfo(Enum.ItemClass.Quiver, subclass - 1)
            assert(name == expected, "quiver subclass " .. (subclass - 1) .. ": " .. tostring(name))
            assert(isArmor == false)
        end
        assert(C_Item.GetItemSubClassInfo(Enum.ItemClass.Quiver, 4) == nil)
        "#,
    )
    .unwrap();
}

/// Cross-checks published `Enum.<name>` and `Enum.<name>Meta` tables against
/// the declarations in cached `Blizzard_APIDocumentationGenerated` files.
fn assert_enums_match_documentation(env: &WowLuaEnv, wanted: &[&str], files: &[&str]) {
    let wanted_list = wanted
        .iter()
        .map(|name| format!("{name} = true"))
        .collect::<Vec<_>>()
        .join(", ");
    env.exec(&format!(
        r#"
        checkedDocumentedEnums = 0
        local wanted = {{{wanted_list}}}
        APIDocumentation = {{AddDocumentationTable = function(_, doc)
            for _, definition in ipairs(doc.Tables or {{}}) do
                if wanted[definition.Name] then
                    local enums = assert(rawget(_G, "Enum"))
                    local values = rawget(enums, definition.Name)
                    local meta = rawget(enums, definition.Name .. "Meta")
                    assert(type(values) == "table", definition.Name)
                    assert(type(meta) == "table", definition.Name .. "Meta")
                    local count = 0
                    for _, value in pairs(values) do
                        assert(type(value) == "number")
                        count = count + 1
                    end
                    assert(count == definition.NumValues)
                    for _, field in ipairs(definition.Fields) do
                        assert(rawget(values, field.Name) == field.EnumValue, field.Name)
                    end
                    for _, key in ipairs({{"MinValue", "MaxValue", "NumValues"}}) do
                        assert(type(rawget(meta, key)) == "number", key)
                        assert(rawget(meta, key) == definition[key], key)
                    end
                    checkedDocumentedEnums = checkedDocumentedEnums + 1
                end
            end
        end}}
        "#
    ))
    .unwrap();
    for file in files {
        load(env, &format!("Blizzard_APIDocumentationGenerated/{file}"));
    }
    assert_eq!(
        env.eval::<i32>("return checkedDocumentedEnums").unwrap(),
        wanted.len() as i32
    );
}

#[test]
fn forever_provider_enum_drives_cached_transcription_visibility() {
    let env = WowLuaEnv::new().unwrap();
    // Only dependencies/inputs are fixtures; load and invoke the whole vendor file.
    env.exec(
        r#"
        providerInput = 0
        dockCalls, updateCalls, dockUpdateCalls = 0, 0, 0
        ChatFrame3 = CreateFrame("Frame", "ProviderEnumChatFrame")
        ChatFrame3:SetID(3)
        ChatFrame3.isTranscribing = true
        ChatFrame3.editBox = CreateFrame("EditBox")
        ChatFrame3.editBox.prompt = ChatFrame3:CreateFontString()
        ProviderEnumChatFrameTab = {}
        ChatTypeInfo = {PARTY = {r = 1, g = 1, b = 1}}
        ChatFrameUtil = {DisplaySystemMessage = function() end}
        SPEECH_TO_TEXT_HEADER = "fixture header"
        C_VoiceChat.GetActiveVoiceProviderID = function() return providerInput end
        C_VoiceChat.GetActiveChannelType = function() return -1 end
        C_VoiceChat.IsSpeakForMeActive = function() return false end
        C_VoiceChat.IsMuted = function() return false end
        GetCVarBool = function(name)
            assert(name == "speechToText")
            return true
        end
        GetChatWindowInfo = function(id)
            assert(id == 3)
            return nil, nil, nil, nil, nil, nil, false, nil, false
        end
        FCFTab_UpdateColors = function() end
        FCF_DockFrame = function(frame, id)
            assert(frame == ChatFrame3 and id == 3)
            dockCalls = dockCalls + 1
        end
        FloatingChatFrame_Update = function(id)
            assert(id == 3)
            updateCalls = updateCalls + 1
        end
        FCF_DockUpdate = function() dockUpdateCalls = dockUpdateCalls + 1 end
        "#,
    )
    .unwrap();
    load(
        &env,
        "Blizzard_ChatFrame/Shared/VoiceChatTranscriptionFrame.lua",
    );
    env.exec(
        r#"
        assert(VOICE_WINDOW_ID == 3)
        assert(dockCalls == 1 and updateCalls == 1 and dockUpdateCalls == 1)
        providerInput = 1
        assert(VoiceTranscriptionFrame_CustomEventHandler(
            ChatFrame3, "VOICE_CHAT_ACTIVE_VOICE_PROVIDER_CHANGED") == false)
        assert(dockCalls == 1 and updateCalls == 1 and dockUpdateCalls == 1)
        providerInput = 0
        assert(VoiceTranscriptionFrame_CustomEventHandler(
            ChatFrame3, "VOICE_CHAT_ACTIVE_VOICE_PROVIDER_CHANGED") == false)
        assert(dockCalls == 2 and updateCalls == 2 and dockUpdateCalls == 2)
        "#,
    )
    .unwrap();
}

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[test]
fn selected_discord_settings_use_supplied_service_observations() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_Settings_Shared"]);
    env.exec(
        r#"
        assert(not IsNewSettingInCurrentVersion('voiceProvider'))
        A_Admin.SetDiscordVoiceEnabled(true)
        assert(IsNewSettingInCurrentVersion('voiceProvider'))
        assert(IsNewSettingInCurrentVersion('voiceUseDiscordSettings'))
        A_Admin.SetDiscordVoiceEnabled(false)
        assert(not IsNewSettingInCurrentVersion('voiceProvider'))
        assert(not pcall(A_Admin.SetDiscordVoiceEnabled, 1))
        assert(C_VoiceChat.GetActiveVoiceProviderID() == Enum.VoiceProviderID.Legacy)
        A_Admin.SetActiveVoiceProviderID(Enum.VoiceProviderID.Discord)
        assert(C_VoiceChat.GetActiveVoiceProviderID() == Enum.VoiceProviderID.Discord)
        A_Admin.SetActiveVoiceProviderID(Enum.VoiceProviderID.Legacy)
        assert(not pcall(A_Admin.SetActiveVoiceProviderID, 2))
        assert(C_VoiceChat.GetActiveVoiceProviderID() == Enum.VoiceProviderID.Legacy)
        local ids, names = C_AccountServices.GetPreferredLocales()
        assert(#ids == 0 and #names == 0)
        A_Admin.SetPreferredLocales(17, 'English', 29, 'French')
        ids, names = C_AccountServices.GetPreferredLocales()
        assert(ids[1] == 17 and ids[2] == 29 and names[1] == 'English' and names[2] == 'French')
        assert(not pcall(A_Admin.SetPreferredLocales, 17, 'One', 17, 'Two'))
        A_Admin.SetPreferredLocales(29, 'French')
        ids, names = C_AccountServices.GetPreferredLocales()
        assert(#ids == 1 and ids[1] == 29 and names[1] == 'French')
    "#,
    )
    .unwrap();
}

#[test]
fn forever_experience_enum_drives_cached_npc_names_default() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_SettingsDefinitions_Frame"]);
    env.exec(
        r#"
        A_Admin.SetForeverExperiencePresetObservation(0)
        assert(NameplatesOverrides.GetNPCNamesOptionDefault() == 5)
        A_Admin.SetForeverExperiencePresetObservation(1)
        assert(NameplatesOverrides.GetNPCNamesOptionDefault() == 3)
        A_Admin.SetForeverExperiencePresetObservation(nil)
        assert(NameplatesOverrides.GetNPCNamesOptionDefault() == 3)
        assert(not pcall(A_Admin.SetForeverExperiencePresetObservation, 2))
        "#,
    )
    .unwrap();
}
