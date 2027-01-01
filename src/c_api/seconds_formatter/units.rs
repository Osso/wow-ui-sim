//! The private duration-only ICU ABI shared by PTR and Forever.
pub(super) use sim_base::c_api::seconds_formatter::units::DurationPart;
use sim_combat::c_api::seconds_formatter::units::validate_parts;
use std::ffi::c_char;

use crate::c_api::native_icu::Error;
use crate::c_api::native_icu::NativeError;
use crate::c_api::native_icu::NativeString;
use crate::c_api::native_icu::checked_length;
use crate::c_api::native_icu::locale_string;

unsafe extern "C" {
    fn wow_icu_duration_units(
        locale: *const c_char,
        locale_length: i32,
        parts: *const DurationPart,
        count: i32,
        width: i32,
        whitespace: i32,
        output: *mut NativeString,
        error: *mut NativeError,
    ) -> i32;
}

pub(super) fn format_duration_units(
    locale: &str,
    parts: &[DurationPart],
    width: i32,
    whitespace: i32,
) -> Result<String, Error> {
    validate_parts(parts, width, whitespace)?;
    let locale = locale_string(locale)?;
    let locale_length = checked_length(locale.to_bytes().len(), "locale")?;
    let count = checked_length(parts.len(), "duration unit count")?;
    let mut output = NativeString::default();
    let mut error = NativeError::default();
    // SAFETY: repr(C) parts and locale remain live; output has one RAII owner.
    let status = unsafe {
        wow_icu_duration_units(
            locale.as_ptr(),
            locale_length,
            parts.as_ptr(),
            count,
            width,
            whitespace,
            &mut output,
            &mut error,
        )
    };
    if status != 0 {
        return Err(error.into_error(&locale));
    }
    output.copy_string()
}
