/// [`sim_render::strip_wow_markup`] without the surrounding space, for cleaner
/// display.
pub fn strip_wow_escapes(s: &str) -> String {
    sim_render::strip_wow_markup(s).trim().to_string()
}
