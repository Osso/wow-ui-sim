//! INFERRED: rated and brawl reward offers come from the supplied queue reward cache.
//! The pinned PvpInfoDocumentation.lua defines the result tuples and shortage record.

use super::reward_cache::{PvpRewardCache, push_currencies, push_items};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct RatedRewards {
    arena: BTreeMap<i32, RewardOffer>,
    training_ground_bg: RewardOffer,
    training_ground_arena: RewardOffer,
    rated_bg: RewardOffer,
    solo_shuffle: RewardOffer,
    solo_rbg: RewardOffer,
    brawls: BTreeMap<i32, BrawlOffer>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct RewardOffer {
    reward: PvpRewardCache,
    role_shortage: Option<RoleShortage>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BrawlOffer {
    offer: RewardOffer,
    has_won: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RoleShortage {
    valid_roles: Vec<String>,
    #[serde(rename = "rewardSpellID")]
    reward_spell_id: i32,
    #[serde(rename = "rewardItemID")]
    reward_item_id: i32,
}

/// Every client with documentation declares these two with the same results
/// (PvpInfoDocumentation.lua: Mists 52, 214; Era and Anniversary 61, 223).
pub(super) fn register_rated_queues(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetRatedBGRewards", rated_bg)?;
    table_set_rust_fn_static(state, ns, "GetArenaRewards", arena)
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in [
        ("GetRatedSoloShuffleRewards", solo_shuffle as rilua::RustFn),
        ("GetRatedSoloRBGRewards", solo_rbg),
        ("GetBrawlRewards", brawl),
    ] {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    Ok(())
}

pub(super) fn register_additional(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetRandomTrainingGroundBGRewards", training_bg)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetRandomTrainingGroundArenaRewards",
        training_arena,
    )
}

fn arena(state: &mut LuaState) -> LuaResult<u32> {
    let size = i32::from_stack(state, 1)?;
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .arena
        .get(&size)
        .cloned();
    let Some(offer) = offer else { return Ok(0) };
    push_offer(state, &offer)
}

fn training_bg(state: &mut LuaState) -> LuaResult<u32> {
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .training_ground_bg
        .clone();
    push_offer(state, &offer)
}

fn training_arena(state: &mut LuaState) -> LuaResult<u32> {
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .training_ground_arena
        .clone();
    push_offer(state, &offer)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRatedPvpRewards", set_rewards)
}

fn set_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rewards = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetRatedPvpRewards: {error}")))?;
    borrow_state_mut(state)?.pvp_reward_caches.rated = rewards;
    Ok(0)
}

fn rated_bg(state: &mut LuaState) -> LuaResult<u32> {
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .rated_bg
        .clone();
    push_offer(state, &offer)
}

fn solo_shuffle(state: &mut LuaState) -> LuaResult<u32> {
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .solo_shuffle
        .clone();
    push_offer(state, &offer)
}

fn solo_rbg(state: &mut LuaState) -> LuaResult<u32> {
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .solo_rbg
        .clone();
    push_offer(state, &offer)
}

fn brawl(state: &mut LuaState) -> LuaResult<u32> {
    let brawl_type = i32::from_stack(state, 1)?;
    let offer = borrow_state(state)?
        .pvp_reward_caches
        .rated
        .brawls
        .get(&brawl_type)
        .cloned();
    let Some(offer) = offer else { return Ok(0) };
    push_offer(state, &offer.offer)?;
    state.push(Val::Bool(offer.has_won));
    Ok(6)
}

fn push_offer(state: &mut LuaState, offer: &RewardOffer) -> LuaResult<u32> {
    let cache = &offer.reward;
    state.push(Val::Num(cache.honor as f64));
    state.push(Val::Num(cache.experience as f64));
    push_items(state, &cache.items);
    push_currencies(state, &cache.currencies);
    if let Some(shortage) = &offer.role_shortage {
        push_shortage(state, shortage);
    } else {
        state.push(Val::Nil);
    }
    Ok(5)
}

fn push_shortage(state: &mut LuaState, shortage: &RoleShortage) {
    let row = create_table(state);
    state.push(row);
    let roles = create_table(state);
    table_set(state, row, "validRoles", roles);
    let Val::Table(roles) = roles else {
        unreachable!()
    };
    for (index, role) in shortage.valid_roles.iter().enumerate() {
        let role = create_string(state, role);
        table_set_num(state, roles, (index + 1) as f64, role);
    }
    table_set(
        state,
        row,
        "rewardSpellID",
        Val::Num(shortage.reward_spell_id.into()),
    );
    table_set(
        state,
        row,
        "rewardItemID",
        Val::Num(shortage.reward_item_id.into()),
    );
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn rated_and_brawl_rewards_follow_separate_offers() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetRatedPvpRewards([[{"ratedBg":{"reward":{"honor":15,"experience":5}},"soloShuffle":{"reward":{"honor":22}},"soloRbg":{"reward":{"honor":33}},"brawls":{"1":{"offer":{"reward":{"honor":44,"currencies":[{"id":1602,"quantity":9}]}},"hasWon":true},"2":{"offer":{"reward":{"honor":55,"items":[{"id":450,"name":"Reward","texture":132000,"quantity":2}]},"roleShortage":{"validRoles":["HEALER"],"rewardSpellID":123,"rewardItemID":450}},"hasWon":false}}}]])
        local h,x = C_PvP.GetRatedBGRewards(); assert(h == 15 and x == 5)
        assert(C_PvP.GetRatedSoloShuffleRewards() == 22)
        assert(C_PvP.GetRatedSoloRBGRewards() == 33)
        local h,_,_,c,s,w = C_PvP.GetBrawlRewards(Enum.BrawlType.Battleground)
        assert(h == 44 and c[1].id == 1602 and c[1].quantity == 9 and not s and w)
        local h,_,i,_,s,w = C_PvP.GetBrawlRewards(Enum.BrawlType.Arena)
        assert(h == 55 and i[1].id == 450 and i[1].quantity == 2 and not w)
        assert(s.validRoles[1] == "HEALER" and s.rewardSpellID == 123 and s.rewardItemID == 450)
        assert(select('#', C_PvP.GetBrawlRewards(Enum.BrawlType.LFG)) == 0)
        A_Admin.SetRatedPvpRewards('{"ratedBg":{"reward":{"honor":95}},"soloShuffle":{"reward":{"honor":82}},"soloRbg":{"reward":{"honor":73}}}')
        assert(C_PvP.GetRatedBGRewards() == 95)
        assert(C_PvP.GetRatedSoloShuffleRewards() == 82)
        assert(C_PvP.GetRatedSoloRBGRewards() == 73)
    "#).unwrap();
}
