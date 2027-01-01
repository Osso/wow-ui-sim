use crate::lua_api::LoaderEnv;

pub(crate) fn warn_missing_layer_template(env: &LoaderEnv<'_>, name: &str, prefix: Option<&str>) {
    let prefix = prefix.unwrap_or_default();
    let message = format!("{prefix}Couldn't find inherited node: {name}");
    env.state().borrow_mut().queue_operation_warning(message);
}
