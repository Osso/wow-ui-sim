//! Character stats, player state, world/instance state, and related helpers.

use crate::lua_api::start_pools::start_health;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use crate::base_attributes::{Character, base_attributes};
use crate::client_profile::{DEFAULT_MAX_PLAYER_LEVEL, capped_character_level};
use crate::items::ItemOverrides;
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::state_defaults::default_equipped_items;

use super::collections::{
    EquippedItem, GreatVaultActivity, HeirloomData, MailDraftAttachment, MailMessage,
    MailStationery, MountData, PetData, PremadeListing, ToyData, TransmogAppearance,
    WarbandSceneData,
};

/// Computed character stats (base + gear).
#[derive(Debug, Clone, Default)]
pub struct CharacterStats {
    pub strength: f64,
    pub agility: f64,
    pub stamina: f64,
    pub intellect: f64,
    /// Zero on Retail, PTR and Mists.
    pub spirit: f64,
    /// Forever-only explicit row modifiers; zero means no modeled source contributes.
    #[cfg(modern_retail_api)]
    pub ranged_hit_modifier_pct: f64,
    #[cfg(modern_retail_api)]
    pub armor_penetration: f64,
    /// Explicit penetration amount; unconfigured zero is a simulator guess.
    pub spell_penetration: f64,
    /// Explicit conversion percentage, not converted attack power.
    pub spell_power_to_attack_power: f64,
    /// Explicit reverse conversion percentage, not converted spell power.
    pub attack_power_to_spell_power: f64,
    /// Explicit durability-loss reduction percentage; default zero is a guess.
    #[cfg(feature = "explicit-stat-inputs")]
    pub sturdiness_pct: f64,
    #[cfg(feature = "client-wowforever")]
    pub quiver_haste_pct: f64,
    /// Forever-only supplied final dodge chance in percentage points.
    /// `None` preserves the agility-derived producer on every profile; a
    /// supplied value overrides it only on Forever (audit ui63). The
    /// `Option` keeps "absent" distinct from an explicit zero, and it is
    /// carried across `compute` recomputes like the other host inputs.
    #[cfg(feature = "client-wowforever")]
    pub dodge_chance: Option<f64>,
    /// Forever-only supplied defense-skill modifier (skill points).
    /// `None` means no modeled source contributes, so `UnitDefenseSkill`
    /// keeps its zero modifier; a supplied value may be negative.
    #[cfg(feature = "client-wowforever")]
    pub defense_modifier: Option<f64>,
    /// Explicit percentages and amounts below: independent host inputs, zero when
    /// unconfigured. Units are simulator policy, not derived from ratings or armor.
    pub block_chance: f64,
    /// Host-supplied final parry chance and attribute contribution (percentage points).
    pub parry_chance: f64,
    pub parry_chance_from_attribute: f64,
    pub shield_block: f64,
    pub hit_modifier: f64,
    /// WM99: independent stored off-hand modifier, not equipment-derived.
    /// Percent units and unseeded zero are inferred scenario policy.
    pub offhand_hit_modifier: f64,
    pub spell_hit_modifier: f64,
    /// Main-hand, off-hand, ranged.
    pub expertise: [f64; 3],
    /// Main-hand, off-hand, ranged; not converted from `expertise`.
    pub expertise_percent: [f64; 3],
    pub mod_resilience_damage_reduction: f64,
    pub pvp_power_damage: f64,
    pub pvp_power_healing: f64,
    /// Main-hand swing time in seconds.
    pub attack_speed: f64,
    /// Off-hand swing time; None when no off-hand weapon is modeled.
    pub offhand_attack_speed: Option<f64>,
    pub armor: i32,
    pub crit_rating: i32,
    pub haste_rating: i32,
    pub mastery_rating: i32,
    pub versatility_rating: i32,
    pub speed_rating: i32,
    pub avoidance_rating: i32,
    pub leech_rating: i32,
}

impl CharacterStats {
    /// Compute stats from base class stats + equipped item levels.
    /// Uses a simplified model: each equipped piece contributes stats proportional to ilvl.
    pub(crate) fn compute(
        equipped_items: &HashMap<i32, EquippedItem>,
        overrides: &ItemOverrides,
        character: Character,
    ) -> Self {
        let mut stats = Self::base_stats();
        stats.set_attributes(equipped_items, overrides, character);
        let total_ilvl = Self::total_equipped_ilvl(equipped_items, overrides);
        Self::apply_secondary_and_armor(&mut stats, equipped_items, total_ilvl);
        stats
    }

    /// Recompute derived stats while carrying host-supplied defense inputs.
    /// `compute` builds a fresh snapshot, so without this carry an equip
    /// would silently reset a supplied dodge/parry/defense value (ui63).
    #[cfg(feature = "client-wowforever")]
    pub(crate) fn recompute_preserving_defense_inputs(
        &mut self,
        equipped_items: &HashMap<i32, EquippedItem>,
        overrides: &ItemOverrides,
        character: Character,
    ) {
        let carried = DefenseInputs::from_stats(&*self);
        *self = Self::compute(equipped_items, overrides, character);
        carried.apply_to(&mut *self);
    }

    /// The attributes of the character and its items.
    pub(crate) fn set_attributes(
        &mut self,
        equipped_items: &HashMap<i32, EquippedItem>,
        overrides: &ItemOverrides,
        character: Character,
    ) {
        [
            self.strength,
            self.agility,
            self.stamina,
            self.intellect,
            self.spirit,
        ] = base_attributes(character);
        let total_ilvl = Self::total_equipped_ilvl(equipped_items, overrides);
        Self::apply_primary_stats(self, character.class_index, total_ilvl);
    }

    fn base_stats() -> Self {
        Self {
            // INFERRED R88h74: retain the previous baseline without treating raw Strength as a percentage.
            parry_chance: 5.0,
            attack_speed: 2.0,
            offhand_attack_speed: Some(2.0),
            armor: 1200,
            ..Self::default()
        }
    }

    fn total_equipped_ilvl(
        equipped_items: &HashMap<i32, EquippedItem>,
        overrides: &ItemOverrides,
    ) -> f64 {
        equipped_items
            .values()
            .filter_map(|e| overrides.item_info(e.item_id))
            .map(|item| item.item_level as f64)
            .sum()
    }

    /// Add primary stat from gear based on class (Str/Agi/Int).
    /// INFERRED (R88h272 pending, audit retail-visible-ui-63 rank 1): native
    /// primary stats are integral, so the modeled gear contribution is
    /// truncated to a whole number here rather than at publication.
    fn apply_primary_stats(stats: &mut Self, class_index: i32, total_ilvl: f64) {
        let primary_from_gear = (total_ilvl * 1.2).trunc();
        let stamina_from_gear = (total_ilvl * 1.8).trunc();
        match class_index {
            1 | 2 | 6 => stats.strength += primary_from_gear, // Warrior/Paladin/DK
            3 | 4 | 10 | 12 => stats.agility += primary_from_gear, // Hunter/Rogue/Monk/DH
            _ => stats.intellect += primary_from_gear,        // casters
        }
        stats.stamina += stamina_from_gear;
    }

    fn apply_secondary_and_armor(
        stats: &mut Self,
        equipped_items: &HashMap<i32, EquippedItem>,
        total_ilvl: f64,
    ) {
        let secondary = total_ilvl * 0.15;
        stats.crit_rating = secondary as i32;
        stats.haste_rating = (secondary * 0.9) as i32;
        stats.mastery_rating = (secondary * 1.1) as i32;
        stats.versatility_rating = (secondary * 0.7) as i32;
        let armor_slots = equipped_items
            .keys()
            .filter(|s| matches!(**s, 1 | 3 | 5 | 6 | 7 | 8 | 9 | 10))
            .count();
        stats.armor += (armor_slots as i32) * 4500;
    }

    pub fn crit_pct(&self) -> f64 {
        self.crit_rating as f64 / 180.0
    }
    pub fn haste_pct(&self) -> f64 {
        self.haste_rating as f64 / 170.0
    }
    pub fn mastery_pct(&self) -> f64 {
        self.mastery_rating as f64 / 130.0
    }
    /// INFERRED (player guides): half of the damage bonus.
    pub fn versatility_reduction_pct(&self) -> f64 {
        self.versatility_pct() / 2.0
    }

    pub fn versatility_pct(&self) -> f64 {
        self.versatility_rating as f64 / 205.0
    }
}

/// Host-supplied Forever defense and hit inputs carried across recomputes.
#[cfg(feature = "client-wowforever")]
#[derive(Debug, Clone, Copy)]
struct DefenseInputs {
    dodge_chance: Option<f64>,
    defense_modifier: Option<f64>,
    parry_chance: f64,
    hit_modifier: f64,
    offhand_hit_modifier: f64,
    ranged_hit_modifier_pct: f64,
    spell_hit_modifier: f64,
}

#[cfg(feature = "client-wowforever")]
impl DefenseInputs {
    fn from_stats(stats: &CharacterStats) -> Self {
        Self {
            dodge_chance: stats.dodge_chance,
            defense_modifier: stats.defense_modifier,
            parry_chance: stats.parry_chance,
            hit_modifier: stats.hit_modifier,
            offhand_hit_modifier: stats.offhand_hit_modifier,
            ranged_hit_modifier_pct: stats.ranged_hit_modifier_pct,
            spell_hit_modifier: stats.spell_hit_modifier,
        }
    }

    fn apply_to(self, stats: &mut CharacterStats) {
        stats.dodge_chance = self.dodge_chance;
        stats.defense_modifier = self.defense_modifier;
        stats.parry_chance = self.parry_chance;
        stats.hit_modifier = self.hit_modifier;
        stats.offhand_hit_modifier = self.offhand_hit_modifier;
        stats.ranged_hit_modifier_pct = self.ranged_hit_modifier_pct;
        stats.spell_hit_modifier = self.spell_hit_modifier;
    }
}

/// Explicit per-second regeneration inputs; missing pools use zero by simulator policy.
#[cfg(feature = "explicit-stat-inputs")]
#[derive(Debug, Clone, Copy, Default)]
pub struct PowerRegen {
    pub base: f64,
    pub casting: f64,
}

/// Effective and base AP in the documented PlayerEffectiveAttackPower return order.
#[cfg(feature = "explicit-stat-inputs")]
#[derive(Debug, Clone, Copy)]
pub struct EffectiveAttackPower {
    pub main_hand: f64,
    pub off_hand: f64,
    pub ranged: f64,
    pub base: f64,
    pub base_ranged: f64,
}

/// Independent weapon contributions; these are not total/effective attack power.
#[cfg(feature = "explicit-stat-inputs")]
#[derive(Debug, Clone, Copy, Default)]
pub struct WeaponAttackPower {
    pub main_hand: f64,
    pub off_hand: f64,
    pub ranged: f64,
}

/// Player character state: identity, combat, power, health, buffs, spec.
#[derive(Debug, Clone, Copy, Default)]
pub struct SecondaryPowerState {
    pub current: i32,
    pub max: i32,
}

/// One map entry in a player's Mythic+ rating summary.
/// Mirrors `C_PlayerInfo.MythicPlusRatingMapSummary`.
#[derive(Debug, Clone)]
pub struct MythicPlusRatingMapSummary {
    pub challenge_mode_id: i32,
    pub map_score: f64,
    pub best_run_level: i32,
    pub best_run_duration_ms: i64,
    pub finished_success: bool,
}

/// Overall Mythic+ rating summary for the player.
/// Mirrors `C_PlayerInfo.MythicPlusRatingSummary`.
#[derive(Debug, Clone)]
pub struct MythicPlusRatingSummary {
    pub current_season_score: f64,
    pub runs: Vec<MythicPlusRatingMapSummary>,
}

/// Simulated player movement flags (all false = stationary).
#[derive(Debug, Clone, Default)]
pub struct MovementState {
    pub moving: bool,
    pub manual_moving: bool,
    pub auto_running: bool,
    pub steering: bool,
    /// `MouselookStart` holds mouse look.
    pub mouselook_held: bool,
    /// `TurnOrActionStart` holds mouse look.
    pub turn_or_action_held: bool,
    /// `SetMoveEnabled` took the movement input away.
    pub move_disabled: bool,
    /// `SetGamePadFreeLook`: the camera mode of the gamepad.
    pub gamepad_free_look: bool,
    /// Held descent input, independent of whether it produces movement.
    pub descending: bool,
    pub walking: bool,
    pub sitting: bool,
    pub mounted: bool,
    pub flying: bool,
    pub falling: bool,
    pub swimming: bool,
    /// The riding skill (75 to 375), for the speed of a mount. `None`: enough for each mount.
    pub riding_skill: Option<u32>,
}

impl MovementState {
    /// Replace host movement observation and reset command-held movement.
    pub fn supply_moving(&mut self, moving: bool) {
        self.moving = moving;
        self.manual_moving = moving;
        self.auto_running = false;
        self.steering = false;
        self.descending = false;
    }

    pub fn mouselooking(&self) -> bool {
        self.mouselook_held || self.turn_or_action_held
    }

    pub fn refresh_translation(&mut self) {
        let ground_command = self.manual_moving || self.auto_running || self.steering;
        let ground_input = ground_command && !self.move_disabled;
        // INFERRED: only flight or swimming turns a descent request into translation.
        let descent_moves = self.descending && (self.flying || self.swimming);
        self.moving = ground_input || descent_moves;
        if ground_input {
            self.sitting = false;
        }
    }
}

/// Simulator-assumed speed capabilities, in yards per second.
#[derive(Debug, Clone)]
pub struct MovementSpeeds {
    pub walk: f64,
    pub run: f64,
    pub flight: f64,
    pub swim: f64,
}

impl Default for MovementSpeeds {
    fn default() -> Self {
        Self {
            walk: 2.5, // VERIFIED (R88h229, Retail 70688 movement initializer).
            run: 7.0,
            flight: 7.0,
            swim: 4.722222,
        }
    }
}

/// Level of the seeded paladin: 70, or the level cap of a client that ends below
/// it (Era and Anniversary, 60).
const SEEDED_PLAYER_LEVEL: i32 = capped_character_level(70);

/// Player character state: identity, combat, power, health, buffs, spec.
///
/// `Default` is derived: every field is its zero/empty value. The seeded
/// paladin preset lives in [`PlayerState::seeded`].
#[derive(Debug, Clone, Default)]
pub struct PlayerState {
    /// Main action bar as last seeded for the class; a bar that differs is the user's.
    pub seeded_action_bars: HashMap<u32, u32>,
    /// Explicit active-player input for the native guild-info permission predicate.
    pub present: bool,
    /// R88h223: supplied state of the PvP quest gate; native meaning UNKNOWN.
    pub quest_pvp_gate_blocked: bool,
    pub name: String,
    /// The GUID of the played character: the GUID of its row in the character list.
    pub guid: String,
    /// Supplied local surname; Forever UnitName queries return it separately.
    pub surname: Option<String>,
    /// Supplied local realm; None preserves the simulator's existing realm defaults.
    pub realm_name: Option<String>,
    /// Simulator name policy; defaults false, not an inferred native default.
    pub regional_unique_names_enabled: bool,
    /// Supplied surname visibility; None leaves the native policy unknown.
    pub should_display_surname: Option<bool>,
    /// Configured graveyard-port availability; false for the seeded alive player.
    pub can_port_graveyard: bool,
    pub health: i32,
    pub health_max: i32,
    /// INFERRED R88ch: supplied current stagger damage amount for this unit.
    pub stagger_amount: f64,
    pub class_index: i32,
    pub race_index: usize,
    /// The faction that a player of a neutral race joined.
    pub joined_faction: Option<&'static str>,
    /// `sun` or `moon`: where the balance energy of a druid goes. `None`: not yet decided.
    #[cfg(feature = "client-mists")]
    pub eclipse_direction: Option<&'static str>,
    /// Server-provided eligibility to enter the alternate leveling timeline.
    pub chromie_time_eligible: bool,
    /// Current display race override; absence means the character's native race.
    pub displayed_race_id: Option<u32>,
    pub mirror_image: bool,
    pub returning_character: bool,
    /// `FactionTemplate` flags by race ID that replace the client data; empty by default.
    pub guild_faction_group_flags: HashMap<i32, u32>,
    pub level: i32,
    /// Supplied effective-level field; zero selects the ordinary `level`, matching
    /// the native standard interface (WM97c A).
    pub effective_level: i32,
    pub sex: i32,
    pub power: i32,
    pub power_max: i32,
    pub power_type: i32,
    /// The base mana that the host supplies; `None` uses the table (`crate::base_mana`).
    pub supplied_base_mana: Option<i32>,
    /// Secondary power pools keyed by Enum.PowerType value (e.g. Holy Power).
    pub secondary_powers: HashMap<i32, SecondaryPowerState>,
    #[cfg(modern_retail_api)]
    pub essence_fraction: f64,
    /// INFERRED (R88dy, native evidence pending): supplied display modifiers by PowerType.
    #[cfg(community_api)]
    pub power_display_modifiers: HashMap<i32, f64>,
    /// Explicit regen pairs indexed by power type; no mana/player-stat alias.
    #[cfg(feature = "explicit-stat-inputs")]
    pub power_regen: HashMap<i32, PowerRegen>,
    /// None returns no values, a simulator guess for unavailable effective AP.
    #[cfg(feature = "explicit-stat-inputs")]
    pub effective_attack_power: Option<EffectiveAttackPower>,
    /// Target of the last combo input. Clients without target-bound points do not read it.
    pub combo_points_target_guid: Option<String>,
    pub in_combat: bool,
    pub afk_message: Option<String>,
    pub dnd_message: Option<String>,
    pub is_resting: bool,
    pub money: i64,
    pub item_level: f32,
    pub minimum_item_level: i32,
    pub equipped_items: HashMap<i32, EquippedItem>,
    /// The item that the player uses as ammo. It stays in the bags and is not worn.
    pub ammo_item_id: Option<u32>,
    pub stats: CharacterStats,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub glancing_inputs: super::super::globals::real::glancing::GlancingInputs,
    /// The PvP choice of the player (`GetPVPDesired`).
    pub pvp_enabled: bool,
    /// The PvP flag (`UnitIsPVP`), independent of the choice (R88h264).
    pub pvp_actual: bool,
    pub honor_level: i32,
    pub buffs: Vec<AuraInfo>,
    pub movement: MovementState,
    pub movement_speeds: MovementSpeeds,
    /// Explicit player orientation in radians; unknown initially by simulator policy.
    pub facing: Option<f64>,
    pub active_spec_index: i32,
    pub pending_spec_change: Option<i32>,
    /// Current scenario activation ID; the native value is UNKNOWN (R88h223).
    pub specialization_activation_spell_id: u32,
    /// Mail inbox.
    pub inbox: Vec<MailMessage>,
    pub pending_mail_senders: [Option<String>; 3],
    /// Supplied stationery catalog; empty by simulator scenario default.
    pub stationery_catalog: Vec<MailStationery>,
    /// Selected zero-based catalog index for this session.
    pub selected_stationery: Option<usize>,
    /// Items attached to outgoing mail (12 slots max).
    pub send_mail_items: [Option<MailDraftAttachment>; 12],
    /// Money attached to outgoing mail (copper).
    pub send_mail_money: u64,
    /// COD amount on outgoing mail (copper).
    pub send_mail_cod: u64,
    /// `MAIL_LOCK_SEND_ITEMS` waits for its answer. One flag for the letter, without a slot.
    pub mail_refund_request_open: bool,
    /// True while the send-mail tab is selected.
    pub send_mail_showing: bool,
    /// True while the Open All Mail helper is processing inbox contents.
    pub opening_all_mail: bool,
    /// True while a synchronous retrieval and its notifications are in flight.
    pub mail_command_pending: bool,
    /// Counter for generating unique mail IDs.
    pub next_mail_id: u64,
    /// Current experience within the player's level. Drives `UnitXP("player")`.
    pub xp: i64,
    /// Experience required to ding the next level. Drives `UnitXPMax("player")`.
    pub xp_max: i64,
    /// Explicit WantsAlteredForm input; false by inferred simulator default,
    /// independent of race, stance, barber data and legacy alternate-form flags.
    pub wants_altered_form: bool,
    /// True when the player is currently in their alternate form (e.g. worgen, druid).
    pub is_alternate_form: bool,
    /// True when the alternate form is the default/native form.
    pub alternate_form_is_default: bool,
    /// True when the player is eligible for the New Player Experience.
    pub is_npe_eligible: bool,
    /// True when the player is restricted by NPE (starter zone limits).
    pub is_npe_restricted: bool,
    /// True when the player is currently in the Returning Player Experience.
    pub is_in_rpe: bool,
    /// Supplied Traveler's Log availability. `None`: the condition of the client decides.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub travelers_log_available: Option<bool>,
    /// Mythic+ rating summary for the player. None = no rating data.
    pub mythic_plus_rating_summary: Option<MythicPlusRatingSummary>,
    /// True when the player is occupying a vehicle/possess slot. Drives
    /// `MainMenuBarVehicleLeaveButton` visibility together with `on_taxi`.
    pub in_vehicle: bool,
    /// True when the player is the *controlling* occupant of the vehicle —
    /// the case `UnitControllingVehicle("player")` reports.
    pub controlling_vehicle: bool,
    /// True when the override action bar / vehicle UI is currently shown.
    /// Drives `UnitHasVehicleUI` and `PossessActionBarMixin:Update`.
    pub has_vehicle_ui: bool,
    /// True when the player is on a flight master taxi route.
    pub on_taxi: bool,
    /// Latched true after the player clicks the leave button while on taxi.
    /// Surfaced for tests to assert that `TaxiRequestEarlyLanding` fired.
    pub taxi_early_landing_requested: bool,
    /// Skin/style identifier for the player's current vehicle UI. `None`
    /// surfaces as the empty string — the sentinel `ActionBarController`
    /// uses to swap between `MainActionBar` and a skinned `OverrideActionBar`.
    pub vehicle_skin: Option<String>,
}

/// The realm of a player without a supplied realm.
pub const DEFAULT_REALM_NAME: &str = "SimRealm";

impl PlayerState {
    /// `Alliance`, `Horde`, or `Neutral` for a neutral race before the choice.
    pub fn faction(&self) -> &'static str {
        let race = crate::lua_api::game_data::RACE_DATA.get(self.race_index);
        let native = race.map_or("Alliance", |&(_, _, faction)| faction);
        self.joined_faction.unwrap_or(native)
    }

    pub fn is_horde(&self) -> bool {
        self.faction() == "Horde"
    }

    pub fn realm_or_default(&self) -> &str {
        self.realm_name.as_deref().unwrap_or(DEFAULT_REALM_NAME)
    }

    pub fn deliver_mail(&mut self, mail: MailMessage) {
        self.inbox.push(mail);
        self.refresh_pending_mail_senders();
    }

    pub fn refresh_pending_mail_senders(&mut self) {
        // INFERRED simulator producer: newest unread arrivals first. Do not
        // deduplicate in the getter or infer native producer policy from this.
        let mut senders = self
            .inbox
            .iter()
            .rev()
            .filter(|mail| !mail.was_read && !mail.sender.is_empty());
        self.pending_mail_senders =
            std::array::from_fn(|_| senders.next().map(|mail| mail.sender.clone()));
    }

    pub(crate) fn character(&self) -> Character {
        Character {
            race_index: self.race_index,
            class_index: self.class_index,
            level: self.level,
        }
    }

    /// Seeded paladin preset used to bootstrap a fresh `Sim`.
    /// All other fields keep their `Default`-derived zero/empty values.
    pub fn seeded() -> Self {
        let equipped_items = default_equipped_items();
        let paladin = Character {
            race_index: 0,
            class_index: 2,
            level: SEEDED_PLAYER_LEVEL,
        };
        let stats = CharacterStats::compute(&equipped_items, &ItemOverrides::default(), paladin);
        Self {
            present: true,
            health: start_health(SEEDED_PLAYER_LEVEL),
            health_max: start_health(SEEDED_PLAYER_LEVEL),
            class_index: 2,
            level: SEEDED_PLAYER_LEVEL,
            sex: 2,
            power: 100,
            power_max: 100,
            item_level: 615.0,
            minimum_item_level: 0,
            equipped_items,
            stats,
            active_spec_index: if cfg!(feature = "client-wowforever") {
                1
            } else {
                2
            },
            specialization_activation_spell_id:
                crate::c_api::c_spec::DEFAULT_SPEC_ACTIVATION_SPELL_ID,
            next_mail_id: 1,
            xp_max: 180_000,
            alternate_form_is_default: false,
            ..Self::default()
        }
    }
}

/// Account type and the limits reported to restricted-account consumers.
/// Defaults are an unrestricted account; the historical cap values remain
/// available until a host supplies a different account snapshot.
#[derive(Debug, Clone)]
pub struct AccountTypeState {
    /// INFERRED (R88fw; Retail 12.1.5.70688 / Forever 1.60.1.70707): shared connection account-type word.
    pub account_type: i32,
    /// INFERRED (R88fw; Retail 12.1.5.70688 / Forever 1.60.1.70707): dedicated restricted-account byte.
    pub restricted: bool,
    /// INFERRED (R88fw; Retail 12.1.5.70688 / Forever 1.60.1.70707): expansion-trial flag and absolute GetTime expiry.
    pub expansion_trial: bool,
    pub expansion_trial_expiry: f64,
    pub restricted_level: i32,
    pub restricted_money: i64,
}

impl AccountTypeState {
    pub fn is_veteran_trial(&self) -> bool {
        self.account_type == 4
    }
}

impl Default for AccountTypeState {
    fn default() -> Self {
        Self {
            account_type: 0,
            restricted: false,
            expansion_trial: false,
            expansion_trial_expiry: 0.0,
            restricted_level: 20,
            restricted_money: 0,
        }
    }
}

/// XP / honor / rest globals consumed by `Blizzard_ActionBar/Shared/ExpBar.lua`
/// and `Mainline/HonorBar.lua`. Default values mirror "seeded paladin in a
/// rested inn, no Trial restrictions": no exhaustion XP, rest state 1
/// ("Rested", 1.5x multiplier), no honor banked, no trial cap.
/// XP totals (`xp` / `xp_max`) live on [`PlayerState`] alongside health
/// because many existing readers (UnitXP / UnitXPMax / IsXPUserDisabled /
/// IsResting / UnitHonorLevel) already key off it.
#[derive(Debug, Clone)]
pub struct PlayerXpState {
    /// Rest XP banked at an inn, in raw XP. `None` = no rest XP, which
    /// matches `GetXPExhaustion()` returning nil rather than 0.
    pub exhaustion: Option<i64>,
    /// `GetRestState()` first return: 1 = Rested, 2 = Normal, etc.
    pub rest_state: i32,
    /// `GetRestState()` second return — localized state name.
    pub rest_state_name: String,
    /// `GetRestState()` third return — XP gain multiplier (1.5 while rested).
    pub rest_multiplier: f64,
    /// `IsPlayerAtEffectiveMaxLevel()`. By default true only if the seeded
    /// paladin is at the level cap (Era and Anniversary).
    pub is_max_level: bool,
    /// `UnitHonor("player")` — current honor within the level.
    pub honor: i32,
    /// `UnitHonorMax("player")` — honor required for the next level.
    pub honor_max: i32,
    /// `UnitTrialXP("player")` — capped XP shown while a trial-account
    /// level limit is active. Drives the `ExpBar:IsCapped` branch.
    pub trial_xp: i32,
    /// `UnitTrialBankedLevels("player")` — banked levels held for trial
    /// accounts that have not subscribed yet.
    pub trial_banked_levels: i32,
    /// `GameLimitedMode_IsBankedXPActive()` — true while the trial cap is
    /// armed (the player has stopped earning XP toward the next level).
    pub banked_xp_active: bool,
    /// `GameLimitedMode_GetLevelLimit()` — the level the trial cap
    /// enforces. Defaults to the historical level cap of 20.
    pub level_limit: i32,
}

impl Default for PlayerXpState {
    fn default() -> Self {
        Self {
            exhaustion: None,
            rest_state: 1,
            rest_state_name: "Rested".to_string(),
            rest_multiplier: 1.5,
            is_max_level: SEEDED_PLAYER_LEVEL == DEFAULT_MAX_PLAYER_LEVEL,
            honor: 0,
            honor_max: 0,
            trial_xp: 0,
            trial_banked_levels: 0,
            banked_xp_active: false,
            level_limit: 20,
        }
    }
}

/// A mirror timer (breath / exhaustion / feign death) currently active
/// on the player. Drives `GetMirrorTimerInfo` /
/// `GetMirrorTimerProgress`.
#[derive(Debug, Default, Clone)]
pub struct MirrorTimer {
    /// Timer name token ("BREATH", "EXHAUSTION", "FEIGNDEATH").
    pub name: String,
    /// Starting value when the timer was last reset.
    pub start_value: f64,
    /// Maximum value this timer counts toward.
    pub max_value: f64,
    /// Rate of change per second (negative = counting down).
    pub scale: f64,
    /// 0 when ticking, 1 when paused.
    pub paused: i32,
    /// Localised label shown on the HUD.
    pub label: String,
    /// Spell id associated with the timer (0 when none).
    pub spell_id: i32,
    /// Progress reading for a snapshot without a clock stamp.
    pub progress: f64,
    /// Simulator clock at the last supplied start, in wrapping milliseconds.
    pub clock_stamp_ms: Option<u32>,
}

impl MirrorTimer {
    pub fn progress_at(&self, now_ms: u32) -> f64 {
        let Some(stamp_ms) = self.clock_stamp_ms else {
            return self.progress;
        };
        // VERIFIED (R88h246): multiply and add as wrapping 32-bit integers,
        // then publish the result as signed. A deadline does not stop the timer.
        let elapsed_ms = now_ms.wrapping_sub(stamp_ms) as i32;
        let scale = self.scale as i32;
        let value = (self.start_value as i32).wrapping_add(elapsed_ms.wrapping_mul(scale));
        f64::from(value)
    }
}

/// Host-selected Locale provider; the active flavor is a separate input.
#[derive(Debug, Clone)]
pub enum LfgLocaleProvider {
    Retail70688,
    Rows(Vec<(u8, String)>),
}

/// Supplied member of a resolved guild recipe query.
#[derive(Debug, Clone)]
pub struct GuildRecipeMember {
    pub display_name: String,
    pub full_name: String,
    pub class_file_name: String,
    pub online: bool,
}

/// Supplied friend-of-friend account in a Battle.net query result.
#[derive(Debug, Clone)]
pub struct FriendOfFriend {
    pub id: i32,
    pub account_name: String,
    pub mutual: bool,
}

/// One encounter of a host-supplied saved instance row.
#[derive(Debug, Default, Clone)]
pub struct SavedInstanceEncounter {
    pub boss_name: String,
    pub texture: i32,
    pub defeated: bool,
}

#[derive(Debug, Clone)]
pub struct SavedWorldBoss {
    pub name: String,
    pub boss_id: u32,
    pub reset_offset: i32,
}

/// Host-supplied saved instance row for `GetSavedInstanceInfo`.
/// `link` is the exact string `GetSavedInstanceChatLink` returns.
#[derive(Debug, Default, Clone)]
pub struct SavedInstanceRow {
    pub name: String,
    pub instance_id: i32,
    pub reset_offset: i32,
    pub difficulty: i32,
    pub locked: bool,
    pub extended: bool,
    pub instance_id2: i32,
    pub map_id: i32,
    pub map_type: u8,
    pub map_size: u8,
    /// Difficulty-detail selector 5, not necessarily the player cap.
    pub difficulty_size: u32,
    pub difficulty_flags: u32,
    pub extension_policy: bool,
    pub link: String,
    pub encounters: Vec<SavedInstanceEncounter>,
}

/// Host-supplied guild news row for `C_GuildInfo.GetGuildNewsInfo`.
#[derive(Debug, Default, Clone)]
pub struct GuildNewsRow {
    pub sticky: bool,
    pub header: bool,
    pub news_type: i32,
    pub who_text: Option<String>,
    pub what_text: Option<String>,
    pub news_data_id: i32,
    pub data: Vec<i32>,
    pub weekday: i32,
    pub day: i32,
    pub month: i32,
    pub year: i32,
    pub members_present: i32,
}

/// Supplied reward pack catalog entry. IDs and quantities come from the host.
#[derive(Debug, Default, Clone)]
pub struct RewardPack {
    pub items: Vec<u32>,
    pub currencies: Vec<(u32, u32)>,
    pub money: u64,
    pub artifact_power: u32,
    pub title: Option<u32>,
}

const SCENARIO_GUILD_CLUB_ID: &str = "guild-0";

/// World/instance state: zone, guild, collections, vault, loot.
///
/// `Default::default()` produces a fully-empty / zero-valued state. The
/// sim's seeded defaults (Stormwind zone, "Heroes of Azeroth" guild,
/// populated collections) live in `seeded_world_state` and are applied
/// by `SimState::Default`.
#[derive(Debug, Default, Clone)]
pub struct WorldState {
    /// The last `GuildNewsSort` asked for another order than 0, the normal one.
    pub guild_news_sorted: bool,
    /// Who invited the player to a group; the invitation is open.
    pub party_invite: Option<String>,
    pub guild_recipe_members: HashMap<(i32, i32), Vec<GuildRecipeMember>>,
    pub active_guild_recipe: Option<(i32, i32)>,
    pub friend_of_friend_rows: HashMap<i32, Vec<FriendOfFriend>>,
    pub active_friend_of_friend_account: Option<i32>,
    pub reward_packs: HashMap<u32, RewardPack>,
    pub reward_titles: HashMap<u32, String>,
    pub guild_recipe_member_requests: Vec<(String, i32)>,
    pub guild_recipe_requests: Vec<crate::c_api::c_guild_info::GuildRecipeQuery>,
    pub guild_recipe_query_results: HashMap<crate::c_api::c_guild_info::GuildRecipeQuery, i32>,
    pub saved_instances: Vec<SavedInstanceRow>,
    pub saved_world_bosses: Vec<SavedWorldBoss>,
    pub guild_news: Vec<GuildNewsRow>,
    /// VERIFIED R88h216: No provider or flavor means no ordinary Retail rows.
    pub lfg_locale_provider: Option<LfgLocaleProvider>,
    pub lfg_locale_flavor: Option<u8>,
    pub modified_instances: HashMap<u32, crate::c_api::modified_instance::ModifiedInstanceInfo>,
    pub mount_display_rows: HashMap<u32, Vec<super::MountDisplayRow>>,
    pub retail_mount_link: super::RetailMountLinkInputs,
    pub zone_name: String,
    pub zone_id: i32,
    pub sub_zone_name: String,
    pub instance_name: String,
    pub instance_type: String,
    pub instance_difficulty: i32,
    pub story_raid_social_tooltip: bool,
    pub selected_dungeon_difficulty: Option<i32>,
    pub selected_raid_difficulty: Option<i32>,
    pub selected_legacy_raid_difficulty: Option<i32>,
    pub instance_reset_requests: u64,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub last_toy_use_request: Option<u32>,
    pub instance_max_players: i32,
    pub in_instance: bool,
    /// Difficulty display string (e.g. "Normal", "Heroic", "Mythic").
    /// Drives the 4th return of `GetInstanceInfo`. Empty outside instances.
    pub instance_difficulty_name: String,
    /// `dynamicDifficulty` from `GetInstanceInfo` (6th return). `0` when
    /// the instance does not have dynamic scaling.
    pub instance_dynamic_difficulty: i32,
    /// Whether the instance dynamically scales its difficulty. 7th return
    /// of `GetInstanceInfo`.
    pub instance_is_dynamic: bool,
    /// Instance map id (mapID). 8th return of `GetInstanceInfo`.
    pub instance_id: i32,
    /// Current group size inside the instance. 9th return of
    /// `GetInstanceInfo`. Usually matches `instance_max_players` or 0.
    pub instance_group_size: i32,
    /// LFG dungeon id for the current instance, if queued via the Group
    /// Finder. 10th return of `GetInstanceInfo` (nilable).
    pub instance_lfg_dungeon_id: Option<i32>,
    /// Whether the current instance runs at the player's world tier. 11th
    /// return of Retail 12.0.7+ `GetInstanceInfo` (`hasWorldTier`).
    pub instance_has_world_tier: bool,
    /// Player's selected `Enum.WorldTierDifficulty`, read by
    /// `C_DelvesUI.GetWorldTierDifficultyForActivePlayer`. INFERRED: `None`
    /// (no selection) reports Normal because the declaration is non-nilable.
    pub world_tier_difficulty: Option<u8>,
    /// Mirror timers (underwater breath, exhaustion, feign death).
    /// `GetMirrorTimerInfo(index)` reads by 1-based index;
    /// `GetMirrorTimerProgress(name)` reads by name.
    pub mirror_timers: Vec<MirrorTimer>,
    /// Whether an encounter is currently in progress (boss pull active).
    /// Drives `IsEncounterInProgress`.
    pub encounter_in_progress: bool,
    /// Whether the current area allows flying. Drives `IsFlyableArea`.
    pub flyable_area: bool,
    /// Whether the current instance is an arena battleground. Drives
    /// `IsBattlefieldArena`.
    pub battlefield_arena: bool,
    /// R88ei: whether the current arena record exists.
    pub current_arena_record_flag: bool,
    pub arena_surrender_allowed: bool,
    pub arena_surrender_requested: bool,
    /// Zero-based active-player rank into the existing guild_ranks rights cache.
    pub guild_player_rank: usize,
    /// `None`: the player is in no guild.
    pub guild_name: Option<String>,
    /// The guild must take a new name (`A_Admin.SetGuildRenameRequired`).
    #[cfg(community_api)]
    pub guild_rename_required: bool,
    /// Proposed name of the locally purchased guild charter.
    pub guild_charter_name: Option<String>,
    pub guild_rank: Option<String>,
    pub guild_num_members: i32,
    /// Supplied month, day, year and account count for the GuildInfo report.
    pub guild_info_details: Option<[i32; 4]>,
    pub guild_perks: Vec<GuildPerk>,
    pub great_vault_activities: Vec<GreatVaultActivity>,
    pub great_vault_has_rewards: bool,
    pub great_vault_can_claim: bool,
    pub loot_rolls: HashMap<i32, LootRollInfo>,
    pub collected_transmogs: HashSet<i32>,
    pub transmog_appearances: Vec<TransmogAppearance>,
    pub transmog_collected_shown: bool,
    pub transmog_uncollected_shown: bool,
    pub transmog_all_factions_shown: bool,
    pub transmog_all_races_shown: bool,
    pub transmog_class_filter: i32,
    pub transmog_source_type_filters: HashSet<i32>,
    pub transmog_search_text: HashMap<i32, String>,
    /// Applied transmog per equipment slot: slotID → sourceID.
    pub applied_transmog_slots: HashMap<i32, i32>,
    pub mounts: Vec<MountData>,
    pub favorite_mounts: HashSet<u32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub dragonriding_mounts: HashSet<u32>,
    pub active_mount_id: Option<u32>,
    /// Current mount journal search text. Drives displayed mount APIs.
    pub mount_search_text: String,
    pub mount_filters: crate::c_api::mount_filters::MountFilters,
    pub pets: Vec<PetData>,
    #[cfg(feature = "client-wowforever")]
    pub forever_pet_filters: crate::c_api::c_pet_journal::mutations::OwnershipFilters,
    /// Supplied number of pets of a species that one account can own.
    #[cfg(modern_retail_api)]
    pub pet_species_limits: std::collections::HashMap<u32, u32>,
    #[cfg(feature = "retail-12-1-5")]
    pub pet_journal_state: crate::c_api::c_pet_journal::mutations::PetJournalState,
    pub toys: Vec<ToyData>,
    pub toy_fanfare: crate::c_api::c_toy_box_info::ToyFanfare,
    #[cfg(collections_api)]
    pub toy_box_filters: crate::c_api::c_toy_box_filters::ToyBoxFilters,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub mentorship: crate::c_api::c_player_mentorship::Mentorship,
    pub warband_scenes: Vec<WarbandSceneData>,
    pub favorite_toys: HashSet<u32>,
    pub heirlooms: Vec<HeirloomData>,
    pub collected_heirlooms: HashSet<u32>,
    pub earned_achievements: HashSet<i32>,
    /// Calendar time captured on the first earned transition.
    pub achievement_completion_dates: HashMap<i32, crate::c_api::c_calendar::CivilDateTime>,
    pub premade_listings: Vec<PremadeListing>,
    /// Supplied scenario records used by the group finder to resolve IDs.
    pub premade_scenario_names: std::collections::HashMap<u32, String>,
    /// Seeded PvP battleground info returned by `C_PvP.GetWorldPVPAreaInfo()`.
    pub world_pvp_areas: Vec<WorldPvpBattlegroundInfo>,
    /// Seeded holiday battleground info returned by `C_PvP.GetHolidayBGInfo()`.
    pub holiday_bg_info: Option<RandomBGInfo>,
    /// Seeded random battleground info returned by `C_PvP.GetRandomBGInfo()`.
    pub random_bg_info: Option<RandomBGInfo>,
    /// Seeded random epic battleground info returned by `C_PvP.GetRandomEpicBGInfo()`.
    pub random_epic_bg_info: Option<RandomBGInfo>,
    /// Player-managed battleground locklist returned by `C_PvP.GetLocklistMap()`.
    pub locklist_maps: Vec<u32>,
    /// Current zone's PvP type, returned by `C_PvP.GetZonePVPInfo()` as its
    /// first value. Canonical WoW tokens: `"contested"`, `"sanctuary"`,
    /// `"arena"`, `"friendly"`, `"hostile"`, `"combat"`. Default `"contested"`.
    pub pvp_type: String,
    /// Whether the current sub-zone applies its own PvP rules (e.g. a PvP
    /// district inside a contested zone). Returned as the second value.
    pub is_sub_zone_pvp: bool,
    /// For faction-locked zones, the faction whose PvP rules apply
    /// (`"Alliance"` / `"Horde"`); `None` on neutral zones. Third return.
    pub pvp_faction_name: Option<String>,
    /// Guild tabard crest — `GetGuildLogoInfo()` returns nine colour
    /// channels (background RGB, border RGB, emblem RGB) plus the emblem
    /// texture filename. All zeros + empty filename when no guild.
    pub guild_logo: GuildLogo,
    /// Guild ranks in display order (index 0 = rank 1). Empty when no
    /// guild. Drives `GuildControlGetNumRanks` / `GuildControlGetRankName` /
    /// `GuildControlGetRankFlags`.
    pub guild_ranks: Vec<GuildRank>,
    /// Host-received bank permissions by zero-based control rank. Missing rows
    /// are unavailable input, not zero permissions. Wrath seeds only rank 0.
    pub guild_bank_rank_permissions: HashMap<usize, GuildBankRankPermissions>,
    /// 1-based rank index currently "selected" by `GuildControlSetRank`.
    /// `GuildControlGetRankName()` / `GetRankFlags()` without an explicit
    /// index return the selected rank's fields. `0` = nothing selected.
    pub guild_selected_rank: i32,
    /// Club ID from `A_Admin.SetGuildClubId`. Read it with [`Self::guild_club_id`].
    pub supplied_guild_club_id: Option<String>,
    /// Whether the player holds officer rank in their guild. Drives
    /// `C_GuildInfo.IsGuildOfficer()`. Default false (no guild).
    pub guild_is_officer: bool,
    /// Whether the player can speak in guild chat. `C_GuildInfo.CanSpeakInGuildChat()`.
    /// Default true — matches retail's "no explicit mute" baseline so addons
    /// that gate chat input on this probe don't silence themselves on startup.
    pub guild_can_speak_in_chat: bool,
    /// Guild Message of the Day. Empty string when not set. Drives
    /// `C_GuildInfo.GetMOTD()` and `GetGuildRosterMOTD()`.
    pub guild_motd: String,
    /// Guild long-form info / description text editable by officers via
    /// `C_GuildInfo.SetInfoText`. Drives `C_GuildInfo.GetInfoText()`.
    pub guild_info_text: String,
    /// Column of the last `SortGuildRoster` and whether the order is reversed.
    pub guild_roster_sort: Option<(String, bool)>,
    /// Member notes by name; a member without an entry has empty notes.
    pub guild_member_notes: HashMap<String, GuildMemberNotes>,
    /// Active weekly guild challenges. Drives `GetNumGuildChallenges()` /
    /// `GetGuildChallengeInfo(orderIndex)`. Each entry corresponds to one
    /// challenge type id (`1`=Dungeon, `2`=Raid, `3`=Rated BG, `4`=Scenario,
    /// `5`=Mythic+). The Communities Guild Info panel iterates
    /// `GUILD_CHALLENGE_ORDER = {1,4,2,3}` and looks up rows by type id.
    pub guild_challenges: Vec<GuildChallenge>,
    /// Guild members (names + 1-based rank indices + online state). Populated by
    /// `GuildInvite` / `GuildUninvite` / `GuildKick` / `GuildPromote`.
    /// Empty when the player has no guild.
    pub guild_members: Vec<GuildMember>,
    /// Guild chat messages sent at runtime via `C_Club.SendMessage`. Appended
    /// after the static seed messages exposed by `C_Club.GetMessagesBefore`.
    pub guild_chat_messages: Vec<GuildChatMessage>,
    /// Guild event log entries surfaced by `GetNumGuildEvents` /
    /// `GetGuildEventInfo`. Newest entries last; the Communities Guild Log
    /// panel iterates from the end. Empty when the player has no guild.
    pub guild_events: Vec<GuildEvent>,
}

/// `Enum.TransmogSearchType` values with a modeled search.
#[derive(Clone, Copy, Debug)]
pub enum TransmogSearch {
    Items = 1,
    BaseSets = 2,
    UsableSets = 3,
}

impl WorldState {
    /// The client token of a free-for-all PvP area is "arena".
    pub fn is_free_for_all(&self) -> bool {
        self.pvp_type == "arena"
    }

    /// The club of the guild: the supplied ID, else the ID of the scenario; none without a guild.
    pub fn guild_club_id(&self) -> Option<&str> {
        self.guild_name.as_ref()?;
        let supplied = self.supplied_guild_club_id.as_deref();
        Some(supplied.unwrap_or(SCENARIO_GUILD_CLUB_ID))
    }

    /// Whether the player collected a look of this item; `modifier` selects one look.
    /// `collected_transmogs` also holds IDs without a row, supplied by `A_Admin.AddTransmog`.
    pub fn has_collected_item(&self, item_id: i32, modifier: Option<i32>) -> bool {
        let mut rows = self
            .transmog_appearances
            .iter()
            .filter(|row| {
                row.item_id == item_id && modifier.is_none_or(|value| row.item_mod_id == value)
            })
            .peekable();
        if rows.peek().is_none() {
            return self.collected_transmogs.contains(&item_id);
        }
        rows.any(|row| row.is_collected)
    }

    /// The item's own look, without a changed appearance.
    pub fn item_look(&self, item_id: u32) -> Option<&TransmogAppearance> {
        self.transmog_appearances
            .iter()
            .filter(|appearance| appearance.item_id == item_id as i32)
            .min_by_key(|appearance| appearance.item_mod_id)
    }

    /// The nonblank text of one wardrobe search box.
    pub fn transmog_search(&self, kind: TransmogSearch) -> Option<&str> {
        self.transmog_search_text
            .get(&(kind as i32))
            .map(String::as_str)
            .filter(|text| !text.trim().is_empty())
    }
}

/// A guild member: display name, optional host-supplied GUID, rank, and online state.
/// INFERRED (R88ce): membership matches GUIDs exactly; unseeded members have no GUID.
/// Rank 1 is highest (Guild Master). Higher values = lower rank.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuildMember {
    pub name: String,
    pub guid: Option<String>,
    /// One-based position in `WorldState::guild_ranks`; 1 is the guild master.
    pub rank_index: i32,
    pub online: bool,
    /// Hours since the last logout of an offline member.
    #[serde(default)]
    pub offline_hours: u32,
}

#[derive(Debug, Clone, Default)]
pub struct GuildMemberNotes {
    pub public: String,
    pub officer: String,
}

/// One entry of the guild event log returned by `GetGuildEventInfo(i)`:
/// `(type, player1, player2, rank, year, month, day, hour)`. `event_type` is
/// one of `"invite"`, `"join"`, `"promote"`, `"demote"`, `"remove"`, `"quit"`.
/// `player2` is the actor (e.g. the inviter) for `invite` / `promote` /
/// `demote` / `remove`; nil for `join` / `quit`. `rank_name` is only used for
/// `promote` / `demote`. Year is years-since-2000 to match retail.
#[derive(Debug, Clone)]
pub struct GuildEvent {
    pub event_type: String,
    pub player1: String,
    pub player2: Option<String>,
    pub rank_name: Option<String>,
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
}

/// One guild perk supplied by the host. Spell identity and level are
/// explicit inputs; names and icons come from the spell catalog.
#[derive(Debug, Clone, Copy)]
pub struct GuildPerk {
    pub spell_id: u32,
    pub level: u32,
}

/// One row of `GetGuildChallengeInfo(orderIndex)`: returns
/// `(challengeType, current, max, gold, maxGold)`. Forever uses `challenge_type`
/// as the physical slot ID, not the active-slot ordinal (R88h257).
#[derive(Debug, Clone, Default)]
pub struct GuildChallenge {
    pub challenge_type: i32,
    pub current: i32,
    pub max: i32,
    pub gold: i32,
    pub max_gold: i32,
}

/// A guild chat message authored at runtime (typically by the player via
/// `C_Club.SendMessage`). The simulator assigns positions/epochs based on
/// the message's index in `WorldState::guild_chat_messages`.
#[derive(Debug, Clone)]
pub struct GuildChatMessage {
    pub author_member_id: String,
    pub content: String,
}

/// Seeded `C_PvP.GetWorldPVPAreaInfo()` row.
#[derive(Debug, Clone, Default)]
pub struct WorldPvpBattlegroundInfo {
    pub bg_id: i32,
    pub can_enter: bool,
    pub can_queue: bool,
    pub is_active: bool,
    pub max_level: i32,
    pub min_level: i32,
    pub name: String,
    pub start_time: i32,
}

/// Seeded `C_PvP.GetHolidayBGInfo()` row.
#[derive(Debug, Clone, Default)]
pub struct RandomBGInfo {
    pub bg_id: i32,
    pub bg_index: i32,
    pub can_queue: bool,
    pub has_random_win_today: bool,
    pub max_level: i32,
    pub min_level: i32,
    pub name: String,
}

/// A macro slot. Matches the `/macro` addon view: name, icon, body text.
/// `icon` is the texture path passed to `EditMacro` (retail uses a mix
/// of texture ids and paths; the sim stores whatever the caller provides).
#[derive(Debug, Default, Clone, serde::Deserialize, serde::Serialize)]
pub struct MacroInfo {
    pub name: String,
    pub icon: String,
    pub body: String,
    /// What `SetMacroSpell` or `SetMacroItem` gave the macro.
    #[serde(default)]
    pub assigned: Option<MacroAssignment>,
}

/// The spell or item that an addon gave a macro, and the unit that it names.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct MacroAssignment {
    pub action: MacroAssignedAction,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum MacroAssignedAction {
    Spell(u32),
    Item(u32),
}

/// The four icon sources of the macro window. `spells` and `items` start as the
/// tables of the client; the loose lists (local icon files) start empty.
/// A loose name has no folder and keeps its last dot: `MyIcon.tga` is `MyIcon.`.
#[derive(Debug)]
pub struct MacroIconInputs {
    pub loose_spells: Vec<Option<String>>,
    pub loose_items: Vec<Option<String>>,
    pub spells: Cow<'static, [i32]>,
    pub items: Cow<'static, [i32]>,
}

impl Default for MacroIconInputs {
    fn default() -> Self {
        let client = &crate::macro_icon_catalog::ICONS;
        Self {
            loose_spells: Vec::new(),
            loose_items: Vec::new(),
            spells: Cow::Borrowed(client.spells),
            items: Cow::Borrowed(client.items),
        }
    }
}

impl MacroIconInputs {
    /// The item icons of `GetMacroItemIconInfo`.
    pub fn item_icons(&self) -> &[i32] {
        #[cfg(feature = "client-wrath")]
        return crate::macro_icon_catalog::item_icons();
        #[cfg(not(feature = "client-wrath"))]
        &self.items
    }
}

/// A single guild rank row. `name` is the display name; `flags` is a bag of
/// arbitrary permission booleans — callers iterate and index by flag name
/// (WoW's real API returns a dense numeric-keyed table of flag values).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GuildRank {
    pub name: String,
    pub flags: Vec<bool>,
}

/// Received guild-bank limits/rights for one rank (build 12340).
/// Getters never invent a record. The first rank write of a rank without one starts from the
/// default: no rights and zero limits, which the Classic getter reports for that rank.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GuildBankRankPermissions {
    pub money_per_day: i64,
    pub tab_rights: [i32; 6],
    pub tab_stacks_per_day: [i32; 6],
}

/// Guild tabard crest data returned by `GetGuildLogoInfo()`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GuildLogo {
    pub background: (f64, f64, f64),
    pub border: (f64, f64, f64),
    pub emblem: (f64, f64, f64),
    pub emblem_filename: String,
    pub tabard_metadata: Option<crate::c_api::c_guild_info::GuildTabardMetadata>,
    pub design: Option<crate::lua_api::globals::real::guild_tabard::TabardDesign>,
}

/// Supplied group loot texture; a file ID and a scenario path are distinct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LootRollTexture {
    FileId(u32),
    Path(String),
}

/// Supplied eligibility and requirement values for results 9–13.
#[derive(Debug, Clone, Default)]
pub struct LootRollEligibility {
    pub reason_need: Option<i32>,
    pub reason_greed: Option<i32>,
    pub reason_disenchant: Option<i32>,
    pub disenchant_skill_required: i32,
    pub can_transmog: bool,
}

/// An active loot roll (group loot item pending a player decision).
#[derive(Debug, Clone)]
pub struct LootRollInfo {
    /// Unique roll identifier.
    pub roll_id: i32,
    /// Start on the simulation's scheduling clock.
    pub started_at: std::time::Instant,
    /// Duration in milliseconds supplied with START_LOOT_ROLL.
    pub roll_time: f64,
    /// Item texture path/ID.
    pub texture: Option<LootRollTexture>,
    /// Item or currency display name; nil and empty are distinct.
    pub name: Option<String>,
    /// Stack count.
    pub count: i32,
    /// Item quality (0=Poor..4=Epic).
    pub quality: i32,
    /// Whether the item binds on pickup.
    pub bind_on_pickup: bool,
    /// Whether need roll is allowed.
    pub can_need: bool,
    /// Whether greed roll is allowed.
    pub can_greed: bool,
    /// Whether disenchant roll is allowed.
    pub can_disenchant: bool,
    pub eligibility: LootRollEligibility,
    /// Item level.
    pub item_level: i32,
    /// Item link string.
    pub item_link: String,
    /// WM97 DQ7 ingress: the link is decoded once at ingress. The getter reads this
    /// stored descriptor and never parses link text.
    pub descriptor: Option<crate::c_api::item_descriptor::ItemDescriptor>,
}

impl LootRollInfo {
    pub fn remaining_ms(&self, now: std::time::Instant) -> f64 {
        let elapsed_ms = now.saturating_duration_since(self.started_at).as_millis();
        (self.roll_time - elapsed_ms as f64).max(0.0)
    }
}

/// A saved equipment ("gear") set surfaced through `C_EquipmentSet`.
/// Mirrors the retail concept of a named loadout: a snapshot of which
/// item lives in each inventory slot, optional spec assignment, and a
/// per-slot "ignore on save" mask used by the EquipmentManager pane to
/// preserve currently-equipped items in slots the user wants left alone.
#[derive(Debug, Clone)]
pub struct EquipmentSet {
    /// Stable id assigned by `CreateEquipmentSet` and used as the
    /// `setID` return of `GetEquipmentSetInfo` and the argument to
    /// every `*EquipmentSet*` call. 1-based, monotonically increasing
    /// per `EquipmentManagerState.next_id`.
    pub id: i32,
    pub name: String,
    /// Texture path supplied to `CreateEquipmentSet` / `ModifyEquipmentSet`
    /// (e.g. `Interface\\Icons\\INV_Misc_QuestionMark`). Stored as the
    /// raw input string so we can return it verbatim — `SetTexture`
    /// accepts both string paths and numeric file ids.
    pub icon: String,
    /// 1-based talent spec index assigned via
    /// `AssignSpecToEquipmentSet`; `None` when unassigned.
    pub spec_index: Option<i32>,
    /// Inventory slot ids whose contents should be preserved on save
    /// (`IgnoreSlotForSave`). Stored on the set itself so the saved
    /// mask survives across selections — the global "pending save"
    /// scratch lives separately on `EquipmentManagerState`.
    pub ignored_slots: HashSet<i32>,
    /// Inventory-slot → packed item location for items captured by
    /// `SaveEquipmentSet`. Empty for freshly-created sets that
    /// haven't snapshotted yet.
    pub item_locations: HashMap<i32, i64>,
    /// Inventory-slot → item id snapshot consumed by `GetItemIDs`.
    pub item_ids: HashMap<i32, u32>,
    /// Saved owned-copy identifier by eligible slot (Forever).
    pub item_identities: HashMap<i32, u64>,
}

/// Equipment-manager scratchpad backing the full `C_EquipmentSet`
/// surface. Ownership of the canonical set list, the global "pending
/// save" ignore mask, and the most-recently-used set id all live
/// here so `SimState` only needs one field.
#[derive(Debug, Clone, Default)]
pub struct EquipmentManagerState {
    pub sets: Vec<EquipmentSet>,
    /// Explicit item-ID observations, shared by saved copies of the same ID.
    /// Without an observation the lock state comes from the inventory models.
    pub item_lock_observations: HashMap<u32, bool>,
    /// Next id handed out by `CreateEquipmentSet`. Starts at 1.
    pub next_id: i32,
    /// Slots flagged via `IgnoreSlotForSave` for the *next* save. The
    /// EquipmentManager pane primes this from the selected set's
    /// stored mask via `IgnoreSlotsForSet`, then `SaveEquipmentSet`
    /// folds it back onto the set.
    pub ignored_slots_pending_save: HashSet<i32>,
    /// Last set id passed to `UseEquipmentSet`. Drives the
    /// `isEquipped` flag on `GetEquipmentSetInfo`.
    pub last_used_set_id: Option<i32>,
}

impl EquipmentManagerState {
    pub fn new() -> Self {
        Self {
            sets: Vec::new(),
            next_id: 1,
            item_lock_observations: HashMap::new(),
            ignored_slots_pending_save: HashSet::new(),
            last_used_set_id: None,
        }
    }
}

#[cfg(test)]
#[path = "character_world_tests.rs"]
mod tests;

#[path = "character_world_defaults.rs"]
mod defaults;

pub use defaults::seeded_world_state;
