use super::CooldownLayer;

/// The values of a Cooldown before the first write.
pub(super) static START_STATE: CooldownState = CooldownState::new();

/// The values of a Cooldown. Only an object that got one of them holds a copy.
#[derive(Debug)]
pub struct CooldownState {
    /// Cooldown start time: seconds of the UI clock, or Unix seconds.
    pub cooldown_start: f64,
    /// Set by `SetCooldownUNIX`: `cooldown_start` is Unix time and the end
    /// follows the server time in whole seconds.
    pub cooldown_unix: bool,
    /// Cooldown duration in seconds, divided by `cooldown_mod_rate`.
    pub cooldown_duration: f64,
    /// Whether cooldown is reversed.
    pub cooldown_reverse: bool,
    /// Whether to draw the swipe animation.
    pub cooldown_draw_swipe: bool,
    /// Whether to draw the edge highlight.
    pub cooldown_draw_edge: bool,
    /// Whether to draw the bling animation at end.
    pub cooldown_draw_bling: bool,
    /// Whether to hide countdown numbers.
    pub cooldown_hide_countdown: bool,
    pub cooldown_swipe: CooldownLayer,
    pub cooldown_edge: CooldownLayer,
    pub cooldown_bling: CooldownLayer,
    /// End of the bling after a finished cooldown, in seconds of the UI clock.
    pub cooldown_bling_end: Option<f64>,
    /// Countdown display duration in milliseconds, unaffected by modRate.
    pub cooldown_display_duration_ms: f64,
    /// Cooldown modRate value from SetCooldown* APIs.
    pub cooldown_mod_rate: f64,
    /// The size of the whole edge texture, in frame sizes; `SetUseCircularEdge` selects a value.
    pub cooldown_edge_scale: f64,
    /// Below this number of seconds, the countdown text has minutes and seconds.
    pub cooldown_countdown_abbrev_threshold_seconds: f64,
    /// Stored milliseconds-display threshold in seconds; no rendering behavior modeled.
    pub cooldown_countdown_milliseconds_threshold_seconds: f64,
    /// Text shows only if `cooldown_duration` is longer than this, in milliseconds.
    pub cooldown_min_countdown_duration_ms: f64,
    /// Whether countdown text should use aura-style display rules.
    pub cooldown_use_aura_display_time: bool,
    /// UV range for cooldown swipe atlases: (low_x, low_y, high_x, high_y).
    pub cooldown_tex_coord_range: Option<(f32, f32, f32, f32)>,
    /// Countdown font string child used by GetCountdownFontString.
    pub cooldown_countdown_font_string_id: Option<u64>,
    /// The Texture region that draws the edge of a Cooldown.
    pub cooldown_edge_region_id: Option<u64>,
    /// Whether private Lua registry storage holds a live countdown formatter.
    pub cooldown_has_countdown_formatter: bool,
    /// Trusted renderer-only text; never assigned to Lua-readable child text.
    pub cooldown_formatted_countdown_text: Option<String>,
    /// Whether cooldown is paused.
    pub cooldown_paused: bool,
}

/// The edge scale that `SetUseCircularEdge` sets (clean-room answer 650).
pub(crate) const fn edge_scale(circular: bool) -> f64 {
    if circular {
        1.0
    } else {
        std::f32::consts::SQRT_2 as f64
    }
}

impl Default for CooldownState {
    fn default() -> Self {
        Self::new()
    }
}

impl CooldownState {
    const fn new() -> Self {
        Self {
            cooldown_start: 0.0,
            cooldown_duration: 0.0,
            cooldown_unix: false,
            cooldown_reverse: false,
            cooldown_draw_swipe: true,
            // The Wrath XML writes `drawEdge="true"` where it wants the edge.
            cooldown_draw_edge: !cfg!(feature = "client-wrath"),
            cooldown_draw_bling: true,
            cooldown_hide_countdown: false,
            cooldown_swipe: CooldownLayer::new_swipe(),
            cooldown_edge: CooldownLayer::new(),
            cooldown_bling: CooldownLayer::new(),
            cooldown_bling_end: None,
            cooldown_display_duration_ms: 0.0,
            cooldown_mod_rate: 1.0,
            cooldown_edge_scale: edge_scale(false),
            cooldown_countdown_abbrev_threshold_seconds: 120.0,
            cooldown_countdown_milliseconds_threshold_seconds: 0.0,
            cooldown_min_countdown_duration_ms: 2000.0,
            cooldown_use_aura_display_time: false,
            cooldown_tex_coord_range: None,
            cooldown_countdown_font_string_id: None,
            cooldown_edge_region_id: None,
            cooldown_has_countdown_formatter: false,
            cooldown_formatted_countdown_text: None,
            cooldown_paused: false,
        }
    }

    /// Elapsed cooldown time at `elapsed_secs` of the UI clock, divided by the
    /// rate like `cooldown_duration`, so the rate does not move the end. Unix
    /// mode ignores that clock and changes at most once per second.
    pub fn cooldown_elapsed_since_start(&self, elapsed_secs: f64) -> f64 {
        let now = if self.cooldown_unix {
            crate::server_time::server_time_seconds().floor()
        } else {
            elapsed_secs
        };
        let elapsed = (now - self.cooldown_start).max(0.0) / self.cooldown_mod_rate;
        if self.cooldown_unix {
            elapsed.round()
        } else {
            elapsed
        }
    }

    pub fn cooldown_remaining_seconds(&self, elapsed_secs: f64) -> Option<f64> {
        if self.cooldown_hide_countdown || self.cooldown_duration <= 0.0 {
            return None;
        }
        let remaining =
            (self.cooldown_duration - self.cooldown_elapsed_since_start(elapsed_secs)).max(0.0);
        if remaining <= 0.0
            || self.cooldown_duration * 1000.0 <= self.cooldown_min_countdown_duration_ms
        {
            return None;
        }
        Some(remaining)
    }
}
