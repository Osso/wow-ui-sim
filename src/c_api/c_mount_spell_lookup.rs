//! Mount links and display rows over the existing mount records.

use super::helpers::ensure_namespace;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_housing::c_api::c_mount_spell_lookup::displayed_mount_all_displays;
pub(crate) use sim_housing::c_api::c_mount_spell_lookup::get_mount_link;
pub(crate) use sim_housing::c_api::c_mount_spell_lookup::mount_all_displays;
use sim_housing::c_api::c_mount_spell_lookup::read_mount_displays;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::registers_retail_12_1_models() {
        super::register_namespace_function_from_r88y(
            state,
            "C_MountJournal",
            "GetAllCreatureDisplayIDsForMountID",
            read_mount_displays,
        )?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        // Forever MountJournalDocumentation.lua:53, supplied mount display rows.
        let namespace = ensure_namespace(state, "C_MountJournal")?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetAllCreatureDisplayIDsForMountID",
            read_mount_displays,
        )?;
    }
    Ok(())
}

#[cfg(all(test, feature = "client-retail"))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn retail_mount_link_distinguishes_missing_selection_and_name_record() {
        let env = WowLuaEnv::new().unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.world.mount_display_rows.remove(&6);
            sim.world
                .mounts
                .iter_mut()
                .find(|mount| mount.spell_id == 23227)
                .unwrap()
                .spell_id = 4_000_000_000;
        }
        env.exec(
            r#"
            assert(C_MountJournal.GetMountLink(458) == nil)
            assert(C_MountJournal.GetMountLink(4000000001) == nil)
            assert(C_MountJournal.GetMountLink(4000000000) == '')
        "#,
        )
        .unwrap();
    }
}

#[cfg(modern_retail_api)]
pub(crate) fn displayed_mount_extra(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::font_strings_collection::mount_journal::{
        displayed_mount, push_mount_extra,
    };
    let index = i32::from_stack(state, 1)?;
    let info = displayed_mount(&*borrow_state(state)?, index).map(|mount| {
        (
            f64::from(mount.mount_type),
            mount.source_text.clone(),
            mount.lore_text.clone(),
        )
    });
    push_mount_extra(state, info)
}
