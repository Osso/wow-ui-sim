//! Game-mode, rule, display and lobby state, independent of the simulator runtime.

mod display;
mod forever_rules;
mod forever_start;
mod lobby;
mod ptr_rules;

pub use display::{GameModeDisplayState, GameModeRow};
pub use forever_rules::{FOREVER_GAME_RULES, forever_accepts_rule_id};
use forever_start::FOREVER_START_RULES;
pub use lobby::LobbyQueue;
pub use ptr_rules::PTR_GAME_RULES;
use std::collections::HashMap;

// Values published by Enum.GameMode.
pub const STANDARD: i32 = 1;
pub const PLUNDERSTORM: i32 = 2;
pub const WOWHACK: i32 = 3;

const DEFAULT_GLUE_SCREEN: &str = "CharacterSelect";

/// The scale factor for eight decimal places. VERIFIED on Forever (item 73, addendum): these
/// bits, which are not `1e-8_f32`. UNKNOWN on Retail and the other clients.
const EIGHT_PLACES_SCALE: f32 = if cfg!(feature = "client-wowforever") {
    f32::from_bits(0x322b_cc79)
} else {
    1e-8
};

pub fn is_standard(active_game_mode: i32) -> bool {
    active_game_mode == STANDARD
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
    /// Supplied PTR capabilities, not inferred native realm/account defaults.
    pub sd_hd_toggle_enabled: bool,
    pub account_has_sd_enabled: bool,
    /// Splash screen values of the server, PTR only (answer 465). `None` when it sent none.
    pub splash_game_mode: Option<i32>,
    pub splash_game_mode_record: Option<i32>,
    pub show_game_mode_splash: bool,
    /// The splash screen of the game mode was open since the client started, PTR only.
    pub splash_already_shown: bool,
    /// Last supplied SD/HD selection origin, with no native telemetry policy.
    pub sd_toggle_usage_location: Option<i32>,
    /// `Enum.EventRealmQueues` flags; `0 = None` outside event realms.
    pub event_realm_queues: i32,
    /// Independent host capability for mainline lobby entry.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub mainline_lobby_queue_enabled: bool,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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
            rules: starting_rules(),
            sd_hd_toggle_enabled: false,
            account_has_sd_enabled: false,
            splash_game_mode: None,
            splash_game_mode_record: None,
            show_game_mode_splash: false,
            splash_already_shown: false,
            sd_toggle_usage_location: None,
            event_realm_queues: 0,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            mainline_lobby_queue_enabled: false,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            mainline_lobby: Default::default(),
            experience_preset_changed: false,
            classic_experience_chosen: None,
            #[cfg(feature = "client-wowforever")]
            classic_experience_observed: None,
        }
    }
}

/// The rules that the simulated server has sent at the start. The client has no default list
/// (item 352), so each entry is a value of the server.
fn starting_rules() -> HashMap<GameRuleKey, GameRuleValue> {
    if !cfg!(feature = "client-wowforever") {
        return HashMap::new();
    }
    FOREVER_START_RULES
        .iter()
        .map(|&(id, value)| (GameRuleKey::Id(id), value.into()))
        .collect()
}

/// A single `C_GameRules` rule value. Stored as all three interpretations
/// (float/int/string) so each getter returns the "correct" form without a
/// parse step. Admin `A_Admin.SetGameRule(name, value)` fills the right
/// fields based on the Lua type passed in.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GameRuleValue {
    /// The value of an integer rule. `None` marks a rule of another type (float, boolean, text),
    /// which has no number for Lua. This is the only record of the rule type.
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

    /// Only an integer rule has a numeric value; every other rule reads 0. VERIFIED on Retail
    /// and Forever, INFERRED elsewhere (item 73): the native code scales in `f32`, by one factor
    /// for each eight places and by 0.1 for each remaining place. The rounding order is UNKNOWN.
    pub fn scaled_integer(&self, decimal_places: u32) -> f32 {
        let value = self.integer_value.map_or(0.0, |integer| integer as f32);
        let scaled = value * EIGHT_PLACES_SCALE.powi((decimal_places / 8) as i32);
        (0..decimal_places % 8).fold(scaled, |scaled, _| scaled * 0.1)
    }

    /// The stored bits, which the native strata lookup reads without a type check
    /// (VERIFIED on Retail and Forever, item 73).
    pub fn raw_payload(&self) -> i64 {
        self.integer_value
            .unwrap_or_else(|| i64::from((self.as_float as f32).to_bits()))
    }

    /// A nonzero value; NaN is not active. VERIFIED on Retail and Forever, INFERRED
    /// elsewhere (item 73).
    fn is_active(&self) -> bool {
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

    pub fn rule_is_active(&self, key: &GameRuleKey) -> bool {
        self.rules.get(key).is_some_and(GameRuleValue::is_active)
    }

    /// The value of a rule that the client reads by a fixed id: 0 when the rule is not active, and 1
    /// for an active rule that is not an integer. Some profiles store the rule by its name.
    pub fn fixed_rule_value(&self, id: i32, name: &str) -> i64 {
        self.rules
            .get(&GameRuleKey::Id(id))
            .or_else(|| self.rules.get(&GameRuleKey::Name(name.to_owned())))
            .map_or(0, |rule| {
                rule.integer_value
                    .unwrap_or_else(|| i64::from(rule.is_active()))
            })
    }

    pub fn numeric_rule_is_active_by_id(&self, id: i32, resolved: Option<&GameRuleKey>) -> bool {
        self.rules
            .get(&GameRuleKey::Id(id))
            .or_else(|| resolved.and_then(|key| self.rules.get(key)))
            .is_some_and(GameRuleValue::is_active)
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
impl GameRulesState {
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
    fn only_forever_starts_with_rules_and_each_one_is_active_and_accepted() {
        let state = GameRulesState::default();
        let expected = if cfg!(feature = "client-wowforever") {
            41
        } else {
            0
        };
        assert_eq!(state.rules.len(), expected);
        for key in state.rules.keys() {
            assert!(state.rule_is_active(key), "{key:?}");
            assert!(matches!(key, GameRuleKey::Id(id) if forever_accepts_rule_id(*id)));
        }
    }

    #[test]
    fn numeric_activation_rejects_nan_and_zero() {
        assert!(!GameRuleValue::from_number(f64::NAN).is_active());
        assert!(GameRuleValue::from_number(-0.5).is_active());
        assert!(!GameRuleValue::from_number(-0.0).is_active());
    }

    #[test]
    fn only_integer_rules_scale_by_decimal_places() {
        let scale = |number, places| GameRuleValue::from_number(number).scaled_integer(places);
        assert_eq!(scale(125.0, 0), 125.0);
        assert_eq!(scale(125.0, 2), 1.25);
        assert_eq!(scale(-3.0, 1), -0.3);
        assert!((scale(5e8, 9) - 0.5).abs() < 1e-6);
        assert_eq!(scale(125.0, u32::MAX), 0.0);
        assert_eq!(scale(1.5, 0), 0.0);
        assert_eq!(GameRuleValue::from_text("80".into()).scaled_integer(0), 0.0);
        assert_eq!(GameRuleValue::true_marker().scaled_integer(0), 0.0);
    }

    #[test]
    fn raw_payload_of_a_float_is_its_bits() {
        assert_eq!(GameRuleValue::from_number(4.0).raw_payload(), 4);
        assert_eq!(GameRuleValue::from_number(1.5).raw_payload(), 0x3fc0_0000);
        let bits_four = GameRuleValue::from_number(f64::from(f32::from_bits(4)));
        assert_eq!(bits_four.raw_payload(), 4);
    }

    #[test]
    fn a_rule_with_value_zero_is_not_active() {
        let mut rules = GameRulesState::default();
        let name = GameRuleKey::Name("Hardcore".into());
        let id = GameRuleKey::Id(10);
        assert!(!rules.rule_is_active(&name));
        rules.set_rule(name.clone(), Some(GameRuleValue::from_number(1.0)));
        assert!(rules.numeric_rule_is_active_by_id(10, Some(&name)));
        rules.set_rule(id.clone(), Some(GameRuleValue::from_number(0.0)));
        assert!(!rules.rule_is_active(&id));
        assert!(!rules.numeric_rule_is_active_by_id(10, Some(&name)));
        rules.set_rule(id.clone(), None);
        assert!(rules.rule_is_active(&name));
        assert!(rules.numeric_rule_is_active_by_id(10, Some(&name)));
    }

    #[test]
    fn a_fixed_rule_reads_both_kinds_of_key_and_counts_a_bool_as_one() {
        let mut rules = GameRulesState::default();
        rules.set_rule(GameRuleKey::Id(157), None);
        assert_eq!(rules.fixed_rule_value(157, "LootMethodStyle"), 0);
        let name = GameRuleKey::Name("LootMethodStyle".into());
        rules.set_rule(name, Some(GameRuleValue::from_number(2.0)));
        assert_eq!(rules.fixed_rule_value(157, "LootMethodStyle"), 2);
        let id = GameRuleKey::Id(157);
        rules.set_rule(id.clone(), Some(GameRuleValue::true_marker()));
        assert_eq!(rules.fixed_rule_value(157, "LootMethodStyle"), 1);
        rules.set_rule(id, Some(GameRuleValue::from_number(0.0)));
        assert_eq!(rules.fixed_rule_value(157, "LootMethodStyle"), 0);
    }
}
