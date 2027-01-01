#[cfg(test)]
use rilua::Val;
#[cfg(test)]
pub(crate) use sim_base::lua_api::handler_timing::TimerCallbackSource;

#[cfg(test)]
mod tests {
    use super::*;
    use rilua::LuaApiMut;

    #[test]
    fn a_callback_without_lua_source_has_an_explicit_marker() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        for (callback, expected) in [
            ("collectgarbage", "<unknown>"),
            ("function() return 37 end", "=(string):1"),
        ] {
            let callback = env.eval::<Val>(&format!("return {callback}")).unwrap();
            let mut lua = env.rilua_mut();
            let captured = TimerCallbackSource::capture(lua.state_mut(), callback);
            assert_eq!(
                captured.format_timer_fields(23),
                format!(" timer_id=23 callback_source={expected}")
            );
        }
    }
}
