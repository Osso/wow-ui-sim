//! GameTooltip widget methods.

mod attachments;
mod compare;
mod content;
#[cfg(classic_client_api)]
mod engraving;
mod health_bar;
mod line_data;
mod line_frames;
mod merchant_loot;
#[cfg(feature = "client-mists")]
mod mists_glyphs;
mod native_setters;
mod owner;
mod panel_rows;
mod pet_totem;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod profession;
mod quest;
mod row_textures;
mod rows;
mod shown_item;
mod sizing;
mod template_textures;
pub(crate) mod text_markup;
#[cfg(not(modern_retail_api))]
mod tracking;
pub(crate) use attachments::release_tooltip_attachments;
pub(crate) use health_bar::{find_health_bar, hide_health_bar, update_health_bars};
pub(crate) use line_data::{set_line_secret_origin, sync_tooltip_title};
pub(crate) use owner::clear_tooltip_for_hide;
pub(crate) use sizing::{
    anchor_tooltip_lines, size_tooltip_on_native_trigger, size_wrath_tooltip_on_show,
};
mod wrath;

use self::content::*;
#[cfg(classic_client_api)]
use self::engraving::set_engraving_rune;
use self::line_data::*;
use self::line_frames::*;
use self::owner::*;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
use self::profession::*;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

const TOOLTIP_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    // Lines
    ("ClearLines", clear_lines),
    ("AddLine", add_line),
    ("AddDoubleLine", add_double_line),
    ("AddTexture", add_texture),
    ("NumLines", num_lines),
    ("GetNumLines", num_lines),
    ("GetLeftLine", get_left_line),
    ("GetRightLine", get_right_line),
    // Layout (spacing, width, padding)
    ("SetCustomLineSpacing", set_custom_line_spacing),
    ("GetCustomLineSpacing", get_custom_line_spacing),
    ("SetMinimumWidth", set_minimum_width),
    ("GetMinimumWidth", get_minimum_width),
    ("SetAllowShowWithNoLines", set_allow_show_with_no_lines),
    ("SetCustomWordWrapMinWidth", set_custom_word_wrap_min_width),
    ("SetShrinkToFitWrapped", set_shrink_to_fit_wrapped),
    ("SetPadding", set_padding),
    ("GetPadding", get_padding),
    ("ClearPadding", clear_padding),
    ("AppendText", append_text),
    // Content — spell/unit/item getters + setters
    ("GetSpell", get_spell),
    ("GetUnit", get_unit),
    #[cfg(any(classic_client_api, feature = "client-wrath"))]
    ("IsUnit", line_data::is_unit),
    ("GetItem", shown_item::get_item),
    ("SetSpellByID", set_spell_by_id),
    ("SetSpellBookItem", set_spell_book_item),
    ("SetShapeshift", set_shapeshift),
    ("SetItemByID", set_item_by_id),
    ("SetMountBySpellID", set_mount_by_spell_id),
    ("SetCompanionPet", set_companion_pet),
    ("SetTalent", set_talent),
    ("SetGlyph", set_glyph),
    ("SetToyByItemID", set_toy_by_item_id),
    #[cfg(classic_client_api)]
    ("SetEngravingRune", set_engraving_rune),
    ("SetHeirloomByItemID", set_heirloom_by_item_id),
    ("SetHyperlink", set_hyperlink),
    ("SetAction", set_action),
    ("SetBagItem", set_bag_item),
    ("SetBackpackToken", set_backpack_token),
    ("SetCurrencyToken", set_currency_token),
    ("SetInventoryItem", set_inventory_item),
    ("SetSocketedItem", set_socketed_item),
    ("SetSocketGem", set_socket_gem),
    ("SetExistingSocketGem", set_existing_socket_gem),
    ("SetTradePlayerItem", set_trade_player_item),
    ("SetTradeTargetItem", set_trade_target_item),
    ("SetInboxItem", set_inbox_item),
    ("SetSendMailItem", set_send_mail_item),
    ("SetTradeSkillItem", set_trade_skill_item),
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    ("SetTrainerService", set_trainer_service),
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    ("SetCraftSpell", set_craft_spell),
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    ("SetCraftItem", set_craft_item),
    ("SetUnitBuff", set_unit_buff),
    (
        "SetUnitBuffByAuraInstanceID",
        set_unit_buff_by_aura_instance_id,
    ),
    ("SetUnitDebuff", set_unit_debuff),
    (
        "SetUnitDebuffByAuraInstanceID",
        set_unit_debuff_by_aura_instance_id,
    ),
    ("SetUnitAura", set_unit_aura),
    (
        "SetUnitAuraByAuraInstanceID",
        set_unit_aura_by_aura_instance_id,
    ),
    // Ownership + anchoring
    ("SetOwner", set_owner),
    ("SetObjectTooltipPosition", set_object_tooltip_position),
    ("GetOwner", get_owner),
    ("IsOwned", is_owned),
    ("FadeOut", fade_out),
    ("GetAnchorType", get_anchor_type),
    ("SetAnchorType", set_anchor_type),
    // Misc
    ("CopyTooltip", copy_tooltip),
    ("SetFrameStack", set_frame_stack),
    ("AddFontStrings", add_font_strings),
    ("IsEquippedItem", shown_item::is_equipped_item),
    ("ResetSecondaryCompareItem", reset_secondary_compare_item),
    (
        "AdvanceSecondaryCompareItem",
        advance_secondary_compare_item,
    ),
    ("SetCompareItem", compare::set_compare_item),
];

/// Tooltip side of the shared `SetUnit` name; dispatched by `widgets::set_unit`.
pub(super) fn set_tooltip_unit(state: &mut LuaState) -> LuaResult<u32> {
    set_unit(state)
}

pub(super) fn register_tooltip(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in TOOLTIP_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn(state, metatable, "SetSpell", set_wrath_spell)?;
        table_set_rust_fn(state, metatable, "SetEquipmentSet", set_wrath_equipment_set)?;
        table_set_rust_fn(
            state,
            metatable,
            "SetHyperlinkCompareItem",
            compare::set_hyperlink_compare_item,
        )?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Mists {
        table_set_rust_fn(state, metatable, "SetReforgeItem", set_reforge_item)?;
        table_set_rust_fn(state, metatable, "SetEquipmentSet", set_equipment_set)?;
        table_set_rust_fn(
            state,
            metatable,
            "SetAchievementByID",
            set_achievement_by_id,
        )?;
    }
    // Clean room answer 337: VERIFIED that Mists has no such method, INFERRED for the older
    // clients.
    if !crate::client_profile::ACTIVE.is_classic() {
        table_set_rust_fn(state, metatable, "AddAtlas", add_atlas)?;
    }
    // The Retail family gets these from the `TooltipDataHandler` accessors.
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        merchant_loot::register(state, metatable)?;
        quest::register(state, metatable)?;
        pet_totem::register(state, metatable)?;
        #[cfg(not(modern_retail_api))]
        tracking::register(state, metatable)?;
        panel_rows::register(state, metatable)?;
        #[cfg(feature = "client-mists")]
        mists_glyphs::register(state, metatable)?;
    }
    Ok(())
}
