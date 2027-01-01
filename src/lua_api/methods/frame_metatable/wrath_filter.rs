//! The method filter for Wrath, which has no native method lists. Retire it when a
//! `widget_methods_wrath.rs` list exists.

use super::super::{borrow_state, registry_get};
use super::{MethodVariant, metatable_index_table, raw_set, string_key_name, table_entries};
use crate::widget::WidgetType;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

/// Gives the world frame the scroll methods that the filter takes from other frames.
pub(in crate::lua_api::methods) fn seed_world_frame_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    id: u64,
) {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return;
    }
    let is_world = borrow_state(state).ok().is_some_and(|sim| {
        sim.widgets
            .get(id)
            .is_some_and(|frame| frame.widget_type == WidgetType::WorldFrame)
    });
    if !is_world {
        return;
    }
    let Val::Table(base_ref) = registry_get(state, "__rilua_frame_mt") else {
        return;
    };
    let Some(source_index) = metatable_index_table(state, base_ref) else {
        return;
    };
    copy_world_frame_methods(state, table_ref, source_index);
}

fn copy_world_frame_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    source_index: GcRef<Table>,
) {
    for (key, value) in table_entries(state, source_index) {
        let Some(name) = string_key_name(state, key) else {
            continue;
        };
        if hides(WidgetType::Frame, MethodVariant::Standard, name)
            && !hides(WidgetType::WorldFrame, MethodVariant::Standard, name)
        {
            raw_set(state, table_ref, key, value);
        }
    }
    state.gc.barrier_back(table_ref);
}

fn hidden_scroll_frame_method(name: &str) -> bool {
    matches!(
        name,
        "GetVerticalScroll"
            | "SetVerticalScroll"
            | "GetVerticalScrollRange"
            | "GetScrollChild"
            | "SetScrollChild"
            | "UpdateScrollChildRect"
    )
}

fn hidden_message_frame_method(name: &str) -> bool {
    matches!(
        name,
        "RemoveMessagesByAccessID"
            | "ScrollUp"
            | "ScrollDown"
            | "PageUp"
            | "PageDown"
            | "ScrollToTop"
            | "ScrollToBottom"
            | "AtTop"
            | "AtBottom"
            | "GetMaxScrollRange"
            | "SetScrollOffset"
            | "GetScrollOffset"
            | "SetScrollAllowed"
            | "IsScrollAllowed"
    )
}

/// Regions have no frame-only methods.
fn is_region(widget_type: WidgetType) -> bool {
    matches!(
        widget_type,
        WidgetType::Texture | WidgetType::FontString | WidgetType::Line
    )
}

pub(super) fn hides(widget_type: WidgetType, variant: MethodVariant, name: &str) -> bool {
    if matches!(name, "NavigateHome" | "NavigateTo") {
        return variant != MethodVariant::Browser;
    }
    if name == "SetFocus" {
        return widget_type != WidgetType::EditBox
            && !matches!(variant, MethodVariant::Browser | MethodVariant::Checkout);
    }
    if let Some(hidden) = hidden_type_specific_method(widget_type, name) {
        return hidden;
    }
    match widget_type {
        WidgetType::WorldFrame => false,
        WidgetType::MessageFrame => hidden_scroll_frame_method(name),
        WidgetType::ScrollFrame => name == "SetMaxLines" || hidden_message_frame_method(name),
        WidgetType::StatusBar => {
            hidden_scroll_frame_method(name)
                || matches!(name, "SetStatusBarAtlas" | "RemoveMessagesByAccessID")
        }
        _ => hidden_scroll_frame_method(name) || hidden_message_frame_method(name),
    }
}

/// INFERRED from the method list of Mists: the methods that only its GameTooltip has, and the older setters.
fn is_tooltip_method(name: &str) -> bool {
    matches!(
        name,
        "AddDoubleLine"
            | "AddFontStrings"
            | "AddLine"
            | "AddSpellByID"
            | "AddTexture"
            | "AppendText"
            | "ClearLines"
            | "FadeOut"
            | "GetAnchorType"
            | "GetItem"
            | "GetMinimumWidth"
            | "GetOwner"
            | "GetPadding"
            | "GetSpell"
            | "GetUnit"
            | "IsEquippedItem"
            | "IsOwned"
            | "IsUnit"
            | "NumLines"
            | "SetAchievementByID"
            | "SetAction"
            | "SetAnchorType"
            | "SetAuctionItem"
            | "SetAuctionSellItem"
            | "SetBackpackToken"
            | "SetBagItem"
            | "SetBuybackItem"
            | "SetCurrencyByID"
            | "SetCurrencyToken"
            | "SetCurrencyTokenByID"
            | "SetEquipmentSet"
            | "SetExistingSocketGem"
            | "SetFrameStack"
            | "SetGlyph"
            | "SetGlyphByID"
            | "SetGuildBankItem"
            | "SetHyperlink"
            | "SetInboxItem"
            | "SetInstanceLockEncountersComplete"
            | "SetInventoryItem"
            | "SetInventoryItemByID"
            | "SetItemByID"
            | "SetLFGDungeonReward"
            | "SetLootCurrency"
            | "SetLootItem"
            | "SetLootRollItem"
            | "SetMerchantCostItem"
            | "SetMerchantItem"
            | "SetMinimumWidth"
            | "SetMountBySpellID"
            | "SetOwner"
            | "SetPadding"
            | "SetPetAction"
            | "SetPossession"
            | "SetQuestCurrency"
            | "SetQuestItem"
            | "SetQuestLogCurrency"
            | "SetQuestLogItem"
            | "SetQuestLogRewardSpell"
            | "SetQuestLogSpecialItem"
            | "SetQuestRewardSpell"
            | "SetSendMailItem"
            | "SetShapeshift"
            | "SetSocketGem"
            | "SetSocketedItem"
            | "SetSpell"
            | "SetSpellBookItem"
            | "SetSpellByID"
            | "SetTalent"
            | "SetTotem"
            | "SetToyByItemID"
            | "SetTracking"
            | "SetTrackingSpell"
            | "SetTradePlayerItem"
            | "SetTradeSkillItem"
            | "SetTradeTargetItem"
            | "SetTrainerService"
            | "SetUnitAura"
            | "SetUnitBuff"
            | "SetUnitDebuff"
    )
}

/// Methods whose visibility depends only on the widget type.
fn hidden_type_specific_method(widget_type: WidgetType, name: &str) -> Option<bool> {
    match name {
        "GetFileWidth" | "GetFileHeight" => Some(widget_type != WidgetType::Texture),
        "AllowAttributeChanges" => Some(is_region(widget_type)),
        "SetHyperlinkCompareItem" => Some(widget_type != WidgetType::GameTooltip),
        name if is_tooltip_method(name) => Some(widget_type != WidgetType::GameTooltip),
        "GetHitRectThickness" | "SetHitRectThickness" => Some(widget_type != WidgetType::Line),
        "ClearText"
        | "GetFieldSize"
        | "GetScaleAnimationMode"
        | "SetScaleAnimationMode"
        | "SetTextToFit" => Some(widget_type != WidgetType::FontString),
        // INFERRED on Wrath from the other clients (answers 266 and 277), as is the
        // `SetTextToFit` of a FontString only.
        "SetFormattedText" => Some(widget_type == WidgetType::EditBox),
        _ => None,
    }
}
