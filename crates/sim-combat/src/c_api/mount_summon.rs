#[cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ),
    test
))]
use crate::lua_api::state::SimState;
pub(crate) use sim_base::c_api::mount_summon::RANDOM_FAVORITE_MOUNT;
#[cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ),
    test
))]
use sim_base::c_api::mount_summon::change_mount_aura;
pub(crate) use sim_base::c_api::mount_summon::dismiss;
pub(crate) use sim_base::c_api::mount_summon::finish_mount_spell;
#[cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ),
    test
))]
use sim_base::c_api::mount_summon::spell_of_mount;

#[cfg(all(
    test,
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    )
))]
mod tests;
