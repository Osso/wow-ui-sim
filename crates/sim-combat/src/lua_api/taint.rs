pub(crate) use sim_base::lua_api::taint::clear_active_stack_taint;
#[cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever",
        classic_client_api
    ),
    any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    )
))]
pub(crate) use sim_base::lua_api::taint::keep_frame_taint;
pub(crate) use sim_base::lua_api::taint::restore_active_stack_taint;
