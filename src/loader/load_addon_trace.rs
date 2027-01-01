use crate::lua_api::LoaderEnv;
pub(crate) use sim_loading::loader::load_addon_trace::LoadAddonTraceOrigin;
pub(crate) use sim_loading::loader::load_addon_trace::XmlLoadAddonTraceGuard;
pub(crate) use sim_loading::loader::load_addon_trace::runtime_load_addon_origin;
pub(crate) use sim_loading::loader::load_addon_trace::trace_load_addon;
use std::rc::Rc;

pub(crate) fn enter_xml_load_addon_context(env: &LoaderEnv<'_>) -> XmlLoadAddonTraceGuard {
    env.state().borrow_mut().xml_load_addon_depth += 1;
    XmlLoadAddonTraceGuard {
        state: Rc::clone(env.state()),
    }
}
