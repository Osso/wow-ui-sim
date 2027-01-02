//! C API-owned opaque SecondsFormatter handles and private native rendering.
use sim_system::c_api::seconds_formatter::native_scope;
use sim_system::c_api::seconds_formatter::new_configuration;
use sim_system::c_api::seconds_formatter::private_callback;
use sim_system::c_api::seconds_formatter::publish_retail_secure_factory;
use sim_system::c_api::seconds_formatter::read_number;
use sim_system::c_api::seconds_formatter::render_numeric_text;
use sim_system::c_api::seconds_formatter::retain_host_dispatch;
use sim_system::c_api::seconds_formatter::wrap_value;
use sim_system::c_api::seconds_formatter::write_configuration;
#[cfg(feature = "native-duration-formatting")]
mod render;
#[cfg(feature = "native-duration-formatting")]
mod units;
use rilua::LuaApiMut;
use rilua::Val;
use rilua::vm::state::LuaState;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let source = concat!(
        include_str!("seconds_formatter/format.lua"),
        "\n",
        include_str!("seconds_formatter/configuration.lua"),
    );
    let function = lua.load_bytes(source.as_bytes(), "@seconds-formatter-bootstrap")?;
    let state = lua.state_mut();
    let saved_top = state.top;
    state.push(Val::Function(function.gc_ref()));
    let mut arguments = bootstrap_callbacks(state).to_vec();
    // The Classic clients have the whitespace enum and methods, but no `GetRounding`
    // (wowless capture, `luaobjects.yaml`).
    arguments.push(Val::Bool(cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    ))));
    let result = lua.call_function(&function, &arguments);
    lua.state_mut().top = saved_top;
    retain_host_dispatch(lua.state_mut(), &result?)?;
    if crate::client_profile::has_secure_publication_table() {
        publish_retail_secure_factory(lua)?;
    }
    Ok(())
}

fn bootstrap_callbacks(state: &mut LuaState) -> [Val; 7] {
    [
        private_callback(
            state,
            "SecondsFormatter.NewConfiguration",
            new_configuration,
        ),
        private_callback(
            state,
            "SecondsFormatter.WriteConfiguration",
            write_configuration,
        ),
        private_callback(state, "SecondsFormatter.ReadNumber", read_number),
        private_callback(state, "SecondsFormatter.WrapValue", wrap_value),
        renderer(state),
        private_callback(state, "SecondsFormatter.NumericText", render_numeric_text),
        private_callback(state, "SecondsFormatter.NativeScope", native_scope),
    ]
}

fn renderer(state: &mut LuaState) -> Val {
    #[cfg(feature = "native-duration-formatting")]
    {
        render::callback(state)
    }
    #[cfg(not(feature = "native-duration-formatting"))]
    {
        let _ = state;
        Val::Nil
    }
}
