//! Collected-only Collections journal predicates.
//!
//! PTR 12.1.7.70493 and WowForever 1.60.1 declare these getters in their
//! pinned `Blizzard_APIDocumentationGenerated` addon:
//!
//! - `MountJournalDocumentation.lua:385` — `C_MountJournal.HasDisplayableMount`.
//! - `ToyBoxInfoDocumentation.lua:21` — `C_ToyBoxInfo.HasAnyToy`.
//! - `TransmogItemsDocumentation.lua:691` — `C_TransmogCollection.HasAnyAppearance`.
//!
//! The Retail 12.1.5 pin declares none of them, and its
//! `Blizzard_Collections/Mainline/Blizzard_Collections.lua:13`
//! `CollectionsJournal_ValidateTab` never reads
//! `onlyShowCollectedItemsInJournal`, so the three names stay unpublished
//! there. PTR and WowForever read them inside the collected-only branch of
//! `Blizzard_Collections/Shared/Blizzard_Collections.lua:34,42,46` (PTR) /
//! `:30,38,42` (WowForever) and in
//! `Blizzard_FrameXMLUtil/CollectionsUtil.lua:544`.
//!
//! Native semantics are UNKNOWN: no decompiled implementation has been
//! consulted. Each getter answers from the supplied collection journal state
//! instead of a fixed constant. `HasDisplayableMount` reports at least one
//! collected mount in the mount journal and does not test usability.
//! `HasAnyToy` reports at least one collected toy. `HasAnyAppearance` reports
//! at least one collected appearance in the appearance catalogue.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{IntoStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

fn publishes_collected_predicates() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    )
}

pub(crate) fn register_has_displayable_mount(tb: TableBuilder) -> LuaResult<TableBuilder> {
    if !publishes_collected_predicates() {
        return Ok(tb);
    }
    tb.set_function("HasDisplayableMount", has_displayable_mount)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_dragonriding_mounts(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function(
        "GetCollectedDragonridingMounts",
        collected_dragonriding_mounts,
    )
}

#[cfg(feature = "client-retail")]
pub(crate) fn register_dragonriding_admin(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("SetDragonridingMount", set_dragonriding_mount)
}

#[cfg(feature = "client-retail")]
fn set_dragonriding_mount(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = u32::from_stack(state, 1)?;
    let eligible = bool::from_stack(state, 2)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if !sim.world.mounts.iter().any(|mount| mount.mount_id == id) {
        return Err(rilua::runtime_error("SetDragonridingMount: unknown mount"));
    }
    if eligible {
        sim.world.dragonriding_mounts.insert(id);
    } else {
        sim.world.dragonriding_mounts.remove(&id);
    }
    Ok(0)
}

// MountJournalDocumentation.lua:77–83. INFERRED: join supplied eligibility with collection membership.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn collected_dragonriding_mounts(state: &mut LuaState) -> LuaResult<u32> {
    let ids = {
        let sim = borrow_state(state)?;
        sim.world
            .mounts
            .iter()
            .filter(|mount| {
                mount.is_collected && sim.world.dragonriding_mounts.contains(&mount.mount_id)
            })
            .map(|mount| mount.mount_id)
            .collect::<Vec<_>>()
    };
    let result = crate::lua_api::methods::create_table(state);
    for (index, id) in ids.into_iter().enumerate() {
        super::helpers::set_table_array(
            state,
            result,
            index as i64 + 1,
            rilua::Val::Num(f64::from(id)),
        );
    }
    state.push(result);
    Ok(1)
}

fn has_displayable_mount(state: &mut LuaState) -> LuaResult<u32> {
    let has_collected_mount = borrow_state(state)?
        .world
        .mounts
        .iter()
        .any(|mount| mount.is_collected);
    has_collected_mount.into_stack(state)
}

pub(crate) fn register_has_any_toy(tb: TableBuilder) -> LuaResult<TableBuilder> {
    if !publishes_collected_predicates() {
        return Ok(tb);
    }
    tb.set_function("HasAnyToy", has_any_toy)
}

fn has_any_toy(state: &mut LuaState) -> LuaResult<u32> {
    let has_collected_toy = borrow_state(state)?
        .world
        .toys
        .iter()
        .any(|toy| toy.is_collected);
    has_collected_toy.into_stack(state)
}

pub(crate) fn register_has_any_appearance(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    if !publishes_collected_predicates() {
        return Ok(());
    }
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "HasAnyAppearance",
        has_any_appearance,
    )
}

fn has_any_appearance(state: &mut LuaState) -> LuaResult<u32> {
    let has_collected_appearance = borrow_state(state)?
        .world
        .transmog_appearances
        .iter()
        .any(|appearance| appearance.is_collected);
    has_collected_appearance.into_stack(state)
}
