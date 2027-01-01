use crate::lua_api::globals::real::wrath_spellbook::macro_icons;

/// The icon at a one-based index of the picker.
pub fn icon_at(index: f64) -> Option<&'static str> {
    let index = (index as usize).checked_sub(1)?;
    macro_icons().get(index).map(String::as_str)
}
