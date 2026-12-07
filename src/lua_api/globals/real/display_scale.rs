//! Display scale getters backed by host display model inputs.

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn default_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(lua)?.display_scale_inputs.0;
    lua.push(Val::Num(value));
    Ok(1)
}

fn min_render_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(lua)?.display_scale_inputs.1;
    lua.push(Val::Num(value));
    Ok(1)
}

fn max_render_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(lua)?.display_scale_inputs.2;
    lua.push(Val::Num(value));
    Ok(1)
}

// R88h204; Retail and Forever ScreenDocumentation.lua:29–37.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn screen_dpi_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let state = borrow_state(lua)?;
    let (current, reference) = state.screen_dpi_sizes;
    let scale = if current == 0 || reference == 0 {
        1.0
    } else {
        state.screen_dpi_scale * (current as f32 / reference as f32)
    };
    drop(state);
    lua.push(Val::Num(f64::from(scale)));
    Ok(1)
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    lua.register_function("GetScreenDPIScale", screen_dpi_scale)?;
    lua.register_function("GetDefaultScale", default_scale)?;
    lua.register_function("GetMinRenderScale", min_render_scale)?;
    lua.register_function("GetMaxRenderScale", max_render_scale)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    #[test]
    fn dpi_uses_live_ratio_and_zero_size_sentinel() {
        let env = WowLuaEnv::new().unwrap();
        let cases = [
            (1.5, 3200, 1600, 3.0),
            (1.5, 1600, 3200, 0.75),
            (2.0, 0, 1600, 1.0),
            (2.0, 1600, 0, 1.0),
        ];
        for (backend, current, reference, expected) in cases {
            env.set_screen_dpi_inputs(backend, current, reference)
                .unwrap();
            assert_eq!(
                env.eval::<f64>("return GetScreenDPIScale()").unwrap(),
                expected
            );
        }
    }

    #[test]
    fn installs_display_scale_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if GetDefaultScale() ~= 1 then return "default" end
                if GetMinRenderScale() ~= 0.5 then return "min" end
                if GetMaxRenderScale() ~= 1.0 then return "max" end
                return "ok"
                "#,
            )
            .expect("display scale defaults probe should run");

        assert_eq!(result, "ok");
    }
}
