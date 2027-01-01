//! Round 7 `C_TooltipInfo` getters. Native-miss paths stay empty until the
//! simulator has the state needed by the decoded producer.

use crate::c_api::c_tooltip_info_hyperlink::parse::KeystoneLink;
use crate::c_api::tooltip_getter_args;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemInfo;
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
use crate::lua_api::globals::missing_surface::tooltip_info::build_item_interaction_cleansing_tooltip;
use crate::lua_api::globals::missing_surface::tooltip_info::build_quest_party_progress_tooltip;
use crate::lua_api::globals::missing_surface::tooltip_info::format_global_text;
use crate::lua_api::globals::missing_surface::tooltip_info::global_text;
use crate::lua_api::globals::missing_surface::tooltip_info::item_quality_color;
use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_tooltip_info_round7::ItemInteractionTooltipInput;
pub use sim_base::c_api::c_tooltip_info_round7::ItemInteractionTooltipLine;
pub use sim_base::c_api::c_tooltip_info_round7::SlottedKeystoneTooltipInput;

pub const LFG_REWARD_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetLFGDungeonReward(dungeonID, lootIndex)";
pub const LFG_SHORTAGE_USAGE: &str = concat!(
    "Usage: local data = C_TooltipInfo.GetLFGDungeonShortageReward(",
    "dungeonID, shortageSeverity, lootIndex)",
);
pub const ITEM_INTERACTION_CLEANSE_KIND: i32 = 2;
pub const ITEM_INTERACTION_CONVERSION_KIND: i32 = 4;
pub const POSSESSION_USAGE: &str = "Usage: local data = C_TooltipInfo.GetPossession(slot)";
pub const QUEST_SPECIAL_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetQuestLogSpecialItem(questIndex)";
const QUEST_PARTY_USAGE: &str = concat!(
    "Usage: local data = C_TooltipInfo.GetQuestPartyProgress(",
    "questID [, omitTitle, ignoreActivePlayer])",
);
pub const RECIPE_RANK_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetRecipeRankInfo(recipeID, rank)";
pub const RUNEFORGE_USAGE: &str = concat!(
    "Usage: local data = C_TooltipInfo.GetRuneforgeResultItem(",
    "itemGUID, itemLevel [, powerID, modifiers])",
);
const KEYSTONE_ITEM_CLASS_ID: u32 = 5;
const KEYSTONE_ITEM_SUBCLASS_ID: u32 = 1;
const KEYSTONE_MAP_MODIFIER_TYPE: u32 = 17;
/// VERIFIED (R88z.z1): an absent type-17 modifier selects map lookup key zero.
const KEYSTONE_MAP_MODIFIER_DEFAULT: u32 = 0;
const KEYSTONE_LEVEL_MODIFIER_TYPE: u32 = 18;
const KEYSTONE_AFFIX_MODIFIER_TYPES: [u32; 4] = [19, 20, 21, 22];
const KEYSTONE_MAP_TITLE_KEY: &str = "CHALLENGE_MODE_KEYSTONE_NAME";
const KEYSTONE_GENERIC_TITLE_KEY: &str = "WEEKLY_REWARDS_MYTHIC_KEYSTONE";
const KEYSTONE_POWER_LEVEL_KEY: &str = "CHALLENGE_MODE_ITEM_POWER_LEVEL";
const KEYSTONE_RESILIENT_LEVEL_KEY: &str = "RESILIENT_KEY_LEVEL";
const KEYSTONE_AFFIX_HEADING_KEY: &str = "CHALLENGE_MODE_DUNGEON_MODIFIERS";

pub struct KeystoneTooltipPlan {
    title: String,
    power_level: String,
    pub resilient_level: Option<String>,
    modifier_heading: Option<String>,
    affix_modifier_ids: [Option<u32>; 4],
}

pub type GetterFn = fn(&mut LuaState) -> LuaResult<u32>;

pub fn register_getters(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    getters: &[(&'static str, GetterFn)],
) -> LuaResult<()> {
    for (name, getter) in getters {
        table_set_rust_fn_static(state, namespace, name, *getter)?;
    }
    Ok(())
}

pub fn cleansing_item_interaction_tooltip(
    state: &mut LuaState,
    input: &ItemInteractionTooltipInput,
) -> LuaResult<Option<Val>> {
    if input.cleansing_rows.is_empty() || !item_interaction_source_is_owned(state, input) {
        return Ok(None);
    }
    Ok(Some(build_item_interaction_cleansing_tooltip(
        state,
        &input.cleansing_rows,
    )))
}

pub fn item_interaction_source_is_owned(
    state: &LuaState,
    input: &ItemInteractionTooltipInput,
) -> bool {
    if let Some(item_id) = input.selected_item_id {
        return borrow_state(state).is_ok_and(|sim| sim.item_info(item_id).is_some());
    }
    input
        .selected_item_guid
        .as_deref()
        .is_some_and(|guid| item_for_owned_guid(state, guid).is_some())
}

pub fn empty_item_interaction_tooltip(state: &mut LuaState) -> Val {
    let saved_top = state.top;
    let tooltip = create_table(state);
    state.push(tooltip);
    let lines = create_table(state);
    table_set(state, tooltip, "lines", lines);
    state.top = saved_top;
    tooltip
}

pub fn lfg_reward_profile_enabled() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub fn lfg_tooltip_reward(
    state: &LuaState,
    dungeon_id: i32,
    reward_index: i32,
    shortage_tier: Option<u8>,
) -> Option<crate::lua_api::state::LfgTooltipReward> {
    let index = usize::try_from(reward_index.wrapping_sub(1)).ok()?;
    let sim = crate::lua_api::methods::borrow_state(state).ok()?;
    if !sim.lfg_tooltip_rewards_ready {
        return None;
    }
    let dungeon = sim
        .lfd_dungeons
        .iter()
        .find(|dungeon| dungeon.dungeon_id == dungeon_id)?;
    let group = sim.lfg_tooltip_reward_groups.iter().find(|group| {
        group.dungeon_id == dungeon.dungeon_id && group.dungeon_type_id == dungeon.type_id
    })?;
    let rewards = match shortage_tier {
        Some(tier) => group.shortage_rewards.get(usize::from(tier))?,
        None => &group.rewards,
    };
    rewards.get(index).cloned()
}

pub fn first_possession_spell_id(state: &LuaState) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    Ok(match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => sim.possession_spell_id,
        // GetPossessInfo(1) reads this slot on Forever, not the Retail writer.
        #[cfg(feature = "client-wowforever")]
        ClientProfile::WowForever => sim.action_bar_state.possess_slots[0]
            .as_ref()
            .map(|slot| slot.spell_id),
        _ => None,
    })
}

// VERIFIED (private-tooltip318-20261212/answer.md:12-13, Forever 70707
// + Retail corroboration): owned-inventory search; multiple owned copies
// publish whatever the single inventory search returns. Native first-match
// order inside the callee is UNKNOWN (answer.md:12-14); INFERRED lowest
// (bag, slot) selection, consistent with `quest_item_presentation`. The
// VERIFIED flags&0x20000 4-candidate fallback needs quest-record
// flags/primary rejection the legacy supplied-ID path does not carry;
// that path is a recorded gap. The cache-record path in
// `find_quest_special_item_object` already carries
// `has_candidate_items`/`candidate_item_ids`.
pub fn find_owned_quest_item(
    sim: &crate::lua_api::state::SimState,
    id: u32,
) -> Option<crate::c_api::quest_special_item::QuestSpecialItemObject> {
    let (&(bag, slot), _) = sim
        .bag_items
        .iter()
        .filter(|(_, item)| item.item_id == id)
        .min_by_key(|(location, _)| *location)?;
    Some(crate::c_api::quest_special_item::QuestSpecialItemObject {
        item_id: id,
        bag,
        slot,
    })
}

// Retail docs:833; INFERRED Forever from its declared getter input shape.
// NON-NATIVE snapshot model (gap): VERIFIED
// (private-tooltip318-20261212/answer.md:18) native rows are built from
// live party quest-progress state (party session + player list); no
// host-supplied rows are read beyond the 3 args. The simulator has no
// live party quest-progress model, so it reads the host-supplied
// snapshot below. Do not treat snapshot publication as native parity.
pub fn publish_quest_party_progress(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = tooltip_getter_args::signed(state, 1, QUEST_PARTY_USAGE)?;
    let omit_title = tooltip_getter_args::optional_bool(state, 2, QUEST_PARTY_USAGE)?;
    let ignore_active_player = tooltip_getter_args::optional_bool(state, 3, QUEST_PARTY_USAGE)?;
    if !ACTIVE.shares_retail_12_api() {
        return no_values();
    }
    let snapshot = borrow_state(state)?
        .quest_log_entries
        .party_progress
        .get(&quest_id)
        .cloned();
    let Some(snapshot) = snapshot else {
        return no_values();
    };
    let Some(data) = build_quest_party_progress_tooltip(
        state,
        quest_id,
        omit_title,
        ignore_active_player,
        &snapshot,
    )?
    else {
        return no_values();
    };
    state.push(data);
    Ok(1)
}

pub fn has_unsupported_runeforge_customization(state: &mut LuaState) -> LuaResult<bool> {
    let power_id = match stack_val(state, 3) {
        Val::Nil => None,
        _ => Some(tooltip_getter_args::signed(state, 3, RUNEFORGE_USAGE)?),
    };
    let modifiers = match tooltip_getter_args::allowed_when_untainted(
        state,
        4,
        "C_TooltipInfo.GetRuneforgeResultItem",
    )? {
        Val::Nil => false,
        Val::Table(_) => true,
        _ => return Err(rilua::runtime_error(RUNEFORGE_USAGE)),
    };
    Ok(power_id.is_some() || modifiers)
}

pub fn selected_keystone(
    state: &LuaState,
) -> LuaResult<Option<(String, Option<u32>, Option<SlottedKeystoneTooltipInput>)>> {
    let sim = borrow_state(state)?;
    let Some(guid) = sim.keystone.selected_guid.clone() else {
        return Ok(None);
    };
    Ok(Some((
        guid,
        sim.keystone.selected_item_id,
        sim.keystone.slotted_tooltip_input.clone(),
    )))
}

pub fn append_selected_keystone_rows(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    input: Option<SlottedKeystoneTooltipInput>,
) -> LuaResult<()> {
    if !keystone_item_matches(item) {
        return Ok(());
    }
    let modifiers = selected_keystone_modifiers(state, item_id)?;
    let Some(input) = selected_keystone_tooltip_input(state, input, &modifiers)? else {
        return Ok(());
    };
    let saved_top = state.top;
    state.push(tooltip);
    // INFERRED (R88z): append after common item rows; only keystone-row order is proved.
    let result = append_slotted_keystone_rows(state, tooltip, item.quality, &input, &modifiers);
    state.top = saved_top;
    result
}

// INFERRED: the selected challenge ID is also the key of supplied map UI info.
// Explicit tooltip observations retain their native missing-record semantics.
fn selected_keystone_tooltip_input(
    state: &LuaState,
    input: Option<SlottedKeystoneTooltipInput>,
    modifiers: &[(u32, u32)],
) -> LuaResult<Option<SlottedKeystoneTooltipInput>> {
    if input.is_some() {
        return Ok(input);
    }
    let Some(map_id) = first_item_modifier(modifiers, KEYSTONE_MAP_MODIFIER_TYPE) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let Some(name) = i32::try_from(map_id)
        .ok()
        .and_then(|id| sim.challenge_run.maps.get(&id))
    else {
        return Ok(None);
    };
    let mut input = SlottedKeystoneTooltipInput::default();
    input.map_names.insert(map_id, Some(name.name.clone()));
    Ok(Some(input))
}

fn selected_keystone_modifiers(state: &LuaState, item_id: u32) -> LuaResult<Vec<(u32, u32)>> {
    let sim = borrow_state(state)?;
    let Some(location) = sim.keystone.selected_location else {
        return Ok(Vec::new());
    };
    Ok(sim
        .keystone
        .item_modifiers
        .get(&location)
        .filter(|(candidate_id, _)| *candidate_id == item_id)
        .map(|(_, modifiers)| modifiers.clone())
        .unwrap_or_default())
}

fn append_slotted_keystone_rows(
    state: &mut LuaState,
    tooltip: Val,
    item_quality: u8,
    input: &SlottedKeystoneTooltipInput,
    modifiers: &[(u32, u32)],
) -> LuaResult<()> {
    let Some(plan) = build_slotted_keystone_plan(state, input, modifiers)? else {
        return Ok(());
    };
    let Some(normal_color) = named_color(state, "NORMAL_FONT_COLOR") else {
        return Ok(());
    };
    append_keystone_title_and_level_rows(state, tooltip, item_quality, normal_color, &plan);
    append_keystone_affix_rows(state, tooltip, &plan, |id| {
        input.affix_names.get(&id).and_then(Option::as_deref)
    })
}

fn build_slotted_keystone_plan(
    state: &mut LuaState,
    input: &SlottedKeystoneTooltipInput,
    modifiers: &[(u32, u32)],
) -> LuaResult<Option<KeystoneTooltipPlan>> {
    let Some(title) = selected_keystone_title(state, input, modifiers)? else {
        return Ok(None);
    };
    let level = first_item_modifier(modifiers, KEYSTONE_LEVEL_MODIFIER_TYPE).unwrap_or(0);
    let Some(power_level) = format_global_integer(state, KEYSTONE_POWER_LEVEL_KEY, level)? else {
        return Ok(None);
    };
    build_slotted_keystone_plan_tail(state, title, power_level, input, level, modifiers)
}

pub fn replace_linked_keystone_header(
    state: &mut LuaState,
    tooltip: Val,
    plan: &KeystoneTooltipPlan,
) {
    let Val::Table(lines) = table_get(state, tooltip, "lines") else {
        return;
    };
    let Some(lines) = state.gc.tables.get(lines) else {
        return;
    };
    let (title, level) = (lines.get_int(1), lines.get_int(2));
    for (line, text) in [(title, &plan.title), (level, &plan.power_level)] {
        let value = create_string(state, text);
        table_set(state, line, "leftText", value);
    }
}

pub fn build_linked_keystone_plan(
    state: &mut LuaState,
    link: &KeystoneLink,
) -> LuaResult<Option<KeystoneTooltipPlan>> {
    let map_name = challenge_map_name(state, link.challenge_map_id)?;
    let Some(title) = format_keystone_title(state, map_name.as_deref())? else {
        return Ok(None);
    };
    let Some(power_level) = format_global_integer(state, KEYSTONE_POWER_LEVEL_KEY, link.level)?
    else {
        return Ok(None);
    };
    let resilient_level = format_resilient_level(state, link.resilient_level)?;
    let affix_modifier_ids = link.affix_ids.map(|id| (id != 0).then_some(id));
    let modifier_heading = build_affix_heading(state, &affix_modifier_ids)?;
    Ok(Some(KeystoneTooltipPlan {
        title,
        power_level,
        resilient_level,
        modifier_heading,
        affix_modifier_ids,
    }))
}

fn challenge_map_name(state: &LuaState, map_id: u32) -> LuaResult<Option<String>> {
    let sim = borrow_state(state)?;
    let map = i32::try_from(map_id)
        .ok()
        .and_then(|id| sim.challenge_run.maps.get(&id));
    Ok(map.map(|entry| entry.name.clone()))
}

pub fn keystone_item_matches(item: &ItemInfo) -> bool {
    // INFERRED (R88z.z1): ItemInfo.item_class/item_subclass map to native class selectors.
    item.item_class == Some(KEYSTONE_ITEM_CLASS_ID as u8)
        && item.item_subclass == Some(KEYSTONE_ITEM_SUBCLASS_ID as u8)
}

fn selected_keystone_title(
    state: &mut LuaState,
    input: &SlottedKeystoneTooltipInput,
    modifiers: &[(u32, u32)],
) -> LuaResult<Option<String>> {
    let map_id = first_item_modifier(modifiers, KEYSTONE_MAP_MODIFIER_TYPE)
        .unwrap_or(KEYSTONE_MAP_MODIFIER_DEFAULT);
    let Some(map_record) = input.map_names.get(&map_id) else {
        return Ok(None);
    };
    format_keystone_title(state, map_record.as_deref())
}

fn build_slotted_keystone_plan_tail(
    state: &mut LuaState,
    title: String,
    power_level: String,
    input: &SlottedKeystoneTooltipInput,
    level: u32,
    modifiers: &[(u32, u32)],
) -> LuaResult<Option<KeystoneTooltipPlan>> {
    let resilient_level = build_resilient_level_text(state, input, level)?;
    let affix_modifier_ids = KEYSTONE_AFFIX_MODIFIER_TYPES
        .map(|modifier_type| first_item_modifier(modifiers, modifier_type));
    let modifier_heading = build_affix_heading(state, &affix_modifier_ids)?;
    Ok(Some(KeystoneTooltipPlan {
        title,
        power_level,
        resilient_level,
        modifier_heading,
        affix_modifier_ids,
    }))
}

fn format_keystone_title(
    state: &mut LuaState,
    map_name: Option<&str>,
) -> LuaResult<Option<String>> {
    if let Some(map_name) = map_name {
        if global_text(state, KEYSTONE_MAP_TITLE_KEY).is_none() {
            return Ok(None);
        }
        return format_global_text(state, KEYSTONE_MAP_TITLE_KEY, map_name).map(Some);
    }
    let Some(generic_title) = global_text(state, KEYSTONE_GENERIC_TITLE_KEY) else {
        return Ok(None);
    };
    let generic_title = create_string(state, &generic_title);
    format_with_one_argument(state, "%s", generic_title)
}

fn format_global_integer(state: &mut LuaState, key: &str, value: u32) -> LuaResult<Option<String>> {
    let Some(template) = global_text(state, key) else {
        return Ok(None);
    };
    format_with_one_argument(state, &template, Val::Num(f64::from(value)))
}

fn format_with_one_argument(
    state: &mut LuaState,
    template: &str,
    argument: Val,
) -> LuaResult<Option<String>> {
    let formatter = crate::c_api::global_val(state, "format");
    let template = create_string(state, template);
    let formatted = call_function_state(state, formatter, &[template, argument])?;
    Ok(val_to_string(state, formatted))
}

fn build_resilient_level_text(
    state: &mut LuaState,
    input: &SlottedKeystoneTooltipInput,
    keystone_level: u32,
) -> LuaResult<Option<String>> {
    format_resilient_level(state, resilient_keystone_level(input, keystone_level))
}

fn format_resilient_level(state: &mut LuaState, level: u32) -> LuaResult<Option<String>> {
    if level == 0 {
        return Ok(None);
    }
    format_global_integer(state, KEYSTONE_RESILIENT_LEVEL_KEY, level)
}

fn resilient_keystone_level(input: &SlottedKeystoneTooltipInput, keystone_level: u32) -> u32 {
    let Some(active_guid) = input.active_player_guid.as_deref() else {
        return 0;
    };
    if input.associated_player_guid.as_deref() != Some(active_guid) {
        return 0;
    }
    let Some(display_season_id) = input.display_season_id else {
        return 0;
    };
    let mut resilient_level = 0;
    for floor in input
        .key_floors
        .iter()
        .filter(|floor| floor.display_season_id == display_season_id)
    {
        if floor.key_floor > keystone_level {
            break;
        }
        if input
            .player_condition_results
            .get(&floor.player_condition_id)
            == Some(&true)
        {
            resilient_level = floor.key_floor;
        }
    }
    resilient_level
}

fn build_affix_heading(
    state: &mut LuaState,
    affix_modifier_ids: &[Option<u32>; 4],
) -> LuaResult<Option<String>> {
    let has_affix = affix_modifier_ids
        .iter()
        .flatten()
        .any(|affix_id| *affix_id != 0);
    if !has_affix {
        return Ok(None);
    }
    Ok(global_text(state, KEYSTONE_AFFIX_HEADING_KEY))
}

fn append_keystone_title_and_level_rows(
    state: &mut LuaState,
    tooltip: Val,
    item_quality: u8,
    normal_color: (f64, f64, f64),
    plan: &KeystoneTooltipPlan,
) {
    // INFERRED (R88z): source title color and line quality from ItemInfo.quality.
    append_keystone_row(
        state,
        tooltip,
        &plan.title,
        item_quality_color(item_quality),
        Some(item_quality),
    );
    append_keystone_row(state, tooltip, &plan.power_level, normal_color, None);
    if let Some(text) = plan.resilient_level.as_deref() {
        append_keystone_row(state, tooltip, text, normal_color, None);
    }
}

pub fn append_keystone_affix_rows<'a>(
    state: &mut LuaState,
    tooltip: Val,
    plan: &KeystoneTooltipPlan,
    affix_name: impl Fn(u32) -> Option<&'a str>,
) -> LuaResult<()> {
    let Some(heading) = plan.modifier_heading.as_deref() else {
        return Ok(());
    };
    let Some(heading_color) = named_color(state, "HIGHLIGHT_FONT_COLOR") else {
        return Ok(());
    };
    append_keystone_row(state, tooltip, heading, heading_color, None);
    let Some(affix_color) = named_color(state, "FRIENDLY_STATUS_COLOR") else {
        return Ok(());
    };
    let ids = plan.affix_modifier_ids.into_iter().flatten();
    for id in ids.filter(|&id| id != 0) {
        let Some(name) = affix_name(id) else {
            continue;
        };
        let name = create_string(state, name);
        if let Some(text) = format_with_one_argument(state, "  %s", name)? {
            append_keystone_row(state, tooltip, &text, affix_color, None);
        }
    }
    Ok(())
}

pub fn append_keystone_row(
    state: &mut LuaState,
    tooltip: Val,
    text: &str,
    color: (f64, f64, f64),
    quality: Option<u8>,
) {
    let line = append_line(state, tooltip, 0.0, text, Some(color));
    if let Some(quality) = quality {
        table_set(state, line, "quality", Val::Num(f64::from(quality)));
    }
}

fn first_item_modifier(modifiers: &[(u32, u32)], modifier_type: u32) -> Option<u32> {
    modifiers
        .iter()
        .find(|(kind, _)| *kind == modifier_type)
        .map(|(_, value)| *value)
}

pub fn selected_keystone_item(
    state: &LuaState,
    guid: &str,
    selected_item_id: Option<u32>,
) -> Option<(u32, ItemInfo)> {
    let Some(item_id) = selected_item_id else {
        let (item_id, item) = item_for_owned_guid(state, guid)?;
        return Some((item_id, item.clone()));
    };
    let (_, _, guid_item_id) = crate::c_api::item_spell::parse_item_guid(guid)?;
    if guid_item_id != item_id {
        return None;
    }
    let item = borrow_state(state).ok()?.item_info(item_id)?.clone();
    Some((item_id, item))
}

pub fn quest_cache_lookup_for_index(state: &LuaState, quest_index: i32) -> Option<(i32, bool)> {
    let sim = borrow_state(state).ok()?;
    let inputs = &sim.quest_log_entries.quest_special_item_inputs;
    let quest_id = *inputs.quest_ids_by_log_index.get(&quest_index)?;
    let record_exists = inputs.cached_quest_records.contains_key(&quest_id);
    let not_ready = record_exists && inputs.not_ready_cache_records.contains(&quest_id);
    Some((quest_id, not_ready))
}

pub fn find_quest_special_item_object(
    state: &LuaState,
    quest_id: i32,
) -> Option<crate::c_api::quest_special_item::QuestSpecialItemObject> {
    let sim = borrow_state(state).ok()?;
    let inputs = &sim.quest_log_entries.quest_special_item_inputs;
    let cache_record = inputs.cached_quest_records.get(&quest_id)?;
    let selected_object = *inputs.selected_item_objects.get(&quest_id)?;
    let primary_id_matches = cache_record.special_item_id == Some(selected_object.item_id)
        && selected_object.item_id != 0;
    let candidate_id_matches = cache_record.has_candidate_items
        && cache_record
            .candidate_item_ids
            .contains(&Some(selected_object.item_id));
    (primary_id_matches || candidate_id_matches).then_some(selected_object)
}

pub fn item_for_owned_guid(state: &LuaState, guid: &str) -> Option<(u32, &'static ItemInfo)> {
    let (bag, slot, item_id) = crate::c_api::item_spell::parse_item_guid(guid)?;
    let sim = borrow_state(state).ok()?;
    let owned = sim.bag_items.get(&(bag, slot))?;
    if owned.item_id != item_id
        || crate::c_api::item_spell::item_guid_for_bag_slot(bag, slot, item_id) != guid
    {
        return None;
    }
    Some((item_id, sim.item_info(item_id)?))
}

pub fn no_values() -> LuaResult<u32> {
    crate::c_api::tooltip_data::unknown_getter_failure()
}
