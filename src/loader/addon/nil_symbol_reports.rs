use crate::loader::LoadResult;
use crate::lua_api::LoaderEnv;
use crate::lua_api::methods::registry_get;
use crate::lua_api::state::NilSymbolEnvironment;
use rilua::Val;
pub(super) use sim_loading::loader::addon::nil_symbol_reports::LoadingNilSymbolEnvironmentGuard;
use sim_loading::loader::addon::nil_symbol_reports::ResolvedGlobals;
use sim_loading::loader::addon::nil_symbol_reports::publications_for_addon;
use sim_loading::loader::addon::nil_symbol_reports::summarize_nil_symbol_accesses;
use std::collections::HashSet;
use std::rc::Rc;

pub(super) fn enter_nil_symbol_environment(
    env: &LoaderEnv<'_>,
    use_secure_env: bool,
) -> LoadingNilSymbolEnvironmentGuard {
    let state = Rc::clone(env.state());
    let environment = if use_secure_env {
        NilSymbolEnvironment::Secure
    } else {
        NilSymbolEnvironment::Public
    };
    let previous = state
        .borrow_mut()
        .loading_nil_symbol_environment
        .replace(environment);
    LoadingNilSymbolEnvironmentGuard { state, previous }
}

pub(super) fn append_nil_symbol_diagnostics(
    env: &LoaderEnv<'_>,
    addon_index: u16,
    addon_name: &str,
    start_index: usize,
    result: &mut LoadResult,
) {
    let (accesses, public_names, secure_names) = {
        let state = env.state().borrow();
        let accesses = state.nil_symbol_accesses[start_index..].to_vec();
        let public_names = publications_for_addon(&state.global_publications, addon_index);
        let secure_names = publications_for_addon(&state.secure_global_publications, addon_index);
        (accesses, public_names, secure_names)
    };
    let resolved_names = ResolvedGlobals {
        public: resolve_non_nil_names(env, public_names, raw_public_global_is_non_nil),
        secure: resolve_non_nil_names(env, secure_names, raw_secure_global_is_non_nil),
    };
    let diagnostics =
        summarize_nil_symbol_accesses(&accesses, addon_index, addon_name, &resolved_names);
    result.extend_diagnostics(diagnostics);
}

fn resolve_non_nil_names(
    env: &LoaderEnv<'_>,
    names: Vec<String>,
    is_non_nil: fn(&LoaderEnv<'_>, &str) -> bool,
) -> HashSet<String> {
    names
        .into_iter()
        .filter(|name| is_non_nil(env, name))
        .collect()
}

fn raw_public_global_is_non_nil(env: &LoaderEnv<'_>, name: &str) -> bool {
    env.with_state(|state| {
        let key = state.gc.intern_string(name.as_bytes());
        let value = state
            .gc
            .tables
            .get(state.global)
            .map(|globals| globals.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        Ok::<bool, std::convert::Infallible>(!matches!(value, Val::Nil))
    })
    .unwrap_or(false)
}

fn raw_secure_global_is_non_nil(env: &LoaderEnv<'_>, name: &str) -> bool {
    env.with_state(|state| {
        let Val::Table(secureenv_ref) = registry_get(state, "__secureenv") else {
            return Ok::<bool, std::convert::Infallible>(false);
        };
        let key = state.gc.intern_string(name.as_bytes());
        let value = state
            .gc
            .tables
            .get(secureenv_ref)
            .map(|secureenv| secureenv.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        Ok::<bool, std::convert::Infallible>(!matches!(value, Val::Nil))
    })
    .unwrap_or(false)
}
