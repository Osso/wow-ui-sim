//! Game-mode, rule, display and lobby state, independent of the simulator runtime.

mod display;
mod lobby;

pub use display::{GameModeDisplayState, GameModeRow};
pub use lobby::LobbyQueue;
use std::collections::HashMap;

// Values published by Enum.GameMode.
pub const STANDARD: i32 = 1;
pub const PLUNDERSTORM: i32 = 2;
pub const WOWHACK: i32 = 3;

const DEFAULT_GLUE_SCREEN: &str = "CharacterSelect";

pub fn is_standard(active_game_mode: i32) -> bool {
    let active = active_game_mode == STANDARD;
    active
}

/// A game-rule key. Enum IDs are canonical on Forever; legacy names remain
/// available for existing host fixtures and profiles that use name-based rules.
#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum GameRuleKey {
    Id(i32),
    Name(String),
}

/// Backing state for the `C_GameRules` namespace. Each rule has a float / int /
/// string representation in one map entry so every getter reads the same value.
#[derive(Debug, Clone, PartialEq)]
pub struct GameRulesState {
    /// Currently active `Enum.GameMode` value.
    pub active_game_mode: i32,
    pub characterless_login_active: bool,
    /// Legacy glue screen fixture, defaulting to `"CharacterSelect"`.
    /// Retail/PTR/Forever use the R60 display rows instead.
    pub glue_screen_name: String,
    pub display: GameModeDisplayState,
    /// Server-supplied rule-set marker; zero means no current rule set.
    pub rule_set_marker: i32,
    /// Sparse rules keyed by Enum ID or a required legacy name. Missing = inactive.
    pub rules: HashMap<GameRuleKey, GameRuleValue>,
    /// INFERRED (simulator mapping): host type tags for numeric-ID rules; tags override integer storage.
    /// Native settings packet ingestion remains UNKNOWN (R88ap.3).
    #[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
    pub non_integer_rule_ids: std::collections::HashSet<i32>,
    /// Supplied PTR capabilities, not inferred native realm/account defaults.
    pub hardcore_active: bool,
    pub self_found_allowed: bool,
    pub sd_hd_toggle_enabled: bool,
    pub account_has_sd_enabled: bool,
    /// Last supplied SD/HD selection origin, with no native telemetry policy.
    pub sd_toggle_usage_location: Option<i32>,
    /// `Enum.EventRealmQueues` flags; `0 = None` outside event realms.
    pub event_realm_queues: i32,
    /// Independent host capability for mainline lobby entry.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    mainline_lobby_queue_enabled: bool,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    mainline_lobby: LobbyQueue,
    /// R50 observed setter effects; no assumed native initial choice.
    pub experience_preset_changed: bool,
    pub classic_experience_chosen: Option<bool>,
    /// Observed in-game experience preset, separate from the pre-login setter.
    #[cfg(feature = "client-wowforever")]
    pub classic_experience_observed: Option<bool>,
}

impl Default for GameRulesState {
    fn default() -> Self {
        Self {
            characterless_login_active: false,
            active_game_mode: STANDARD,
            glue_screen_name: DEFAULT_GLUE_SCREEN.into(),
            display: Default::default(),
            rule_set_marker: 0,
            rules: HashMap::new(),
            #[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
            non_integer_rule_ids: Default::default(),
            hardcore_active: false,
            self_found_allowed: false,
            sd_hd_toggle_enabled: false,
            account_has_sd_enabled: false,
            sd_toggle_usage_location: None,
            event_realm_queues: 0,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            mainline_lobby_queue_enabled: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            mainline_lobby: Default::default(),
            experience_preset_changed: false,
            classic_experience_chosen: None,
            #[cfg(feature = "client-wowforever")]
            classic_experience_observed: None,
        }
    }
}

/// A single `C_GameRules` rule value. Stored as all three interpretations
/// (float/int/string) so each getter returns the "correct" form without a
/// parse step. Admin `A_Admin.SetGameRule(name, value)` fills the right
/// fields based on the Lua type passed in.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GameRuleValue {
    /// Original integer-valued input, without coercing string or boolean rules.
    pub integer_value: Option<i64>,
    pub as_float: f64,
    pub as_int: i64,
    pub as_string: String,
}

impl GameRuleValue {
    pub fn from_number(number: f64) -> Self {
        let is_integer = number.fract() == 0.0;
        let fits_integer = (i64::MIN as f64..-(i64::MIN as f64)).contains(&number);
        Self {
            integer_value: (is_integer && fits_integer).then_some(number as i64),
            as_float: number,
            as_int: number as i64,
            as_string: number.to_string(),
        }
    }

    pub fn true_marker() -> Self {
        Self {
            integer_value: None,
            as_float: 1.0,
            as_int: 1,
            as_string: "true".into(),
        }
    }

    pub fn from_text(text: String) -> Self {
        let as_float = text.parse::<f64>().unwrap_or(0.0);
        let as_int = text.parse::<i64>().unwrap_or(as_float as i64);
        Self {
            integer_value: None,
            as_float,
            as_int,
            as_string: text,
        }
    }

    pub fn shifted_float(&self, decimal_places: i32) -> f64 {
        self.as_float / 10f64.powi(decimal_places.max(0))
    }

    pub fn is_active(&self) -> bool {
        match self.integer_value {
            Some(integer) => integer != 0,
            None => self.as_float != 0.0 && !self.as_float.is_nan(),
        }
    }
}

impl GameRulesState {
    pub fn is_plunderstorm(&self) -> bool {
        self.active_game_mode == PLUNDERSTORM
    }

    pub fn is_wowhack(&self) -> bool {
        self.active_game_mode == WOWHACK
    }

    pub fn set_active_game_mode(
        &mut self,
        mode: i32,
        glue: Option<String>,
        uses_display_rows: bool,
    ) {
        self.active_game_mode = mode;
        if uses_display_rows {
            self.display.replace_glue_screen_override(mode, glue);
        } else {
            self.glue_screen_name = glue.unwrap_or_else(|| DEFAULT_GLUE_SCREEN.into());
        }
    }

    pub fn set_rule(&mut self, key: GameRuleKey, value: Option<GameRuleValue>) {
        if let Some(value) = value {
            self.rules.insert(key, value);
        } else {
            self.rules.remove(&key);
        }
    }

    pub fn rule_is_active(&self, key: &GameRuleKey, require_active_value: bool) -> bool {
        self.rules
            .get(key)
            .is_some_and(|value| !require_active_value || value.is_active())
    }

    pub fn numeric_rule_is_active_by_id(&self, id: i32, resolved: Option<&GameRuleKey>) -> bool {
        self.rules
            .get(&GameRuleKey::Id(id))
            .or_else(|| resolved.and_then(|key| self.rules.get(key)))
            .is_some_and(GameRuleValue::is_active)
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
impl GameRulesState {
    pub fn mainline_lobby_queue_enabled(&self) -> bool {
        self.mainline_lobby_queue_enabled
    }

    pub fn set_mainline_lobby_queue_enabled(&mut self, enabled: bool) {
        self.mainline_lobby_queue_enabled = enabled;
    }

    pub fn mainline_lobby(&self) -> &LobbyQueue {
        &self.mainline_lobby
    }

    pub fn mainline_lobby_mut(&mut self) -> &mut LobbyQueue {
        &mut self.mainline_lobby
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_mode_predicates_follow_the_active_mode() {
        let mut rules = GameRulesState::default();
        assert!(is_standard(rules.active_game_mode));
        rules.set_active_game_mode(PLUNDERSTORM, None, true);
        assert!(!is_standard(rules.active_game_mode));
        assert!(rules.is_plunderstorm());
        rules.set_active_game_mode(WOWHACK, None, true);
        assert!(!rules.is_plunderstorm());
        assert!(rules.is_wowhack());
    }

    #[test]
    fn integer_activation_takes_precedence_over_float() {
        let mut value = GameRuleValue {
            integer_value: Some(0),
            as_float: 0.5,
            ..Default::default()
        };
        assert!(!value.is_active());
        value.integer_value = Some(-1);
        value.as_float = f64::NAN;
        assert!(value.is_active());
        value.integer_value = None;
        assert!(!value.is_active());
        assert!(GameRuleValue::from_number(-0.5).is_active());
        assert!(!GameRuleValue::from_number(-0.0).is_active());
    }

    #[test]
    fn active_value_and_presence_are_distinct() {
        let mut rules = GameRulesState::default();
        let name = GameRuleKey::Name("Hardcore".into());
        let id = GameRuleKey::Id(10);
        assert!(!rules.rule_is_active(&name, false));
        rules.set_rule(name.clone(), Some(GameRuleValue::from_number(1.0)));
        assert!(rules.numeric_rule_is_active_by_id(10, Some(&name)));
        rules.set_rule(id.clone(), Some(GameRuleValue::from_number(0.0)));
        assert!(rules.rule_is_active(&id, false));
        assert!(!rules.numeric_rule_is_active_by_id(10, Some(&name)));
        rules.set_rule(id.clone(), None);
        assert!(!rules.rule_is_active(&id, false));
        assert!(rules.numeric_rule_is_active_by_id(10, Some(&name)));
    }
}
