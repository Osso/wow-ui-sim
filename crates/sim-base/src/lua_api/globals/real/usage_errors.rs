//! The form of the argument errors. Contract: `docs/specs/number-argument-errors.md`.

use super::source_location::with_caller_position;
use rilua::vm::state::LuaState;
use rilua::{LuaError, runtime_error};

/// The longest message of a function that reads its arguments in a protected call.
const PROTECTED_MESSAGE_BYTES: usize = 199;

/// The functions that read their arguments in a protected call (clean room answers 421 to 433).
/// No rule separates them from the others. The names are as in the usage text, in byte order.
const PROTECTED_READERS: &[&str] = &[
    "C_ActionBar.GetActionCharges",
    "C_ActionBar.GetActionCooldown",
    "C_ActionBar.GetActionDisplayCount",
    "C_ActionBar.GetActionLossOfControlCooldownInfo",
    "C_CVar.GetCVar",
    "C_CVar.GetCVarDefault",
    "C_Calendar.EventGetInvite",
    "C_Calendar.EventGetStatusOptions",
    "C_Calendar.EventGetTextures",
    "C_Calendar.GetHolidayInfo",
    "C_Calendar.GetRaidInfo",
    "C_CatalogShop.ValidateOverrideShopInteraction",
    "C_ChallengeMode.GetChallengeModeMapTimes",
    "C_CharacterCreation.CreateCharacter",
    "C_CharacterCreation.IsCharacterNameValid",
    "C_CharacterCreation.IsFullNameValid",
    "C_ChatInfo.SendAddonMessage",
    "C_ClassTalents.ImportLoadout",
    "C_Club.GetInvitationCandidates",
    "C_ColorOverrides.GetColorOverrideInfo",
    "C_Commentator.SendAddonMessage",
    "C_Commentator.SendAddonMessageLogged",
    "C_DeathInfo.GetGraveyardsForMap",
    "C_DeathRecap.GetRecapLink",
    "C_EncodingUtil.DecodeBase64",
    "C_EncodingUtil.DecompressString",
    "C_EncodingUtil.EncodeBase64",
    "C_Item.GetAppliedItemTransmogInfo",
    "C_Item.GetItemInventoryTypeByID",
    "C_Item.GetItemLinkByGUID",
    "C_Item.IsItemKeystoneByID",
    "C_Macro.SetMacroExecuteLineCallback",
    "C_Map.SetUserWaypoint",
    "C_Navigation.GetNextWaypointForMap",
    "C_PingSecure.SendPlayerItemPing",
    "C_PingSecure.SendPlayerSpellCategoryPing",
    "C_PingSecure.SendPlayerSpellPing",
    "C_PingSecure.SendUnitPing",
    "C_ProfSpecs.GetChildrenForPath",
    "C_ProfSpecs.GetDescriptionForPath",
    "C_ProfSpecs.GetDescriptionForPerk",
    "C_ProfSpecs.GetPerksForPath",
    "C_ProfSpecs.GetSpecTabIDsForSkillLine",
    "C_ProfSpecs.GetTabInfo",
    "C_PvP.GetBattlegroundInfo",
    "C_PvP.GetHonorRewardInfo",
    "C_PvP.GetScoreInfo",
    "C_PvP.GetScoreInfoByPlayerGuid",
    "C_PvP.GetTeamInfo",
    "C_QuestLog.GetQuestRewardCurrencyInfo",
    "C_ScenarioInfo.GetScenarioStepInfo",
    "C_SpecializationInfo.GetPvpTalentInfo",
    "C_SpecializationInfo.GetPvpTalentSlotInfo",
    "C_SpecializationInfo.GetTalentInfo",
    "C_Spell.GetItemModifiedAppearancesApplied",
    "C_Spell.GetSpellDisplayCount",
    "C_SpellBook.GetSpellBookItemDescription",
    "C_SpellBook.GetSpellBookItemLink",
    "C_SpellBook.GetSpellBookItemLossOfControlCooldownInfo",
    "C_SpellBook.GetSpellBookItemTradeSkillLink",
    "C_StableInfo.GetStablePetInfo",
    "C_StoreGlue.GetVASPurchaseStateInfo",
    "C_StoreSecure.GetCharacterInfoByGUID",
    "C_StoreSecure.GetCharactersForRealm",
    "C_StoreSecure.GetEligibleRacesForVASService",
    "C_StoreSecure.GetEntryInfo",
    "C_StoreSecure.GetProductGroupInfo",
    "C_StoreSecure.GetProductInfo",
    "C_StoreSecure.GetProducts",
    "C_StoreSecure.GetVASGuildFollowInfoForCharacterByGUID",
    "C_StoreSecure.GetVASGuildMasterInfoForCharacterByGUID",
    "C_StoreSecure.GetWoWAccountGUIDFromName",
    "C_StoreSecure.PurchaseVASProduct",
    "C_StoreSecure.ValidateBnetTransfer",
    "C_TooltipComparison.CompareItem",
    "C_TooltipComparison.GetItemComparisonDelta",
    "C_TooltipComparison.GetItemComparisonInfo",
    "C_TooltipInfo.GetAzeriteEssence",
    "C_TooltipInfo.GetAzeriteEssenceSlot",
    "C_TooltipInfo.GetBuybackItem",
    "C_TooltipInfo.GetInstanceLockEncountersComplete",
    "C_TooltipInfo.GetItemByID",
    "C_TooltipInfo.GetItemByItemModifiedAppearanceID",
    "C_TooltipInfo.GetLFGDungeonReward",
    "C_TooltipInfo.GetLFGDungeonShortageReward",
    "C_TooltipInfo.GetLootCurrency",
    "C_TooltipInfo.GetLootItem",
    "C_TooltipInfo.GetLootRollItem",
    "C_TooltipInfo.GetMerchantCostItem",
    "C_TooltipInfo.GetOutfit",
    "C_TooltipInfo.GetPossession",
    "C_TooltipInfo.GetPvpTalent",
    "C_TooltipInfo.GetQuestCurrency",
    "C_TooltipInfo.GetQuestItem",
    "C_TooltipInfo.GetQuestLogCurrency",
    "C_TooltipInfo.GetQuestLogItem",
    "C_TooltipInfo.GetQuestLogSpecialItem",
    "C_TooltipInfo.GetQuestPartyProgress",
    "C_TooltipInfo.GetRecipeRankInfo",
    "C_TooltipInfo.GetRuneforgeResultItem",
    "C_TooltipInfo.GetTotem",
    "C_TradeSkillUI.GetSkillLineForGear",
    "C_Traits.GetGroupCurrencyInfo",
    "C_Traits.GetGroupDisplayInfoByTreeID",
    "C_TransmogSets.GetAllSourceIDs",
    "C_TransmogSets.GetSetInfo",
    "C_TransmogSets.GetSetNewSources",
    "C_TransmogSets.GetSetPrimaryAppearances",
    "C_TransmogSets.GetSetsContainingSourceID",
    "DurationTextBinding:SetFontString",
    "GetBasicCharacterInfo",
    "GetCreditsTextByFileDataID",
    "GetDifficultyInfo",
    "SaveCharacterOrder",
    "UnitCastingInfo",
    "UnitChannelInfo",
    "self:AddCharacterLight",
    "self:AddLight",
    "self:AddPetLight",
    "self:IsEventRegistered",
];

/// The error of argument `index` of the current function; self is argument 1. `text` is the
/// usage, with a detail before it or a secret reason after it.
pub fn usage_error(state: &LuaState, index: i32, text: &str) -> LuaError {
    if !reads_protected(text) {
        return rilua::stdlib::arg_error(state, index as usize, text);
    }
    let mut message = format!("bad argument #{index} to '?' ({text})");
    message.truncate(message.floor_char_boundary(PROTECTED_MESSAGE_BYTES));
    runtime_error(message)
}

/// The error of an old global or method that checks its arguments itself: the usage alone.
pub fn plain_usage_error(state: &LuaState, usage: &str) -> LuaError {
    runtime_error(with_caller_position(state, usage.to_owned()))
}

fn reads_protected(text: &str) -> bool {
    let signature = text.split_once("Usage: ").map_or(text, |(_, usage)| usage);
    let call = signature
        .split_once(" = ")
        .map_or(signature, |(_, call)| call);
    let name = call.split('(').next().unwrap_or(call);
    PROTECTED_READERS.binary_search(&name).is_ok()
}

#[cfg(test)]
mod tests {
    use super::{PROTECTED_READERS, reads_protected};

    #[test]
    fn the_name_in_the_usage_selects_the_form() {
        assert!(PROTECTED_READERS.is_sorted());
        for text in [
            "Usage: local data = C_TooltipInfo.GetOutfit(outfitID)",
            "must be a finite number - Usage: C_Calendar.EventGetInvite(index)",
            "Usage: local isRegistered, (units)* = self:IsEventRegistered(eventName)",
        ] {
            assert!(reads_protected(text), "{text}");
        }
        assert!(!reads_protected(
            "Usage: C_Calendar.SetAbsMonth(month, year)"
        ));
    }
}
