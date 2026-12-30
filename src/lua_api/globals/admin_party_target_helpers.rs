//! Private helpers shared between party/target admin setters in
//! `admin.rs`. Split out of `admin.rs` to keep that file under the
//! 750-line cap without disturbing the public `A_Admin.*` surface.

use crate::class_power::class_pool;
use crate::lua_api::game_data::{PARTY_MANA, PartyMember};
use crate::lua_api::globals::unit_api::{active_group_member_index, canonical_unit};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_input::TargetInfo;

/// Build a `TargetInfo` with default stats from admin-supplied unit
/// parameters. GUID is stamped with the subsecond clock so repeated
/// admin calls produce distinguishable GUIDs without requiring the
/// caller to supply one.
pub(super) fn make_target_info(
    unit_id: &str,
    name: &str,
    level: i32,
    class_index: i32,
    is_enemy: bool,
) -> TargetInfo {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let guid = if is_enemy {
        format!("Creature-0-0-0-0-0-{}", nanos % 1_000_000)
    } else {
        format!("Player-0000-{:08}", nanos % 100_000_000)
    };
    let pool = class_pool(class_index, (50_000, 100_000));
    TargetInfo {
        unit_id: unit_id.to_string(),
        name: name.to_string(),
        class_index,
        level,
        health: 100_000,
        health_max: 100_000,
        power: pool.current,
        power_max: pool.max,
        power_type: pool.power_type,
        power_type_name: pool.token.to_string(),
        is_player: !is_enemy,
        is_enemy,
        guid,
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        reaction: if is_enemy { 2 } else { 5 },
        has_vehicle_ui: false,
        interaction: Default::default(),
    }
}

/// Build a default `PartyMember` for padding when admin grows the
/// party beyond the seeded roster. `slot` is the one-based party slot; it
/// gives each member its own name, because group code keys members by name
/// (Wrath `FrameXML/SecureTemplates.lua:938-939`).
fn default_party_member(slot: usize) -> PartyMember {
    let name = format!("Member{slot}");
    PartyMember {
        raid_subgroup: None,
        map_position: None,
        faction_group: None,
        #[cfg(feature = "retail-12-1-5")]
        pvp: None,
        guid: crate::lua_api::game_data::guid_for_player_name(&name),
        name,
        name_cached: true,
        connected: true,
        race_index: None,
        class_index: 1,
        level: crate::client_profile::capped_character_level(80),
        health: 100_000,
        health_max: 100_000,
        power: 0,
        power_max: 100,
        power_type: 1,
        power_type_name: "RAGE".to_string(),
        dead_since: None,
        buffs: vec![],
        debuffs: vec![],
    }
}

// ── Targeting ────────────────────────────────────────────────────────────────

pub(super) fn set_target(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit(state, "target", |st, unit| {
        super::targeting_verbs::replace_target(st, Some(unit));
    })?;
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_TARGET_CHANGED", &[])?;
    Ok(0)
}

pub(super) fn clear_target(state: &mut LuaState) -> LuaResult<u32> {
    super::targeting_verbs::replace_target(&mut *borrow_state_mut(state)?, None);
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_TARGET_CHANGED", &[])?;
    Ok(0)
}

pub(super) fn set_focus(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit(state, "focus", |st, unit| {
        st.current_focus = Some(unit);
    })?;
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_FOCUS_CHANGED", &[])?;
    Ok(0)
}

fn set_selected_unit(
    state: &mut LuaState,
    unit_id: &'static str,
    assign_unit: impl FnOnce(&mut SimState, TargetInfo),
) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let level = i32::from_stack(state, 2)?;
    let class_index = i32::from_stack(state, 3)?;
    let is_enemy = bool::from_stack(state, 4)?;
    let unit = make_target_info(unit_id, &name, level, class_index, is_enemy);
    let mut st = borrow_state_mut(state)?;
    assign_unit(&mut st, unit);
    Ok(0)
}

pub(super) fn clear_focus(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.current_focus = None;
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_FOCUS_CHANGED", &[])?;
    Ok(0)
}

pub(super) fn set_target_interactable(state: &mut LuaState) -> LuaResult<u32> {
    let interactable = bool::from_stack(state, 1)?;
    if let Some(target) = borrow_state_mut(state)?.current_target.as_mut() {
        target.interaction.interactable = interactable;
    }
    Ok(0)
}

/// What a selection token names: the values of a unit have one place.
enum SelectedOwner {
    Player,
    Member(usize),
    Other,
}

fn selected_owner(state: &LuaState, token: &str) -> LuaResult<SelectedOwner> {
    let sim = borrow_state(state)?;
    Ok(match active_group_member_index(&sim, token) {
        Some(index) => SelectedOwner::Member(index),
        None if canonical_unit(&sim, token) == "player" => SelectedOwner::Player,
        None => SelectedOwner::Other,
    })
}

pub(super) fn set_target_power(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit_power(state, "target", |st| st.current_target.as_mut())
}

pub(super) fn set_focus_power(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit_power(state, "focus", |st| st.current_focus.as_mut())
}

fn set_selected_unit_power(
    state: &mut LuaState,
    token: &str,
    select_unit: impl for<'a> FnOnce(&'a mut SimState) -> Option<&'a mut TargetInfo>,
) -> LuaResult<u32> {
    let change = match selected_owner(state, token)? {
        SelectedOwner::Player => return super::admin::set_player_power(state),
        SelectedOwner::Member(index) => Some(update_member_power(state, index)?),
        SelectedOwner::Other => update_selected_unit_power(state, select_unit)?,
    };
    if let Some((power_type, max_changed)) = change {
        super::admin::dispatch_power_events(state, token, power_type, max_changed)?;
    }
    Ok(0)
}

fn update_member_power(state: &mut LuaState, index: usize) -> LuaResult<(i32, bool)> {
    let cur = i32::from_stack(state, 1)?;
    let max = i32::from_stack(state, 2)?;
    let power_type = Option::<i32>::from_stack(state, 3)?;
    let mut st = borrow_state_mut(state)?;
    let member = &mut st.party_members[index];
    let max_changed = member.power_max != max;
    member.power = cur;
    member.power_max = max;
    if let Some(pt) = power_type {
        member.power_type = pt;
    }
    Ok((member.power_type, max_changed))
}

fn update_selected_unit_power(
    state: &mut LuaState,
    select_unit: impl for<'a> FnOnce(&'a mut SimState) -> Option<&'a mut TargetInfo>,
) -> LuaResult<Option<(i32, bool)>> {
    let cur = i32::from_stack(state, 1)?;
    let max = i32::from_stack(state, 2)?;
    let power_type = Option::<i32>::from_stack(state, 3)?;
    let mut st = borrow_state_mut(state)?;
    Ok(select_unit(&mut st).map(|unit| {
        let max_changed = unit.power_max != max;
        unit.power = cur;
        unit.power_max = max;
        if let Some(pt) = power_type {
            unit.power_type = pt;
        }
        (unit.power_type, max_changed)
    }))
}

pub(super) fn set_target_type(state: &mut LuaState) -> LuaResult<u32> {
    let changed = update_selected_unit_type(state, |sim| sim.current_target.as_mut())?;
    let forever = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
    // INFERRED (R88h248): publish the supplied change without replacing the target.
    if forever && changed {
        let unit = crate::lua_api::methods::create_string(state, "target");
        super::state_backed_queries::dispatch_event_now(
            state,
            "UNIT_CLASSIFICATION_CHANGED",
            &[unit],
        )?;
    }
    Ok(0)
}

pub(super) fn set_focus_type(state: &mut LuaState) -> LuaResult<u32> {
    update_selected_unit_type(state, |sim| sim.current_focus.as_mut())?;
    Ok(0)
}

fn update_selected_unit_type(
    state: &mut LuaState,
    select_unit: impl for<'a> FnOnce(&'a mut SimState) -> Option<&'a mut TargetInfo>,
) -> LuaResult<bool> {
    let classification = Option::<String>::from_stack(state, 1)?;
    let creature_type = Option::<String>::from_stack(state, 2)?;
    let reaction = Option::<i32>::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(unit) = select_unit(&mut sim) else {
        return Ok(false);
    };
    if let Some(creature_type) = creature_type {
        unit.creature_type = creature_type;
    }
    if let Some(reaction) = reaction {
        unit.reaction = reaction;
    }
    Ok(classification.is_some_and(|classification| {
        let previous = std::mem::replace(&mut unit.classification, classification);
        previous != unit.classification
    }))
}

pub(super) fn set_target_health(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit_health(state, "target", |st| st.current_target.as_mut())
}

pub(super) fn set_focus_health(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit_health(state, "focus", |st| st.current_focus.as_mut())
}

fn set_selected_unit_health(
    state: &mut LuaState,
    token: &str,
    select_unit: impl for<'a> FnOnce(&'a mut SimState) -> Option<&'a mut TargetInfo>,
) -> LuaResult<u32> {
    let cur = i32::from_stack(state, 1)?;
    let max = i32::from_stack(state, 2)?;
    let owner = selected_owner(state, token)?;
    let changed = {
        let mut st = borrow_state_mut(state)?;
        let values = match owner {
            SelectedOwner::Player => {
                let player = &mut st.player;
                Some((&mut player.health, &mut player.health_max))
            }
            SelectedOwner::Member(index) => {
                let member = &mut st.party_members[index];
                Some((&mut member.health, &mut member.health_max))
            }
            SelectedOwner::Other => {
                select_unit(&mut st).map(|unit| (&mut unit.health, &mut unit.health_max))
            }
        };
        values.map(|(health, health_max)| {
            *health = cur;
            std::mem::replace(health_max, max) != max
        })
    };
    if let Some(changed) = changed {
        super::admin::dispatch_health_events(state, token, changed)?;
    }
    Ok(0)
}

// ── Party ─────────────────────────────────────────────────────────────────────

pub(super) fn set_party_size(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;

    let n = i32::from_stack(state, 1)?;
    let size = n.max(0) as usize;
    let should_refresh = {
        let mut st = borrow_state_mut(state)?;
        let size_changed = st.party_members.len() != size;
        while st.party_members.len() < size {
            let slot = st.party_members.len() + 1;
            st.party_members.push(default_party_member(slot));
        }
        super::targeting_verbs::keep_selected_members(&mut st);
        st.party_members.truncate(size);
        if size == 0 {
            st.raid_assignments.clear();
            st.party_is_raid = None;
            st.player_raid_subgroup = None;
        }
        st.party_group_active = size > 0;
        let next_leader = None;
        let leader_changed = st.party_leader_index != next_leader;
        st.party_leader_index = next_leader;
        size_changed || leader_changed
    };
    if should_refresh {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

pub(super) fn set_party_leader(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;

    let n = i32::from_stack(state, 1)?;
    let changed = {
        let mut st = borrow_state_mut(state)?;
        let next_leader = if n <= 0 {
            Some(None)
        } else {
            let idx = (n - 1) as usize;
            (idx < st.party_members.len()).then_some(Some(idx))
        };
        let Some(next_leader) = next_leader else {
            return Ok(0);
        };
        if st.party_leader_index == next_leader {
            false
        } else {
            st.party_leader_index = next_leader;
            true
        }
    };
    if changed {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

// INFERRED R88h121: class changes reseed the simulated class's primary resource.
// The mana is that of the scenario party, not a native value of the level.
fn reset_party_member_power(member: &mut PartyMember, class_index: i32) {
    let pool = class_pool(class_index, (PARTY_MANA, PARTY_MANA));
    member.power_type = pool.power_type;
    member.power_type_name = pool.token.to_string();
    member.power_max = pool.max;
    member.power = pool.current;
}

pub(super) fn set_party_member(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;

    let idx = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let class_index = i32::from_stack(state, 3)?;
    let level = i32::from_stack(state, 4)?;
    let changed = {
        let mut st = borrow_state_mut(state)?;
        st.party_members
            .get_mut((idx - 1) as usize)
            .is_some_and(|member| update_party_identity(member, name, class_index, level))
    };
    if changed {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
        let unit_token = format!("party{idx}");
        let info = crate::c_api::unit_aura_access::full_update_payload(state, &unit_token)?;
        let unit = crate::lua_api::methods::create_string(state, &unit_token);
        dispatch_event_now(state, "UNIT_AURA", &[unit, info])?;
    }
    Ok(0)
}

fn update_party_identity(
    member: &mut PartyMember,
    name: String,
    class_index: i32,
    level: i32,
) -> bool {
    let changed = member.name != name || member.class_index != class_index || member.level != level;
    if changed {
        member.buffs.clear();
        member.debuffs.clear();
    }
    if member.class_index != class_index {
        reset_party_member_power(member, class_index);
    }
    member.name = name;
    member.class_index = class_index;
    member.level = level;
    changed
}

#[cfg(feature = "retail-12-1-5")]
pub(super) fn set_party_member_faction(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let faction_group = String::from_stack(state, 2)?;
    if let Some(member) = borrow_state_mut(state)?
        .party_members
        .get_mut((index - 1) as usize)
    {
        member.faction_group = Some(faction_group);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
pub(super) fn set_party_member_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let is_pvp = bool::from_stack(state, 2)?;
    if let Some(member) = borrow_state_mut(state)?
        .party_members
        .get_mut((index - 1) as usize)
    {
        member.pvp = Some(is_pvp);
    }
    Ok(0)
}

pub(super) fn set_party_member_connected(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    use crate::lua_api::methods::create_string;
    use rilua::Val;

    let index = i32::from_stack(state, 1)?;
    let connected = bool::from_stack(state, 2)?;
    if !store_party_member_connection(state, index, connected)? {
        return Ok(0);
    }
    let unit_target = create_string(state, &format!("party{index}"));
    dispatch_event_now(
        state,
        "UNIT_CONNECTION",
        &[unit_target, Val::Bool(connected)],
    )?;
    // INFERRED R88h236: the Forever roster refresh reaches the portrait painter.
    if cfg!(feature = "client-wowforever") {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

fn store_party_member_connection(state: &LuaState, index: i32, connected: bool) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if index <= 0 || !sim.party_group_active {
        return Ok(false);
    }
    let Some(member) = sim.party_members.get_mut((index - 1) as usize) else {
        return Ok(false);
    };
    Ok(std::mem::replace(&mut member.connected, connected) != connected)
}

pub(super) fn set_party_member_health(state: &mut LuaState) -> LuaResult<u32> {
    let idx = i32::from_stack(state, 1)?;
    let cur = i32::from_stack(state, 2)?;
    let max = i32::from_stack(state, 3)?;
    let changed = {
        let mut st = borrow_state_mut(state)?;
        st.party_members.get_mut((idx - 1) as usize).map(|member| {
            let changed = member.health_max != max;
            member.health = cur;
            member.health_max = max;
            changed
        })
    };
    if let Some(changed) = changed {
        super::admin::dispatch_health_events(state, &format!("party{idx}"), changed)?;
    }
    Ok(0)
}

pub(super) fn kill_party_member(state: &mut LuaState) -> LuaResult<u32> {
    let idx = i32::from_stack(state, 1)?;
    let present = {
        let mut st = borrow_state_mut(state)?;
        let now = st.clock_now();
        if let Some(member) = st.party_members.get_mut((idx - 1) as usize) {
            member.dead_since = Some(now);
            member.health = 0;
            true
        } else {
            false
        }
    };
    if present {
        super::admin::dispatch_health_events(state, &format!("party{idx}"), false)?;
    }
    Ok(0)
}

pub(super) fn res_party_member(state: &mut LuaState) -> LuaResult<u32> {
    let idx = i32::from_stack(state, 1)?;
    let present = {
        let mut st = borrow_state_mut(state)?;
        if let Some(member) = st.party_members.get_mut((idx - 1) as usize) {
            member.dead_since = None;
            member.health = member.health_max;
            true
        } else {
            false
        }
    };
    if present {
        super::admin::dispatch_health_events(state, &format!("party{idx}"), false)?;
    }
    Ok(0)
}

pub(super) fn set_rot_damage(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.rot_damage_level = level as usize;
    Ok(0)
}
