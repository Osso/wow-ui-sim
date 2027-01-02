pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::TOOLTIP_GETTERS;
pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::global_text;
pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::uses_stance_spell_content;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::append_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::append_line_with_right;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::compose_tooltip;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::format_global_numeric;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::format_global_pair;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::format_global_text;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::format_global_texts;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::item_quality_color;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::named_color;
use sim_items::lua_api::globals::missing_surface::tooltip_info::register_tooltip_methods;
#[cfg(modern_retail_api)]
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::tooltip_for_cost_currency;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::tooltip_for_missing_item_by_id;
mod aura_lines;
mod builders;
mod cooldown_text;
mod enchantment_line;
mod item_detail_lines;
mod item_effect_lines;
mod item_level_line;
mod item_set_lines;
mod item_stat_lines;
mod probes;
mod recipe_product_lines;
mod recipe_rank;
mod resolved_action;
mod socket_lines;
mod sources;
mod spell;
mod spell_cast_row;
mod spell_cooldown_lines;
mod spell_cost_range;
mod spell_requirement_lines;
mod trait_entry;
mod unit;
mod use_requirement_lines;

use super::ensure_namespace;
use crate::lua_api::methods::registry_set;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::table_set_rust_fn_static;
pub(crate) use builders::OwnedPresentation;
pub(crate) use builders::build_unresolved_conversion_item_tooltip;
#[cfg(feature = "retail-12-1-5")]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use builders::empty_untyped_tooltip;
pub(crate) use builders::name_by_guid;
#[cfg(modern_retail_api)]
pub(crate) use builders::tooltip_for_quest_item;
use builders::{
    ensure_pet_info_state, get_pet_tamers_for_map, get_spell_for_pet_action, is_pet_action_passive,
};
use probes::*;
pub(crate) use recipe_rank::build_recipe_rank_info;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub(crate) use sources::tooltip_for_currency;

pub(super) fn register_tooltip_surface(state: &mut LuaState) -> LuaResult<()> {
    register_pet_info_surface(state)?;
    ensure_pet_info_state(state);
    register_c_tooltip_info(state)
}

pub(super) fn register_pet_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_PetInfo")?;
    ensure_pet_info_state(state);
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetPetTamersForMap",
        get_pet_tamers_for_map,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellForPetAction",
        get_spell_for_pet_action,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsPetActionPassive",
        is_pet_action_passive,
    )?;
    Ok(())
}

fn register_c_tooltip_info(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_TooltipInfo")?;
    registry_set(state, TOOLTIP_GETTERS, Val::Table(table_ref));
    #[cfg(feature = "client-ptr")]
    crate::c_api::c_tooltip_info_aura_instance::link_secure_table(state, table_ref)?;
    register_mainline_tooltip_info(state, table_ref)?;
    register_tooltip_loot_info(state, table_ref)?;
    register_socketed_relic_tooltip_info(state, table_ref)?;
    #[cfg(feature = "retail-12-0-5")]
    register_retail_epoch_tooltip_info(state, table_ref)?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_merchant_tooltip_info(state, table_ref)?;
    register_item_spell_aura_methods(state, table_ref)?;
    register_spell_aura_unit_methods(state, table_ref)?;
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::c_tooltip_info_spell_mount::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_aura_instance::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_indexed_aura::register(state, table_ref)?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_pvp_talent_tooltip_info(state, table_ref)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_tooltip_info(state, table_ref)?;
    Ok(())
}

fn register_mainline_tooltip_info(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_mainline_item_tooltip_info(state, table_ref)?;
        // WM94 §5: Retail, PTR and Forever pinned docs declare GetAzeritePower
        // (TooltipInfoDocumentation.lua:102) and GetConduit (:204).
        crate::c_api::c_tooltip_info_azerite_power::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_conduit::register(state, table_ref)?;
        // WM108 §A/§B: Retail, PTR and Forever pinned docs declare
        // GetArtifactPowerByID (TooltipInfoDocumentation.lua:53) and
        // GetEnhancedConduit (:254).
        crate::c_api::c_tooltip_info_artifact_power::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_enhanced_conduit::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_round7::register(state, table_ref)?;
        // WM107: the pinned docs declare GetPvpBrawl
        // (TooltipInfoDocumentation.lua:710) on Retail, PTR and Forever; the
        // supplied brawl state is compiled for the same profiles.
        #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
        crate::c_api::c_tooltip_info_pvp_brawl::register(state, table_ref)?;
    }
    Ok(())
}

fn register_mainline_item_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    crate::c_api::c_tooltip_info_bag_child::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_totem::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_artifact_item::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_equipment_set::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_inventory_by_id::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_item_key::register(state, table_ref)?;
    Ok(())
}

fn register_tooltip_loot_info(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    // Retail, PTR and Forever pinned docs all declare the loot getters,
    // including GetLootRollItem (Forever TooltipInfoDocumentation.lua:554-584).
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        crate::c_api::c_tooltip_info_loot::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_weekly::register(state, table_ref)?;
    }
    Ok(())
}

fn register_socketed_relic_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Retail, PTR and Forever pinned docs declare GetSocketedRelic
    // (TooltipInfoDocumentation.lua:1012). Forever keeps the catalog item.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        crate::c_api::c_tooltip_info_socketed_relic::register(state, table_ref)?;
    }
    Ok(())
}

#[cfg(feature = "retail-12-0-5")]
fn register_retail_epoch_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_appearance::register(
            state, table_ref,
        )?;
    }
    crate::c_api::c_tooltip_info_item_context::register(state, table_ref)?;
    crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_outfit::register(
        state, table_ref,
    )?;
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn register_retail_merchant_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Retail and PTR use the Retail 12.1.5 index reader. Forever registration
    // below shares the producer and supplies its verified argument reader.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        crate::c_api::c_tooltip_info_merchant_cost::register(state, table_ref)?;
    }
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn register_retail_pvp_talent_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        crate::c_api::c_tooltip_info_pvp_talent::register(state, table_ref)?;
    }
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_tooltip_info(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_appearance::register(
            state, table_ref,
        )?;
        crate::c_api::c_tooltip_info_merchant_cost::register(state, table_ref)?;
        crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_outfit::register(
            state, table_ref,
        )?;
        crate::c_api::c_tooltip_info_pvp_talent::register(state, table_ref)?;
    }
    Ok(())
}

/// Dispatch the selected catalog clone through the unchanged item line builder.
pub(crate) fn tooltip_for_item_context(
    state: &mut LuaState,
    item_id: u32,
    item: Option<&crate::items::ItemInfo>,
) -> rilua::Val {
    match item {
        Some(item) => builders::tooltip_for_item_info(state, item_id, item),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM),
    }
}

pub(crate) fn tooltip_for_owned_item_context(
    state: &mut LuaState,
    item_id: u32,
    item: Option<&crate::items::ItemInfo>,
    owned: &OwnedPresentation,
) -> rilua::Val {
    match item {
        Some(item) => builders::tooltip_for_owned_item_info(state, item_id, item, owned),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM),
    }
}

pub(crate) fn tooltip_for_item_context_with_sell_price(
    state: &mut LuaState,
    item_id: u32,
    item: Option<&crate::items::ItemInfo>,
) -> rilua::Val {
    match item {
        Some(item) => builders::tooltip_for_item_info_with_request(
            state,
            item_id,
            item,
            builders::RetailSellPriceRequest::without_instance(false),
        ),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM),
    }
}

/// R82 item descriptor bridge; parsing and selection remain in the dispatcher.
pub(crate) fn tooltip_for_item_hyperlink(
    state: &mut LuaState,
    parsed: &crate::c_api::item_descriptor::ParsedItemLink,
    hide_vendor_price: bool,
) -> LuaResult<Option<Val>> {
    sources::tooltip_for_item_link(state, parsed, hide_vendor_price)
}

/// R82 link flags are kept separate from ordinary spell-ID queries.
pub(crate) fn tooltip_for_link_spell(state: &mut LuaState, id: u32) -> Val {
    spell::tooltip_for_spell_options(state, id, true, true)
}

pub(crate) use probes::trade_skill_item_tooltip;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use spell::SpellQueryOptions;
pub(crate) use spell::{tooltip_for_button_spell, tooltip_for_mount_link};

/// Feed a spell ID through the existing spell payload builder. The identical
/// bridge is used by every spell-identifying getter, so the published type/id and
/// line set stay in one place.
pub(crate) fn tooltip_for_spell(state: &mut LuaState, spell_id: u32) -> Val {
    spell::tooltip_for_spell_id(state, spell_id)
}

/// Append the common spell lines to an existing tooltip without replacing its identity.
pub(crate) fn append_spell_to_tooltip(
    state: &mut LuaState,
    tooltip: Val,
    spell_id: u32,
) -> LuaResult<()> {
    spell::append_spell_to_tooltip(state, tooltip, spell_id)
}

/// Resolved spell description text for getters that compose their own rows.
pub(crate) fn spell_description_text(state: &LuaState, spell_id: u32) -> String {
    spell::resolved_spell_description(state, spell_id)
}

/// WM97 DQ4: relic-aware item composition for the viewed artifact's socket.
pub(crate) fn tooltip_for_socketed_relic_context(
    state: &mut LuaState,
    item_id: u32,
    item: &crate::items::ItemInfo,
    relic: &crate::c_api::item_descriptor::RelicMetadata,
) -> LuaResult<rilua::Val> {
    builders::tooltip_for_socketed_relic(state, item_id, item, relic)
}

/// Without `options` the spell is that of a mount. `None` is a query without a return value.
#[cfg(feature = "retail-12-0-5")]
pub(crate) fn tooltip_for_spell_identifier_options(
    state: &mut LuaState,
    spell_id: Option<u32>,
    options: Option<SpellQueryOptions>,
) -> Option<rilua::Val> {
    if let Some(options) = options {
        return spell::tooltip_for_spell_query(state, spell_id?, options);
    }
    Some(match spell_id {
        Some(id) => spell::tooltip_for_mount_spell_id(state, id),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_SPELL),
    })
}

/// Select a supplied unit aura before the tooltip builder allocates in the VM.
///
/// VERIFIED plumbing (private-tooltipQ24-20261212/answer.md:17): arg3 is
/// read into arguments.filter and passed to the native aura builder.
/// The caller forwards the authenticated filter here. Mismatch effect
/// inside the builder is UNKNOWN (answer.md:19), and the documented
/// HELPFUL|HARMFUL inclusion (tooltip-forever-317.md) requires the
/// generic getter to keep both-polarity results. The forwarded filter
/// is therefore received but does not restrict polarity selection;
/// `helpful` alone selects. No behavior change.
pub(crate) fn tooltip_for_aura_instance(
    state: &mut LuaState,
    unit: &str,
    instance_id: i32,
    helpful: Option<bool>,
    forwarded_filter: Option<&str>,
) -> rilua::Val {
    let _ = forwarded_filter;
    use crate::lua_api::globals::auras::{AuraFilter, collect_visible_unit_auras};

    let aura = match helpful {
        Some(true) => collect_visible_unit_auras(state, unit, AuraFilter::Helpful),
        Some(false) => collect_visible_unit_auras(state, unit, AuraFilter::Harmful),
        None => {
            let mut auras = collect_visible_unit_auras(state, unit, AuraFilter::Helpful);
            auras.extend(collect_visible_unit_auras(state, unit, AuraFilter::Harmful));
            auras
        }
    }
    .into_iter()
    .find(|aura| aura.aura_instance_id == instance_id);
    aura_lines::tooltip_for_unit_aura(state, aura)
}

/// Dispatch the selected clone through the unchanged aura payload builder.
pub(crate) fn tooltip_for_selected_indexed_aura(
    state: &mut LuaState,
    aura: Option<crate::lua_api::state::AuraInfo>,
) -> rilua::Val {
    aura_lines::tooltip_for_unit_aura(state, aura)
}

fn register_item_spell_aura_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_item_container_methods(state, table_ref)?;
    register_quest_and_recipe_methods(state, table_ref)?;
    register_socket_and_currency_methods(state, table_ref)?;
    register_misc_content_methods(state, table_ref)?;
    Ok(())
}

fn register_item_container_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetBagItem", c_tooltip_get_bag_item),
            ("GetGuildBankItem", c_tooltip_get_guild_bank_item),
            ("GetItem", c_tooltip_get_item),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetItemByID", c_tooltip_get_item_by_id),
            ("GetItemByGUID", c_tooltip_get_item_by_guid),
            ("GetOwnedItemByID", c_tooltip_get_owned_item_by_id),
            ("GetInventoryItem", c_tooltip_get_inventory_item),
            ("GetMerchantItem", c_tooltip_get_merchant_item),
            ("GetUpgradeItem", c_tooltip_get_upgrade_item),
            ("GetTooltipDataForItem", c_tooltip_get_tooltip_data_for_item),
        ],
    )
}

fn register_quest_and_recipe_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetQuestCurrency", c_tooltip_get_quest_currency),
            ("GetQuestItem", c_tooltip_get_quest_item),
            ("GetQuestLogCurrency", c_tooltip_get_quest_log_currency),
            ("GetQuestLogItem", c_tooltip_get_quest_log_item),
            ("GetRecipeReagentItem", c_tooltip_get_recipe_reagent_item),
            ("GetRecipeResultItem", c_tooltip_get_recipe_result_item),
            (
                "GetRecipeResultItemForOrder",
                c_tooltip_get_recipe_result_item_for_order,
            ),
            ("GetTradeSkillItem", c_tooltip_get_trade_skill_item),
            ("GetTradePlayerItem", c_tooltip_get_trade_player_item),
            ("GetTradeTargetItem", c_tooltip_get_trade_target_item),
            (
                "GetTrainerService",
                crate::c_api::trainer_service::get_trainer_service_tooltip,
            ),
        ],
    )
}

fn register_socket_and_currency_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetBackpackToken", c_tooltip_get_backpack_token),
            ("GetCurrencyByID", c_tooltip_get_currency_by_id),
            ("GetCurrencyToken", c_tooltip_get_currency_token),
            ("GetSocketedItem", c_tooltip_get_socketed_item),
            ("GetSocketGem", c_tooltip_get_socket_gem),
            ("GetExistingSocketGem", c_tooltip_get_existing_socket_gem),
        ],
    )
}

fn register_misc_content_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetTraitEntry", c_tooltip_get_trait_entry),
            ("GetAction", c_tooltip_get_action),
            ("GetAchievementByID", c_tooltip_get_achievement_by_id),
            (
                "GetInstanceLockEncountersComplete",
                c_tooltip_get_instance_lock_encounters_complete,
            ),
            // VERIFIED absent (tooltip-326): no profile declares
            // GetLFGDungeon and no original consumer calls it; the
            // declared reward getters live in the Round7 module.
            ("GetPetAction", c_tooltip_get_pet_action),
            ("GetShapeshift", c_tooltip_get_shapeshift),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetMountBySpellID", c_tooltip_get_mount_by_spell_id),
            ("GetCompanionPet", c_tooltip_get_companion_pet),
            ("GetTalent", c_tooltip_get_talent),
            ("GetToyByItemID", c_tooltip_get_toy_by_item_id),
            ("GetHeirloomByItemID", c_tooltip_get_heirloom_by_item_id),
            ("GetMinimapMouseover", c_tooltip_get_minimap_mouseover),
        ],
    )
}

fn register_spell_aura_unit_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetSpellBookItem", c_tooltip_get_spell_book_item),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetSpellByID", c_tooltip_get_spell_by_id),
            ("GetUnitAura", c_tooltip_get_unit_aura),
            ("GetHyperlink", c_tooltip_get_hyperlink),
            ("GetInboxItem", c_tooltip_get_inbox_item),
            ("GetSendMailItem", c_tooltip_get_send_mail_item),
            ("GetSpell", c_tooltip_get_spell),
            ("GetWorldCursor", c_tooltip_get_world_cursor),
            ("GetWorldLootObject", c_tooltip_get_world_loot_object),
            ("GetUnit", c_tooltip_get_unit),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::super::{LINE_TYPE_ITEM_BINDING, LINE_TYPE_ITEM_NAME};
    use super::builders::tooltip_for_item_id;
    use super::unit::tooltip_for_unit;
    use crate::lua_api::env::WowLuaEnv;
    use crate::lua_api::methods::{table_get, val_to_string};
    use rilua::vm::state::LuaState;
    use rilua::{LuaApiMut, Val};

    #[test]
    fn tooltip_for_item_id_populates_name_and_binding_lines() {
        let env = WowLuaEnv::new().expect("should create WowLuaEnv");
        let mut lua = env.rilua_mut();
        let tooltip = tooltip_for_item_id(lua.state_mut(), 6948);
        let mut state = lua.state_mut();
        let lines = table_get(&mut state, tooltip, "lines");

        let name_line = get_array_element(&mut state, lines, 1);
        assert_eq!(line_type(&mut state, name_line), Some(LINE_TYPE_ITEM_NAME));
        assert_eq!(
            line_text(&mut state, name_line).as_deref(),
            Some("Hearthstone")
        );

        // The Hearthstone is not equippable, so it shows no item level.
        let binding_line = get_array_element(&mut state, lines, 2);
        assert_eq!(
            line_type(&mut state, binding_line),
            Some(LINE_TYPE_ITEM_BINDING)
        );
    }

    #[test]
    fn tooltip_for_unit_player_shows_name_and_level() {
        let env = WowLuaEnv::new().expect("should create WowLuaEnv");
        {
            let mut sim = env.state().borrow_mut();
            sim.player.name = "Tester".to_string();
            sim.player.level = 99;
            sim.player.class_index = 3;
            sim.player.race_index = 1;
            sim.world.guild_name = None;
        }
        let tooltip = {
            let mut lua = env.rilua_mut();
            let tooltip = tooltip_for_unit(lua.state_mut(), "player").expect("no error");
            tooltip.expect("the player has a tooltip")
        };
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let lines = table_get(state, tooltip, "lines");
        let name_line = get_array_element(state, lines, 1);
        assert_eq!(line_text(state, name_line).as_deref(), Some("Tester"));

        let level_line = get_array_element(state, lines, 2);
        let level = line_text(state, level_line).unwrap();
        assert!(level.starts_with("Level 99"), "{level}");
    }

    fn get_array_element(state: &mut LuaState, table: Val, index: i64) -> Val {
        let Val::Table(table_ref) = table else {
            return Val::Nil;
        };
        state
            .gc
            .tables
            .get(table_ref)
            .map(|table| table.get_int(index))
            .unwrap_or(Val::Nil)
    }

    fn line_type(state: &mut LuaState, line: Val) -> Option<f64> {
        match table_get(state, line, "type") {
            Val::Num(value) => Some(value),
            _ => None,
        }
    }

    fn line_text(state: &mut LuaState, line: Val) -> Option<String> {
        let text_val = table_get(state, line, "leftText");
        val_to_string(state, text_val)
    }
}
