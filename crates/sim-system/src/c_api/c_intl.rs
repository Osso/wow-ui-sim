//! C_Intl locale storage, ICU4X text operations, and ICU4C number formatting.
//!
//! Published where the pinned `Blizzard_APIDocumentationGenerated/IntlDocumentation.lua`
//! declares `C_Intl`: Retail 12.1.5+ and Forever 1.60.1 (the Forever and Retail
//! files are byte-identical). Retail 12.0.5 and older epochs keep it absent.

/// Applies the C_Intl publication gate to each item.
macro_rules! intl_published {
    ($($item:item)*) => {
        $(#[cfg(modern_retail_api)] $item)*
    };
}
/// Applies the inverse C_Intl publication gate to each item.
macro_rules! intl_absent {
    ($($item:item)*) => {
        $(#[cfg(not(modern_retail_api))] $item)*
    };
}

intl_published! {
    pub mod breaks;
    pub mod casing;
    pub mod character_properties;
    pub mod collation;
    pub mod date_formatting;
    pub mod display_transliteration;
    pub mod normalization;
    pub mod number_formatting;
    pub mod plurals;
    pub mod string_matches;
    pub mod text;
    pub mod transform;
}
use rilua::LuaResult;
use rilua::vm::state::LuaState;

intl_absent! {
pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let absent = crate::lua_api::methods::registry_table_or_create(state, "__wow_absent_namespaces");
    crate::lua_api::methods::table_set_static(
        state,
        absent,
        "C_Intl",
        rilua::Val::Bool(true),
    );
    Ok(())
}
}

#[cfg(feature = "native-duration-formatting")]
pub(super) fn parse_locale(bytes: &[u8], operation: &str) -> LuaResult<icu_locale_core::Locale> {
    let is_wow_tag = bytes.len() == 4 && bytes.iter().all(u8::is_ascii_alphabetic);
    let tag = if is_wow_tag {
        [bytes[..2].to_vec(), vec![b'-'], bytes[2..].to_vec()].concat()
    } else {
        bytes.to_vec()
    };
    icu_locale_core::Locale::try_from_utf8(&tag).map_err(|_| {
        rilua::runtime_error(format!(
            "{operation} locale must be a valid ICU locale identifier"
        ))
    })
}

intl_published! {
pub mod storage {
    use super::*;
    use crate::lua_api::methods::call_function_state;
    use crate::lua_bridge::stack_val;
    use rilua::{Val, runtime_error};

    pub struct LocaleContext {
        pub locale: Vec<u8>,
    }

    pub fn identifier(state: &LuaState, index: i32) -> LuaResult<Vec<u8>> {
        let Val::Str(reference) = stack_val(state, index) else {
            return Err(runtime_error(format!(
                "bad argument #{index} (string expected)"
            )));
        };
        state
            .gc
            .string_arena
            .get(reference)
            .map(|value| value.data().to_vec())
            .ok_or_else(|| runtime_error("locale string has been collected"))
    }

    pub fn valid_identifier(locale: &[u8]) -> bool {
        !locale.is_empty() && !locale.contains(&0)
    }

    fn context(state: &mut LuaState) -> LuaResult<&mut LocaleContext> {
        let Val::Userdata(reference) = stack_val(state, 1) else {
            return Err(runtime_error(
                "locale context method requires userdata self",
            ));
        };
        state
            .gc
            .userdata
            .get_mut(reference)
            .and_then(|value| value.downcast_mut::<LocaleContext>())
            .ok_or_else(|| runtime_error("incompatible locale context receiver"))
    }

    pub(super) fn context_locale_bytes(state: &mut LuaState) -> LuaResult<Vec<u8>> {
        Ok(context(state)?.locale.clone())
    }

    pub fn get_locale(state: &mut LuaState) -> LuaResult<u32> {
        let locale = context_locale_bytes(state)?;
        let value = state.gc.intern_string(&locale);
        state.push(Val::Str(value));
        Ok(1)
    }

    pub fn set_locale(state: &mut LuaState) -> LuaResult<u32> {
        let locale = identifier(state, 2)?;
        let valid = valid_identifier(&locale);
        let context = context(state)?;
        if valid {
            context.locale = locale;
        }
        state.push(Val::Bool(valid));
        Ok(1)
    }

    pub fn length(state: &mut LuaState) -> LuaResult<u32> {
        super::text::push_length(state, 1)
    }

    pub fn context_length(state: &mut LuaState) -> LuaResult<u32> {
        context(state)?;
        super::text::push_length(state, 2)
    }

    pub(super) fn current_locale_bytes(state: &mut LuaState) -> LuaResult<Vec<u8>> {
        let getter = crate::c_api::global_val(state, "GetLocale");
        let result = call_function_state(state, getter, &[])?;
        let Val::Str(reference) = result else {
            return Err(runtime_error("GetLocale must return a string"));
        };
        state
            .gc
            .string_arena
            .get(reference)
            .map(|value| value.data().to_vec())
            .ok_or_else(|| runtime_error("current locale string has been collected"))
    }

    pub fn current_locale(state: &mut LuaState) -> LuaResult<u32> {
        let locale = current_locale_bytes(state)?;
        let value = state.gc.intern_string(&locale);
        state.push(Val::Str(value));
        Ok(1)
    }
}
}
