use rilua::Val;

pub use sim_input::InputInterfaceStyle;

/// The pre-world screens apply the style at an update and send the event, without a UI reload.
pub(crate) fn apply_on_glue_screen(env: &crate::lua_api::WowLuaEnv) -> crate::Result<()> {
    let change = {
        let mut sim = env.state().borrow_mut();
        if !sim.screen_kind.is_glue() {
            return Ok(());
        }
        sim.apply_requested_interface_style()
            .map(|old| (sim.input_interface_style, old))
    };
    let Some((new, old)) = change else {
        return Ok(());
    };
    let args = [new, old].map(|style| Val::Num(f64::from(style as u8)));
    env.fire_event_with_args("INPUT_DEVICE_INTERFACE_TRANSITION", &args)
}
