//! `C_DelvesUI` probe surface for delves startup widgets and tests.

use super::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{create_string, create_table, registry_get, registry_set, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::friendships::{Companion, companion};

const ACTIVE_TIER_REGISTRY_KEY: &str = "__wow_C_DelvesUI_active_tier";
const DEFAULT_ACTIVE_TIER: i32 = 4;
const WORLD_TIER_NORMAL: f64 = 1.0;
const DELVE_HEADER: &str = "Fungal Folly";
const DELVE_DESCRIPTION: &str = "The Fungal Folly winds deeper with every tier.";
const DELVE_ENTRANCE_MAP_ID: i32 = 2339;
const LOCKED_TIER_REASON: &str = "Complete Tier 4 to unlock this delve tier.";
const UNKNOWN_TIER_REASON: &str = "Unknown tier";
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const DELVE_ITEM_REWARD_ID: i32 = 228361;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const DELVE_CURRENCY_REWARD_ID: i32 = 2815;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const TIER_REWARD_ITEM: i32 = 0;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const TIER_REWARD_CURRENCY: i32 = 1;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const DEFAULT_ITEM_CREATION_CONTEXT: i32 = 0;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const COMPANION_ID: f64 = 4401.0;
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const COMPANION_FACTION_ID: f64 = 2507.0;

pub fn register_delves_ui_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_DelvesUI")?;
    for &(name, func) in METHODS {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    #[cfg(feature = "lair-state-queries")]
    for (name, func) in LAIR_METHODS {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    // Forever 70707 DelvesUIDocumentation.lua:323.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        ns,
        "GetTieredEntranceType",
        crate::c_api::c_delves_entrance::get_tiered_entrance_type,
    )?;
    store_active_tier(state, DEFAULT_ACTIVE_TIER);
    Ok(())
}

const METHODS: &[(&str, rilua::vm::closure::RustFn)] = &[
    ("GetActiveDelveTier", get_active_delve_tier),
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    (
        "GetCompanionInfoForActivePlayer",
        get_companion_info_for_active_player,
    ),
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    ("GetFactionForCompanion", get_faction_for_companion),
    (
        "GetCreatureDisplayInfoForCompanion",
        get_creature_display_info_for_companion,
    ),
    ("GetCurioLink", get_curio_link),
    ("GetCurioNodeForCompanion", get_curio_node_for_companion),
    (
        "GetCurioRarityByTraitCondAccountElementID",
        get_curio_rarity_by_trait_cond_account_element_id,
    ),
    (
        "GetCurrentDelvesSeasonNumber",
        get_current_delves_season_number,
    ),
    (
        "GetDelveEntranceBackgroundWidgetSetID",
        get_delve_entrance_background_widget_set_id,
    ),
    (
        "GetDelveEntranceDescriptionString",
        get_delve_entrance_description_string,
    ),
    (
        "GetDelveEntranceHeaderString",
        get_delve_entrance_header_string,
    ),
    (
        "GetDelveEntranceTitleString",
        get_delve_entrance_title_string,
    ),
    ("GetDelveEntranceMapID", get_delve_entrance_map_id),
    ("GetDelveEntranceTiers", get_delve_entrance_tiers),
    ("GetDelvesMinRequiredLevel", get_delves_min_required_level),
    ("GetFlavorNodeForCompanion", get_flavor_node_for_companion),
    (
        "GetFlavorNodeNameForCompanion",
        get_flavor_node_name_for_companion,
    ),
    ("GetPlayerCompanionPDEID", get_player_companion_pde_id),
    ("GetRoleNodeForCompanion", get_role_node_for_companion),
    ("GetRoleSubtreeForCompanion", get_role_subtree_for_companion),
    (
        "GetTieredEntranceOptionalAffixTraitTreeID",
        crate::c_api::c_delves_entrance::get_affix_tree,
    ),
    ("GetTieredEntrancePDEID", get_tiered_entrance_pde_id),
    ("GetTraitTreeForCompanion", get_trait_tree_for_companion),
    ("GetUnseenCuriosBySlotType", get_unseen_curios_by_slot_type),
    (
        "GetWorldTierDifficultyForActivePlayer",
        get_world_tier_difficulty_for_active_player,
    ),
    ("HasActiveDelve", has_active_delve),
    ("IsDelveEntranceTierEnabled", is_delve_entrance_tier_enabled),
    (
        "RequestPartyEligibilityForDelveTiers",
        request_party_eligibility_for_delve_tiers,
    ),
    ("SaveSeenCuriosBySlotType", save_seen_curios_by_slot_type),
    ("SelectDelveEntranceTier", select_delve_entrance_tier),
];

fn get_active_delve_tier(state: &mut LuaState) -> LuaResult<u32> {
    let active_tier = load_active_tier(state);
    push_tier_info(state, active_tier);
    Ok(1)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn get_companion_info_for_active_player(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(COMPANION_ID));
    Ok(1)
}

/// The companion of the argument, or the present one without it.
fn companion_argument(state: &LuaState, index: i32) -> LuaResult<Option<&'static Companion>> {
    let id = Option::<u32>::from_stack(state, index)?;
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let catalog = &sim.scenario_observations.interaction_catalog;
    Ok(id.or(catalog.current_companion_id).and_then(companion))
}

/// The only node of a companion tree that selects a subtree.
fn role_node(row: &Companion) -> u32 {
    const SUBTREE_SELECTION: u32 = 3;
    let tree = crate::traits::TRAIT_TREE_DB.get(&row.trait_tree);
    let nodes = tree.map_or(&[][..], |tree| tree.node_ids);
    let selects = |id: &&u32| {
        let node = crate::traits::TRAIT_NODE_DB.get(*id);
        node.is_some_and(|node| node.node_type as u32 == SUBTREE_SELECTION)
    };
    nodes.iter().find(selects).copied().unwrap_or_default()
}

fn get_creature_display_info_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let row = companion_argument(state, 1)?;
    state.push(Val::Num(row.map_or(0.0, |row| f64::from(row.display))));
    Ok(1)
}

fn get_curio_link(state: &mut LuaState) -> LuaResult<u32> {
    let rarity = crate::lua_bridge::stack_val(state, 2);
    if rilua::table_security::is_secret_value(state, rarity) {
        return Err(rilua::runtime_error(
            "C_DelvesUI.GetCurioLink: argument 2 is NeverSecret",
        ));
    }
    // INFERRED strict u32 rarity representation; no native enum membership claim.
    let rarity = match rarity {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && number >= 0.0
                && number <= u32::MAX as f64 =>
        {
            number as u32
        }
        _ => {
            return Err(rilua::runtime_error(
                "C_DelvesUI.GetCurioLink: rarity must be a finite integral u32 number",
            ));
        }
    };
    // INFERRED public-only identifier permissions inherited from the shared reader.
    let spell_id = crate::c_api::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_DelvesUI.GetCurioLink",
    )?;
    let link = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        spell_id.and_then(|id| sim.curio_links.get(&(id, rarity)).cloned())
    };
    // INFERRED miss error: the cached declaration requires a nonnil link.
    let link = link.ok_or_else(|| {
        rilua::runtime_error("C_DelvesUI.GetCurioLink: no host-declared curio link")
    })?;
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

fn get_curio_node_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let kind = u32::from_stack(state, 1)? as usize;
    let row = companion_argument(state, 2)?;
    let id = row.and_then(|row| row.curio_nodes.get(kind));
    state.push(Val::Num(id.map_or(0.0, |&id| f64::from(id))));
    Ok(1)
}

fn get_curio_rarity_by_trait_cond_account_element_id(state: &mut LuaState) -> LuaResult<u32> {
    let _id = i32::from_stack(state, 1).unwrap_or_default();
    state.push(Val::Num(1.0));
    Ok(1)
}

fn get_current_delves_season_number(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1.0));
    Ok(1)
}

fn get_delve_entrance_background_widget_set_id(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-1-5")]
    let id = crate::lua_api::methods::borrow_state(state)?.delve_entrance_background_widget_set_id;
    #[cfg(not(feature = "retail-12-1-5"))]
    let id = 5501;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn get_delve_entrance_description_string(state: &mut LuaState) -> LuaResult<u32> {
    let description = create_string(state, DELVE_DESCRIPTION);
    state.push(description);
    Ok(1)
}

#[cfg(feature = "retail-12-0-7")]
fn get_delve_entrance_title_string(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_delves_entrance::get_title(state)
}

#[cfg(not(feature = "retail-12-0-7"))]
fn get_delve_entrance_title_string(state: &mut LuaState) -> LuaResult<u32> {
    get_delve_entrance_header_string(state)
}

fn get_delve_entrance_header_string(state: &mut LuaState) -> LuaResult<u32> {
    let header = create_string(state, DELVE_HEADER);
    state.push(header);
    Ok(1)
}

fn get_delve_entrance_map_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(DELVE_ENTRANCE_MAP_ID as f64));
    Ok(1)
}

fn get_delve_entrance_tiers(state: &mut LuaState) -> LuaResult<u32> {
    let tiers = create_table(state);
    for (idx, tier) in tier_rows().iter().enumerate() {
        let entry = build_tier_info(state, *tier);
        set_table_array(state, tiers, idx as i64 + 1, entry);
    }
    state.push(tiers);
    Ok(1)
}

fn get_delves_min_required_level(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(80.0));
    Ok(1)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn get_faction_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let _companion_id = f64::from_stack(state, 1).ok();
    state.push(Val::Num(COMPANION_FACTION_ID));
    Ok(1)
}

fn get_flavor_node_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let row = companion_argument(state, 1)?;
    state.push(Val::Num(row.map_or(0.0, |row| f64::from(row.flavor_node))));
    Ok(1)
}

fn get_flavor_node_name_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let row = companion_argument(state, 1)?;
    let name = create_string(state, row.map_or("", |row| row.flavor_name));
    state.push(name);
    Ok(1)
}

fn get_player_companion_pde_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = companion_argument(state, 1)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(row.data_element)));
    Ok(1)
}

fn get_role_node_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let row = companion_argument(state, 1)?;
    state.push(Val::Num(row.map_or(0.0, |row| f64::from(role_node(row)))));
    Ok(1)
}

fn get_role_subtree_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let kind = u32::from_stack(state, 1)? as usize;
    let row = companion_argument(state, 2)?;
    let id = row.and_then(|row| row.role_subtrees.get(kind));
    state.push(Val::Num(id.map_or(0.0, |&id| f64::from(id))));
    Ok(1)
}

fn get_tiered_entrance_pde_id(state: &mut LuaState) -> LuaResult<u32> {
    let pde_id = crate::lua_api::methods::borrow_state(state)?.tiered_entrance_pde_id;
    state.push(Val::Num(f64::from(pde_id)));
    Ok(1)
}

fn get_trait_tree_for_companion(state: &mut LuaState) -> LuaResult<u32> {
    let row = companion_argument(state, 1)?;
    state.push(Val::Num(row.map_or(0.0, |row| f64::from(row.trait_tree))));
    Ok(1)
}

fn get_unseen_curios_by_slot_type(state: &mut LuaState) -> LuaResult<u32> {
    let unseen = create_table(state);
    state.push(unseen);
    Ok(1)
}

fn get_world_tier_difficulty_for_active_player(state: &mut LuaState) -> LuaResult<u32> {
    let selected = crate::lua_api::methods::borrow_state(state)?
        .world
        .world_tier_difficulty;
    state.push(Val::Num(selected.map_or(WORLD_TIER_NORMAL, f64::from)));
    Ok(1)
}

fn has_active_delve(state: &mut LuaState) -> LuaResult<u32> {
    let active = crate::lua_api::methods::borrow_state(state)?.has_active_delve;
    state.push(Val::Bool(active));
    Ok(1)
}

#[cfg(feature = "lair-state-queries")]
const LAIR_METHODS: [(&str, rilua::vm::closure::RustFn); 3] = [
    ("HasActiveLair", has_active_lair),
    ("HasActiveLFGLair", has_active_lfg_lair),
    ("IsInLair", is_in_lair),
];

#[cfg(feature = "lair-state-queries")]
fn has_active_lair(state: &mut LuaState) -> LuaResult<u32> {
    let active = crate::lua_api::methods::borrow_state(state)?.has_active_lair;
    state.push(Val::Bool(active));
    Ok(1)
}

#[cfg(feature = "lair-state-queries")]
fn has_active_lfg_lair(state: &mut LuaState) -> LuaResult<u32> {
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let active = sim.has_active_lair && sim.active_lair_is_lfg;
    drop(sim);
    state.push(Val::Bool(active));
    Ok(1)
}

/// Every lair is a delve (Blizzard InstanceDifficulty.lua), so the player is in
/// the lair when the active delve they occupy is the party's active lair.
#[cfg(feature = "lair-state-queries")]
fn is_in_lair(state: &mut LuaState) -> LuaResult<u32> {
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let in_lair = sim.has_active_lair && sim.has_active_delve;
    drop(sim);
    state.push(Val::Bool(in_lair));
    Ok(1)
}

fn is_delve_entrance_tier_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let tier = i32::from_stack(state, 1).unwrap_or_default();
    if let Some(info) = tier_rows().iter().find(|info| info.tier == tier) {
        state.push(Val::Bool(info.unlocked));
        if info.unlocked {
            state.push(Val::Nil);
        } else {
            let reason = create_string(state, info.locked_reason.unwrap_or(LOCKED_TIER_REASON));
            state.push(reason);
        }
        return Ok(2);
    }
    state.push(Val::Bool(false));
    let reason = create_string(state, UNKNOWN_TIER_REASON);
    state.push(reason);
    Ok(2)
}

fn request_party_eligibility_for_delve_tiers(state: &mut LuaState) -> LuaResult<u32> {
    let map_id =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    // INFERRED i32 storage range; authenticate before validating or mutating.
    let map_id = match map_id {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && number >= i32::MIN as f64
                && number <= i32::MAX as f64 =>
        {
            number as i32
        }
        _ => {
            return Err(rilua::runtime_error(
                "C_DelvesUI.RequestPartyEligibilityForDelveTiers: mapID must be a finite integral i32 number",
            ));
        }
    };
    crate::lua_api::methods::borrow_state_mut(state)?.last_delve_eligibility_map_id = Some(map_id);
    Ok(0)
}

fn save_seen_curios_by_slot_type(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn select_delve_entrance_tier(state: &mut LuaState) -> LuaResult<u32> {
    let tier = i32::from_stack(state, 1).unwrap_or(DEFAULT_ACTIVE_TIER);
    if tier_rows().iter().any(|info| info.tier == tier) {
        store_active_tier(state, tier);
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[derive(Clone, Copy)]
struct TierRewardRow {
    id: i32,
    quantity: i32,
    reward_type: i32,
    context: i32,
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
const TIER_REWARDS: [TierRewardRow; 2] = [
    TierRewardRow {
        id: DELVE_ITEM_REWARD_ID,
        quantity: 1,
        reward_type: TIER_REWARD_ITEM,
        context: DEFAULT_ITEM_CREATION_CONTEXT,
    },
    TierRewardRow {
        id: DELVE_CURRENCY_REWARD_ID,
        quantity: 25,
        reward_type: TIER_REWARD_CURRENCY,
        context: DEFAULT_ITEM_CREATION_CONTEXT,
    },
];

#[derive(Clone, Copy)]
struct TierInfoRow {
    tier: i32,
    unlocked: bool,
    suggested_ilvl: i32,
    modifier_widget_set_id: i32,
    tier_description: &'static str,
    locked_reason: Option<&'static str>,
}

const TIER_ROWS: [TierInfoRow; 5] = [
    TierInfoRow {
        tier: 1,
        unlocked: true,
        suggested_ilvl: 571,
        modifier_widget_set_id: 4401,
        tier_description: "Tier 1",
        locked_reason: None,
    },
    TierInfoRow {
        tier: 2,
        unlocked: true,
        suggested_ilvl: 584,
        modifier_widget_set_id: 4402,
        tier_description: "Tier 2",
        locked_reason: None,
    },
    TierInfoRow {
        tier: 3,
        unlocked: true,
        suggested_ilvl: 597,
        modifier_widget_set_id: 4403,
        tier_description: "Tier 3",
        locked_reason: None,
    },
    TierInfoRow {
        tier: 4,
        unlocked: true,
        suggested_ilvl: 610,
        modifier_widget_set_id: 4404,
        tier_description: "Tier 4",
        locked_reason: None,
    },
    TierInfoRow {
        tier: 5,
        unlocked: false,
        suggested_ilvl: 623,
        modifier_widget_set_id: 4405,
        tier_description: "Tier 5",
        locked_reason: Some(LOCKED_TIER_REASON),
    },
];

fn tier_rows() -> [TierInfoRow; 5] {
    TIER_ROWS
}

fn push_tier_info(state: &mut LuaState, tier: i32) {
    let row = tier_rows()
        .into_iter()
        .find(|info| info.tier == tier)
        .unwrap_or(TierInfoRow {
            tier: DEFAULT_ACTIVE_TIER,
            unlocked: true,
            suggested_ilvl: 610,
            modifier_widget_set_id: 4404,
            tier_description: "Tier 4",
            locked_reason: None,
        });
    let tier_info = build_tier_info(state, row);
    state.push(tier_info);
}

fn build_tier_info(state: &mut LuaState, row: TierInfoRow) -> Val {
    let entry = create_table(state);
    table_set(state, entry, "tier", Val::Num(row.tier as f64));
    table_set(state, entry, "unlocked", Val::Bool(row.unlocked));
    table_set(
        state,
        entry,
        "suggestedILvl",
        Val::Num(row.suggested_ilvl as f64),
    );
    table_set(
        state,
        entry,
        "modifierUIWidgetSetID",
        Val::Num(row.modifier_widget_set_id as f64),
    );
    let tier_description = create_string(state, row.tier_description);
    table_set(state, entry, "tierDescription", tier_description);
    match row.locked_reason {
        Some(reason) => {
            let locked_reason = create_string(state, reason);
            table_set(state, entry, "lockedReason", locked_reason);
        }
        None => table_set(state, entry, "lockedReason", Val::Nil),
    }
    set_patch_12_1_tier_info_fields(state, entry);
    entry
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn set_patch_12_1_tier_info_fields(state: &mut LuaState, entry: Val) {
    let rewards = build_tier_rewards(state);
    table_set(state, entry, "rewards", rewards);
    // 0 = no tooltip override; the field is Nilable=false in cached docs.
    table_set(state, entry, "overrideTooltipSpellID", Val::Num(0.0));
    // Cached DelvesUIDocumentation.lua names this queueAsLFG (page: isLFG).
    table_set(state, entry, "queueAsLFG", Val::Bool(false));
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn build_tier_rewards(state: &mut LuaState) -> Val {
    let rewards = create_table(state);
    for (index, reward) in TIER_REWARDS.iter().enumerate() {
        let reward = build_tier_reward(state, *reward);
        set_table_array(state, rewards, index as i64 + 1, reward);
    }
    rewards
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn build_tier_reward(state: &mut LuaState, reward: TierRewardRow) -> Val {
    let entry = create_table(state);
    table_set(state, entry, "id", Val::Num(f64::from(reward.id)));
    table_set(
        state,
        entry,
        "quantity",
        Val::Num(f64::from(reward.quantity)),
    );
    table_set(
        state,
        entry,
        "rewardType",
        Val::Num(f64::from(reward.reward_type)),
    );
    table_set(state, entry, "context", Val::Num(f64::from(reward.context)));
    entry
}

#[cfg(not(any(feature = "retail-12-1-0", feature = "client-wowforever")))]
fn set_patch_12_1_tier_info_fields(_state: &mut LuaState, _entry: Val) {}

fn store_active_tier(state: &mut LuaState, tier: i32) {
    registry_set(state, ACTIVE_TIER_REGISTRY_KEY, Val::Num(tier as f64));
}

fn load_active_tier(state: &mut LuaState) -> i32 {
    match registry_get(state, ACTIVE_TIER_REGISTRY_KEY) {
        Val::Num(n) => n as i32,
        _ => DEFAULT_ACTIVE_TIER,
    }
}
