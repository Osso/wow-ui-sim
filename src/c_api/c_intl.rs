//! C_Intl locale storage, ICU4X text operations, and ICU4C number formatting.
//!
//! Published where the pinned `Blizzard_APIDocumentationGenerated/IntlDocumentation.lua`
//! declares `C_Intl`: Retail 12.1.5+ and Forever 1.60.1 (the Forever and Retail
//! files are byte-identical). Retail 12.0.5 and older epochs keep it absent.

#[cfg(not(modern_retail_api))]
pub(crate) use sim_system::c_api::c_intl::register;
/// Applies the C_Intl publication gate to each item.
macro_rules! intl_published {
    ($($item:item)*) => {
        $(#[cfg(modern_retail_api)] $item)*
    };
}

intl_published! {
    mod breaks;
    mod casing;
    mod character_properties;
    mod collation;
    mod currency_metadata;
    mod date_formatting;
    mod display_transliteration;
    mod normalization;
    mod number_formatting;
    mod plurals;
    mod string_matches;
    mod text;
    mod transform;
}
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::vm::state::LuaState;

intl_published! {
    pub(crate) use storage::register;
}

intl_published! {
mod storage {
use sim_system::c_api::c_intl::storage::LocaleContext;
use sim_system::c_api::c_intl::storage::context_length;
use sim_system::c_api::c_intl::storage::current_locale;
use sim_system::c_api::c_intl::storage::get_locale;
use sim_system::c_api::c_intl::storage::identifier;
use sim_system::c_api::c_intl::storage::length;
use sim_system::c_api::c_intl::storage::set_locale;
use sim_system::c_api::c_intl::storage::valid_identifier;
    use super::*;
    use crate::lua_bridge::table_set_rust_fn_static;
    use rilua::runtime_error;

    pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
        let namespace = crate::c_api::ensure_namespace(state, "C_Intl")?;
        table_set_rust_fn_static(state, namespace, "CreateLocaleContext", create)?;
        table_set_rust_fn_static(state, namespace, "GetCurrentLocale", current_locale)?;
        table_set_rust_fn_static(state, namespace, "Length", length)?;
        super::normalization::register(state, namespace)?;
        super::casing::register(state, namespace)?;
        super::breaks::register(state, namespace)?;
        super::transform::register(state, namespace)?;
        super::collation::register(state, namespace)?;
        super::plurals::register(state, namespace)?;
        super::character_properties::register(state, namespace)?;
        super::number_formatting::register(state, namespace)?;
        super::date_formatting::register(state, namespace)?;
        super::display_transliteration::register(state, namespace)?;
        super::currency_metadata::register(state, namespace)?;
        super::string_matches::register(state, namespace)
    }

    fn prepare_locale_context_type(state: &mut LuaState) -> LuaResult<()> {
        let Some(prepared) =
            crate::c_api::luaobject::prepare_type(state, "LuaLocaleContext")?
        else {
            return Ok(());
        };
        let methods = prepared.methods;
        table_set_rust_fn_static(state, methods, "GetLocale", get_locale)?;
        table_set_rust_fn_static(state, methods, "SetLocale", set_locale)?;
        table_set_rust_fn_static(state, methods, "Length", context_length)?;
        super::casing::register_context(state, methods)?;
        super::breaks::register_context(state, methods)?;
        super::transform::register_context(state, methods)?;
        super::collation::register_context(state, methods)?;
        super::plurals::register_context(state, methods)?;
        super::number_formatting::register_context(state, methods)?;
        super::date_formatting::register_context(state, methods)?;
        super::display_transliteration::register_context(state, methods)?;
        super::currency_metadata::register_context(state, methods)?;
        super::string_matches::register_context(state, methods)?;
        Ok(())
    }

    fn create(state: &mut LuaState) -> LuaResult<u32> {
        let locale = identifier(state, 1)?;
        if !valid_identifier(&locale) {
            return Err(runtime_error("locale must be nonempty and NUL-free"));
        }
        prepare_locale_context_type(state)?;
        let object = crate::c_api::luaobject::allocate_object(
            state,
            "LuaLocaleContext",
            LocaleContext { locale },
        )?;
        state.push(object);
        Ok(1)
    }
}
}
