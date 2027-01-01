use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::mount_summon::RANDOM_FAVORITE_MOUNT;
pub(crate) use sim_base::c_api::mount_summon::dismiss;
pub(crate) use sim_base::c_api::mount_summon::finish_mount_spell;
pub(crate) use sim_base::c_api::mount_summon::set_player_mount;
use sim_base::c_api::mount_summon::spell_of_mount;
use sim_housing::c_api::mount_summon::journal_refusal;
pub(crate) use sim_housing::c_api::mount_summon::publish_mount_aura;
use sim_housing::c_api::mount_summon::report_no_favorite;
use sim_housing::c_api::mount_summon::report_no_mount;
use sim_housing::c_api::mount_summon::report_refusal;
pub(crate) use sim_housing::c_api::mount_summon::supply_mounted;
use sim_housing::c_api::mount_summon::usable_favorites;

/// `C_MountJournal.SummonByID`, and the mount action of a slot. The ID 0 is a random favorite too.
pub(crate) fn summon_by_id(state: &mut LuaState, mount_id: u32) -> LuaResult<()> {
    if matches!(mount_id, 0 | RANDOM_FAVORITE_MOUNT) {
        summon_random_favorite(state)
    } else {
        summon_mount(state, mount_id)
    }
}

/// VERIFIED on Retail and Mists (clean room answer 307, A): an active mount only ends, and combat
/// comes before the choice. UNKNOWN: how the client prefers a type of mount, so the choice is even.
fn summon_random_favorite(state: &mut LuaState) -> LuaResult<()> {
    if borrow_state(state)?.world.active_mount_id.is_some() {
        return set_player_mount(state, None);
    }
    if borrow_state(state)?.player.in_combat {
        return report_refusal(state, "SPELL_FAILED_AFFECTING_COMBAT");
    }
    let candidates = usable_favorites(&*borrow_state(state)?);
    let choice = random_index(state, candidates.len())?.and_then(|index| candidates.get(index));
    match choice {
        Some(mount_id) => summon_mount(state, *mount_id),
        None => report_no_favorite(state),
    }
}

/// VERIFIED on Retail and Mists (clean room answer 307, A): an active mount ends first, also if
/// the check then refuses the new one.
fn summon_mount(state: &mut LuaState, mount_id: u32) -> LuaResult<()> {
    let spell_id = spell_of_mount(&*borrow_state(state)?, mount_id);
    let Some(spell_id) = spell_id else {
        return report_no_mount(state);
    };
    let active = borrow_state(state)?.world.active_mount_id;
    if active.is_some() {
        set_player_mount(state, None)?;
    }
    if active == Some(mount_id) {
        return Ok(());
    }
    let refusal = journal_refusal(&*borrow_state(state)?, mount_id);
    match refusal {
        Some(text) => report_refusal(state, text),
        None => execute_spell_on_optional_unit(state, spell_id, None),
    }
}
