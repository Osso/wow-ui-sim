//! Game simulation data types, constants, and helpers.
//!
//! Contains player/party/target/aura definitions and the default data
//! generators used by `SimState::default()`.

mod allied_races;
mod empower;
mod seeded_auras;

pub use allied_races::default_allied_races;
pub use empower::EmpowerTiming;
pub(crate) use seeded_auras::target_debuffs;

use crate::base_mana::client_base_mana;
use crate::c_api::c_major_factions::FactionFontColor;
use crate::c_api::c_spell::{SpellTargeting, spell_targeting};
use crate::class_power::{PowerPool, class_pool};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::{MajorFactionData, RenownLevelInfo};
use sim_data_profile::spell_table::{self, SpellFlag};
use std::collections::{HashMap, HashSet};

/// A simulated party member.
#[derive(Clone)]
pub struct PartyMember {
    /// Assigned raid subgroup; absent until a subgroup is explicitly assigned.
    pub raid_subgroup: Option<u8>,
    /// Explicit normalized map input; absent until supplied by simulator state.
    pub map_position: Option<crate::c_api::c_map::UnitMapPosition>,
    /// Supplied member faction group; absent members inherit the player's group.
    pub faction_group: Option<String>,
    /// INFERRED: R88dl (native evidence pending) — supplied PvP state; absent means false.
    #[cfg(feature = "retail-12-1-5")]
    pub pvp: Option<bool>,
    /// The identity of the person. It stays when the slot changes.
    pub guid: String,
    pub name: String,
    /// Whether the member's name is available in the name cache.
    /// INFERRED initialization: existing named fixtures start cached (true).
    pub name_cached: bool,
    pub connected: bool,
    /// 0-based index into `RACE_DATA`; absent members use the player's race.
    pub race_index: Option<usize>,
    /// 1-based class index into CLASS_DATA.
    pub class_index: i32,
    pub level: i32,
    pub health: i32,
    pub health_max: i32,
    pub power: i32,
    pub power_max: i32,
    /// 0=MANA, 1=RAGE, 2=FOCUS, 3=ENERGY.
    pub power_type: i32,
    pub power_type_name: String,
    /// When the member died (for auto-rez after 30s).
    pub dead_since: Option<std::time::Instant>,
    /// Active buffs (helpful auras) on this party member.
    pub buffs: Vec<AuraInfo>,
    /// Active debuffs (harmful auras) on this party member.
    pub debuffs: Vec<AuraInfo>,
}

/// One host-supplied identity and subgroup in a group-owner roster.
#[derive(Debug, Clone, Default)]
pub struct SubgroupMemberRecord {
    /// INFERRED (simulator mapping): `None` represents an empty roster slot.
    pub identity: Option<String>,
    pub subgroup: u32,
}

/// INFERRED (simulator mapping): explicit owner roster input for UnitInSubgroup.
#[derive(Debug, Clone, Default)]
pub struct SubgroupOwnerRoster {
    pub player_subgroup: u32,
    pub members: Vec<SubgroupMemberRecord>,
}

/// A simulated aura (buff or debuff).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuraIcon {
    FileId(i32),
    Path(String),
}

#[derive(Debug, Clone)]
pub struct AuraInfo {
    pub name: String,
    pub spell_id: i32,
    pub icon: AuraIcon,
    /// Total duration in seconds (0 = permanent/no duration).
    pub duration: f64,
    /// Absolute GetTime() value at which this aura expires (0 = permanent).
    pub expiration_time: f64,
    /// Stack count.
    pub applications: i32,
    pub source_unit: String,
    pub is_helpful: bool,
    /// Explicit public classification; seed values preserve legacy simulator outputs.
    pub is_raid: bool,
    /// Explicit public classification, independent of polarity and raid status.
    pub is_nameplate_only: bool,
    pub is_stealable: bool,
    pub can_apply_aura: bool,
    pub is_from_player_or_player_pet: bool,
    /// Magic, Curse, Disease, or Poison for dispellable debuffs.
    pub dispel_type: Option<String>,
    /// Unique instance ID for this aura.
    pub aura_instance_id: i32,
}

/// Explicit inputs for aura filter components that are not AuraData fields.
#[derive(Debug, Clone, Default)]
pub struct AuraFilterFacts {
    /// Spells flagged IMPORTANT. INFERRED: importance is a spell-level flag.
    pub important_spell_ids: HashSet<i32>,
    /// Dispel types some raid member can remove from friendly units.
    pub raid_defensive_dispel_types: HashSet<String>,
    /// Dispel types some raid member can purge from enemy units.
    pub raid_offensive_dispel_types: HashSet<String>,
    /// Whether some raid member can steal stealable enemy auras.
    pub raid_can_spellsteal: bool,
}

/// Explicit resolved cast recipient; never reinterpreted through a selected unit token.
#[derive(Debug, Clone)]
pub struct CastTargetSnapshot {
    pub guid: String,
    pub name: String,
    pub is_player: bool,
}

/// Active spell cast state (for cast bar display).
pub struct CastingState {
    pub spell_id: u32,
    pub spell_name: String,
    pub icon_path: String,
    /// GetTime() at cast start (seconds).
    pub start_time: f64,
    /// Configured cast span in seconds; preserve it independently of deadline rounding.
    pub duration: f64,
    pub cast_id: u32,
    /// Explicit recipient when the producer resolved one at cast start.
    pub target: Option<CastTargetSnapshot>,
    pub empower: Option<EmpowerTiming>,
    /// Cumulative simulator delay input, in seconds.
    pub delay_time: f64,
    /// The item whose use started the cast.
    pub item: Option<CastItem>,
}

/// The item of a cast. A cast that ends early spends nothing of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CastItem {
    pub item_id: u32,
    /// The owned copy, which can move during the cast. A toy has none.
    pub identity: Option<u64>,
}

/// A cast that the player asks for.
#[derive(Clone)]
pub struct CastRequest {
    pub spell_id: u32,
    pub recipient: Option<sim_input::TargetInfo>,
    pub without_recipient: WithoutRecipient,
    pub item: Option<CastItem>,
}

/// The one cast that waits for its cooldown and for the end of the running cast.
#[derive(Clone)]
pub struct QueuedCast {
    pub request: CastRequest,
    /// The ID of the cast, which is already sent. Wrath has none: it sends the cast when it starts.
    pub sent_id: Option<u32>,
}

/// What a cast without a recipient does if its spell needs a unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WithoutRecipient {
    #[default]
    UsesTarget,
    /// The caller gave the token `none`: the cast does not go to the current target.
    IgnoresTarget,
    /// The caller gave a token that has no unit.
    Fails,
}

impl CastRequest {
    pub fn of_spell(spell_id: u32) -> Self {
        Self {
            spell_id,
            recipient: None,
            without_recipient: WithoutRecipient::default(),
            item: None,
        }
    }
}

/// Per-spell cooldown tracking.
#[derive(Clone, Debug)]
pub struct SpellCooldownState {
    /// GetTime() at cooldown start.
    pub start: f64,
    /// Cooldown duration in seconds.
    pub duration: f64,
}

pub enum SpellEffectResult {
    UnitHealthChanged(String),
    #[cfg(not(modern_retail_api))]
    TrackingChanged,
}

/// Spell target type: determines which units a spell can be cast on.
///
/// This is the target mask, not the class of `C_Spell.IsSpellHarmful`: an area around the caster is
/// harmful, but it needs no unit. See `docs/specs/spell-class.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellTargetType {
    /// Damage/CC spells — require a hostile target.
    Harmful,
    /// Healing/buff spells — require a friendly target.
    Helpful,
    /// A living unit of each reaction; without one the cast goes on.
    AnyUnit,
    /// No unit in the target mask: the spell is cast regardless of the target.
    SelfOnly,
}

/// Whether the cast on `unit` can go on: the spell can have the unit, or it needs none.
pub(crate) fn spell_accepts(spell_id: u32, unit: &sim_input::TargetInfo) -> bool {
    !spell_names_unit(spell_id) || spell_can_have(spell_id, unit)
}

/// Whether the target mask has a unit, living or dead. Without one the client sends the cast at once,
/// with an empty target GUID (clean room answer 331).
pub(crate) fn spell_names_unit(spell_id: u32) -> bool {
    let dead = [
        SpellFlag::CorpseAlly,
        SpellFlag::CorpseEnemy,
        SpellFlag::DeadUnit,
    ];
    spell_target_type(spell_id) != SpellTargetType::SelfOnly || spell_has_any(spell_id, &dead)
}

/// Whether the target mask has a friend or the corpse of a friend, and no enemy and not any unit.
pub(crate) fn spell_needs_friend(spell_id: u32) -> bool {
    match spell_target_type(spell_id) {
        SpellTargetType::Helpful => true,
        SpellTargetType::SelfOnly => spell_has_any(spell_id, &[SpellFlag::CorpseAlly]),
        SpellTargetType::Harmful | SpellTargetType::AnyUnit => false,
    }
}

/// The rule of the range check for a unit, living or dead. The cast has the same rule (VERIFIED on
/// Retail, PTR, Forever and Mists, clean room answer 331, C1). A mask with a dead unit takes no living
/// one.
pub(crate) fn spell_can_have(spell_id: u32, unit: &sim_input::TargetInfo) -> bool {
    if unit.health > 0 {
        !spell_has_any(spell_id, &[SpellFlag::DeadUnit]) && spell_has_reaction(spell_id, unit)
    } else {
        spell_can_have_dead(spell_id, unit)
    }
}

/// VERIFIED on Retail, PTR, Forever and Mists for the range (clean room answer 329, B): a corpse bit
/// takes a dead player. Each other type of the mask needs a bit or an attribute that lets a dead unit
/// pass. INFERRED on Era, Anniversary and Wrath.
fn spell_can_have_dead(spell_id: u32, unit: &sim_input::TargetInfo) -> bool {
    let corpse = if unit.is_enemy {
        SpellFlag::CorpseEnemy
    } else {
        SpellFlag::CorpseAlly
    };
    let passes = [
        SpellFlag::CorpseAlly,
        SpellFlag::CorpseEnemy,
        SpellFlag::DeadUnit,
        SpellFlag::AllowsDeadTarget,
    ];
    (unit.is_player && spell_has_any(spell_id, &[corpse]))
        || (spell_has_any(spell_id, &passes) && spell_has_reaction(spell_id, unit))
}

fn spell_has_any(spell_id: u32, flags: &[SpellFlag]) -> bool {
    let row = spell_table::client_table().row(spell_id);
    row.is_some_and(|row| flags.iter().any(|&flag| row.has(flag)))
}

/// Whether the target mask of the spell names any unit or the reaction of `unit`.
pub(crate) fn spell_has_reaction(spell_id: u32, unit: &sim_input::TargetInfo) -> bool {
    let reaction = if unit.is_enemy {
        SpellFlag::EnemyUnit
    } else {
        SpellFlag::FriendlyUnit
    };
    spell_has_any(spell_id, &[reaction, SpellFlag::AnyUnit])
}

/// The units of the target mask of the client table, from the targets of all effects.
pub fn spell_target_type(spell_id: u32) -> SpellTargetType {
    let Some(row) = spell_table::client_table().row(spell_id) else {
        return SpellTargetType::SelfOnly;
    };
    if row.has(SpellFlag::EnemyUnit) {
        SpellTargetType::Harmful
    } else if row.has(SpellFlag::AnyUnit) {
        SpellTargetType::AnyUnit
    } else if row.has(SpellFlag::FriendlyUnit) {
        SpellTargetType::Helpful
    } else {
        SpellTargetType::SelfOnly
    }
}

/// Check whether a spell can be cast given the current target.
/// Hardcoded spell effect amounts (damage or healing).
pub fn spell_effect_amount(spell_id: u32) -> i32 {
    match spell_id {
        35395 => 15_000, // Crusader Strike (instant, harmful)
        31935 => 25_000, // Avenger's Shield (instant, harmful)
        53600 => 20_000, // Shield of the Righteous (instant, harmful)
        24275 => 30_000, // Hammer of Wrath (instant, harmful)
        62124 => 5_000,  // Hand of Reckoning (instant, harmful)
        853 => 0,        // Hammer of Justice (stun only)
        19750 => 20_000, // Flash of Light (cast-time, helpful)
        82326 => 35_000, // Holy Light (cast-time, helpful)
        85673 => 20_000, // Word of Glory (instant, helpful)
        // No modeled effect row: apply no combat effect (0 returns None in
        // apply_spell_to_state). The former 10_000 default invented damage
        // for every unlisted spell (retail-visible-ui-61 rank 1).
        _ => 0,
    }
}

/// Apply spell effect to state: damage enemy or heal friendly/self.
/// Returns the changed state kind so callers can fire the matching UI event.
pub fn apply_spell_to_state(
    state: &std::rc::Rc<std::cell::RefCell<super::state::SimState>>,
    spell_id: u32,
    recipient: Option<&str>,
) -> Option<SpellEffectResult> {
    #[cfg(not(modern_retail_api))]
    if crate::c_api::classic_tracking::is_tracking_spell(spell_id) {
        let mut sim = state.borrow_mut();
        let changed = crate::c_api::classic_tracking::choose(&mut sim, Some(spell_id));
        return changed.then_some(SpellEffectResult::TrackingChanged);
    }

    let amount = spell_effect_amount(spell_id);
    if amount == 0 {
        return None;
    }
    let targeting = spell_targeting(&state.borrow(), spell_id)?;
    let unit = match (targeting, recipient) {
        (SpellTargeting::Harmful, Some(guid)) => {
            damage_explicit_unit(&mut state.borrow_mut(), guid, amount)
        }
        (SpellTargeting::Helpful, Some(guid)) => {
            heal_explicit_unit(&mut state.borrow_mut(), guid, amount)
        }
        (SpellTargeting::Harmful, None) => apply_damage_to_target(state, amount),
        (SpellTargeting::Helpful, None) => apply_heal_to_target(state, amount),
    };
    unit.map(SpellEffectResult::UnitHealthChanged)
}

fn damage_explicit_unit(
    sim: &mut super::state::SimState,
    guid: &str,
    amount: i32,
) -> Option<String> {
    let enemy = sim
        .enemy_pool
        .iter_mut()
        .chain(&mut sim.current_target)
        .chain(&mut sim.current_focus)
        .find(|unit| unit.guid == guid && unit.is_enemy && unit.health > 0)?;
    enemy.health = (enemy.health - amount).max(0);
    let (token, health) = (enemy.unit_id.clone(), enemy.health);
    sync_target_health(sim, guid, health);
    Some(token)
}

fn heal_explicit_unit(sim: &mut super::state::SimState, guid: &str, amount: i32) -> Option<String> {
    use super::globals::unit_misc::{guid_for_unit, party_index_for_guid};
    if guid == guid_for_unit(sim, "player") {
        return heal_player(sim, amount);
    }
    let index = party_index_for_guid(sim, guid);
    let Some(index) = index.filter(|_| sim.party_group_active) else {
        return heal_friendly_target(sim, guid, amount);
    };
    let unit = &mut sim.party_members[index];
    if unit.health <= 0 {
        return None;
    }
    unit.health = (unit.health + amount).min(unit.health_max);
    Some(format!("party{}", index + 1))
}

/// A friend outside the group has its health only in the target and the focus.
fn heal_friendly_target(
    sim: &mut super::state::SimState,
    guid: &str,
    amount: i32,
) -> Option<String> {
    let unit = [&sim.current_target, &sim.current_focus]
        .into_iter()
        .flatten()
        .find(|unit| unit.guid == guid && !unit.is_enemy && unit.health > 0)?;
    let (token, health) = (
        unit.unit_id.clone(),
        (unit.health + amount).min(unit.health_max),
    );
    sync_target_health(sim, guid, health);
    Some(token)
}

/// The target and the focus can be the same unit outside the group.
fn sync_target_health(sim: &mut super::state::SimState, guid: &str, health: i32) {
    for unit in [&mut sim.current_target, &mut sim.current_focus]
        .into_iter()
        .flatten()
    {
        if unit.guid == guid {
            unit.health = health;
        }
    }
}

/// A permanent buff that the player casts on itself, with a new instance ID.
pub(crate) fn player_aura(sim: &super::state::SimState, spell_id: u32) -> Option<AuraInfo> {
    let name = crate::spell_lookup::get_spell_name(spell_id)?;
    let icon = crate::spell_lookup::get_spell_icon(spell_id).unwrap_or_default();
    Some(AuraInfo {
        name: name.to_string(),
        spell_id: spell_id as i32,
        icon: AuraIcon::FileId(icon as i32),
        duration: 0.0,
        expiration_time: 0.0,
        applications: 0,
        source_unit: "player".to_string(),
        is_helpful: true,
        is_raid: true,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: true,
        dispel_type: None,
        aura_instance_id: next_player_aura_instance_id(sim),
    })
}

fn next_player_aura_instance_id(sim: &super::state::SimState) -> i32 {
    sim.player
        .buffs
        .iter()
        .map(|aura| aura.aura_instance_id)
        .max()
        .unwrap_or(0)
        + 1
}

fn apply_damage_to_target(
    state: &std::rc::Rc<std::cell::RefCell<super::state::SimState>>,
    amount: i32,
) -> Option<String> {
    let mut s = state.borrow_mut();
    let t = s.current_target.as_mut()?;
    if !t.is_enemy || t.health <= 0 {
        return None;
    }
    t.health = (t.health - amount).max(0);
    Some(t.unit_id.clone())
}

fn apply_heal_to_target(
    state: &std::rc::Rc<std::cell::RefCell<super::state::SimState>>,
    amount: i32,
) -> Option<String> {
    let mut sim = state.borrow_mut();
    let friend = sim.current_target.as_ref().filter(|unit| !unit.is_enemy);
    match friend.map(|unit| unit.guid.clone()) {
        Some(guid) => heal_explicit_unit(&mut sim, &guid, amount),
        None => heal_player(&mut sim, amount),
    }
}

fn heal_player(s: &mut super::state::SimState, amount: i32) -> Option<String> {
    if s.player.health <= 0 {
        return None;
    }
    s.player.health = (s.player.health + amount).min(s.player.health_max);
    Some("player".to_string())
}

/// Class display names (index 0 = class_index 1, etc.).
pub const CLASS_LABELS: &[&str] = &[
    "Warrior",
    "Paladin",
    "Hunter",
    "Rogue",
    "Priest",
    "Death Knight",
    "Shaman",
    "Mage",
    "Warlock",
    "Monk",
    "Druid",
    "Demon Hunter",
    "Evoker",
];

/// Class file tokens (index 0 = class_index 1, etc.).
pub const CLASS_FILES: &[&str] = &[
    "WARRIOR",
    "PALADIN",
    "HUNTER",
    "ROGUE",
    "PRIEST",
    "DEATHKNIGHT",
    "SHAMAN",
    "MAGE",
    "WARLOCK",
    "MONK",
    "DRUID",
    "DEMONHUNTER",
    "EVOKER",
];

/// Shared class lookup used by both global `GetClassInfo` and
/// `C_CreatureInfo.GetClassInfo`.
pub fn class_info_by_index(class_index: i32) -> (&'static str, &'static str, i32) {
    match usize::try_from(class_index.saturating_sub(1)) {
        Ok(idx) if idx < CLASS_LABELS.len() => (CLASS_LABELS[idx], CLASS_FILES[idx], class_index),
        _ => ("Unknown", "UNKNOWN", class_index.max(1)),
    }
}

/// Tank, healer and damage: bits 1 to 3 of `ChrClasses.RolesMask`. The builds of Retail, Forever, Mists
/// and Era have the same value for a class that they share.
pub fn class_roles(class_index: i32) -> [bool; 3] {
    match class_index {
        1 | 6 | 12 => [true, false, true],
        5 | 7 | 13 => [false, true, true],
        3 | 4 | 8 | 9 => [false, false, true],
        2 | 10 | 11 | 15 => [true; 3],
        _ => [false; 3],
    }
}

/// Race data: (display_name, file_name, faction).
pub const RACE_DATA: &[(&'static str, &str, &str)] = &[
    ("Human", "Human", "Alliance"),
    ("Orc", "Orc", "Horde"),
    ("Dwarf", "Dwarf", "Alliance"),
    ("Night Elf", "NightElf", "Alliance"),
    ("Undead", "Scourge", "Horde"),
    ("Tauren", "Tauren", "Horde"),
    ("Gnome", "Gnome", "Alliance"),
    ("Troll", "Troll", "Horde"),
    ("Blood Elf", "BloodElf", "Horde"),
    ("Draenei", "Draenei", "Alliance"),
    ("Worgen", "Worgen", "Alliance"),
    ("Goblin", "Goblin", "Horde"),
    ("Pandaren", "Pandaren", "Neutral"),
    ("Dracthyr", "Dracthyr", "Neutral"),
    ("Earthen", "EarthenDwarf", "Neutral"),
];

/// Rot damage intensity levels: (label, percentage of max HP per tick).
pub const ROT_DAMAGE_LEVELS: &[(&'static str, f64)] = &[
    ("Off", 0.0),
    ("Light (1%)", 0.01),
    ("Medium (3%)", 0.03),
    ("Heavy (5%)", 0.05),
    ("Brutal (10%)", 0.10),
];

/// XP bar levels: (label, fraction of XP bar filled). "Max Level" hides the bar entirely.
pub const XP_LEVELS: &[(&'static str, f64)] = &[
    ("Max Level", 0.0),
    ("33%", 0.33),
    ("66%", 0.66),
    ("100%", 1.0),
];

/// The maximum health of a usual party member of the scenario. It fits the member level of the
/// client: 80, or 60 on the clients with the original world. Not a native value.
pub(crate) const MEMBER_HEALTH: i32 = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => 100_000,
    ClientProfile::Wrath | ClientProfile::Mists => 16_000,
    ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever => 3_500,
};

/// The power of a new party member. The maximum mana is the base mana of the client for class and
/// level.
pub(crate) fn member_pool(class_index: i32, level: i32, mana_percent: i32) -> PowerPool {
    let mana = client_base_mana(class_index, level).unwrap_or(0);
    class_pool(class_index, (mana * mana_percent / 100, mana))
}

type PartyFixture<'a> = (&'a str, usize, i32, i32, i32);
/// Default party member definitions: (name, race_index, class_index, percent of `MEMBER_HEALTH`,
/// percent of the maximum mana). The mana counts only for a class that shows mana.
/// Race indices are 0-based into `RACE_DATA` (0=Human, 1=Orc, 2=Dwarf, 7=Troll).
/// INFERRED (R88h272 pending): seeded members carry distinct races so the
/// party tooltip race line is observable per member.
const DEFAULT_PARTY_MEMBERS: &[PartyFixture<'_>] = &[
    ("Thrynn", 0, 2, 120, 100),   // Human Paladin
    ("Kazzara", 1, 1, 180, 100),  // Orc Warrior
    ("Sylvanas", 7, 3, 100, 100), // Troll Hunter
    ("Jaina", 2, 8, 90, 80),      // Dwarf Mage
];

/// A simple buff AuraInfo for seeding party member aura lists.
fn make_party_buff(
    name: &str,
    spell_id: i32,
    icon: i32,
    source_unit: &str,
    aura_instance_id: i32,
) -> AuraInfo {
    AuraInfo {
        name: name.to_string(),
        spell_id,
        icon: AuraIcon::FileId(icon),
        duration: 3600.0,
        expiration_time: 3600.0,
        applications: 0,
        source_unit: source_unit.to_string(),
        is_helpful: true,
        is_raid: true,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: source_unit == "player",
        dispel_type: None,
        aura_instance_id,
    }
}

/// A simple debuff AuraInfo for seeding party member aura lists.
fn make_party_debuff(
    name: &str,
    spell_id: i32,
    icon: i32,
    source_unit: &str,
    aura_instance_id: i32,
) -> AuraInfo {
    AuraInfo {
        name: name.to_string(),
        spell_id,
        icon: AuraIcon::FileId(icon),
        duration: 30.0,
        expiration_time: 30.0,
        applications: 1,
        source_unit: source_unit.to_string(),
        is_helpful: false,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: false,
        is_from_player_or_player_pet: false,
        dispel_type: None,
        aura_instance_id,
    }
}

/// Default 4-member party (disabled by WOW_SIM_NO_PARTY=1).
///
/// Aura distribution:
/// - party1 (Thrynn):   buff only
/// - party2 (Kazzara):  debuff only
/// - party3 (Sylvanas): buff + debuff
/// - party4 (Jaina):    neither
pub fn default_party() -> Vec<PartyMember> {
    if std::env::var("WOW_SIM_NO_PARTY").is_ok() {
        return Vec::new();
    }
    DEFAULT_PARTY_MEMBERS
        .iter()
        .enumerate()
        .map(|(index, &fixture)| make_default_party_member(index, fixture))
        .collect()
}

/// The GUID of a person that only the name describes. The same name gives the same person.
pub(crate) fn guid_for_player_name(name: &str) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    format!("Player-0000-{:08X}", hasher.finish() as u32)
}

fn make_default_party_member(
    index: usize,
    (name, race_index, class_index, health_percent, mana_percent): PartyFixture<'_>,
) -> PartyMember {
    let (buffs, debuffs) = default_party_auras(index);
    let level = crate::client_profile::capped_character_level(80);
    let health_max = MEMBER_HEALTH / 100 * health_percent;
    let pool = member_pool(class_index, level, mana_percent);
    PartyMember {
        raid_subgroup: None,
        map_position: None,
        faction_group: None,
        #[cfg(feature = "retail-12-1-5")]
        pvp: None,
        guid: format!("Player-0000-{:08}", index + 2),
        name: name.to_string(),
        name_cached: true,
        connected: true,
        race_index: Some(race_index),
        class_index,
        level,
        health: health_max,
        health_max,
        power: pool.current,
        power_max: pool.max,
        power_type: pool.power_type,
        power_type_name: pool.token.to_string(),
        dead_since: None,
        buffs,
        debuffs,
    }
}

/// Build (buffs, debuffs) for the i-th party member (0-based).
///
/// Distribution:
/// - 0 (party1): buff only
/// - 1 (party2): debuff only
/// - 2 (party3): buff + debuff
/// - 3+ (party4): neither
fn default_party_auras(i: usize) -> (Vec<AuraInfo>, Vec<AuraInfo>) {
    let [buff, debuff] = seeded_auras::party_auras();
    let buff = make_party_buff(buff.0, buff.1, buff.2, "player", 1);
    let debuff = make_party_debuff(debuff.0, debuff.1, debuff.2, "target", 2);
    match i {
        0 => (vec![buff], vec![]),
        1 => (vec![], vec![debuff]),
        2 => (vec![buff], vec![debuff]),
        _ => (vec![], vec![]),
    }
}

/// Randomly damage party members, auto-resurrect after 30s dead.
///
/// `damage_pct` controls the intensity (fraction of max HP per tick).
/// Returns the 1-based indices of members whose health changed (for firing UNIT_HEALTH).
pub fn tick_party_health(
    members: &mut [PartyMember],
    damage_pct: f64,
    now: std::time::Instant,
) -> Vec<usize> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();

    let mut changed = Vec::new();
    for (i, m) in members.iter_mut().enumerate() {
        // Auto-rez after 30s dead.
        if let Some(died_at) = m.dead_since {
            if now.duration_since(died_at).as_secs() >= 30 {
                m.health = m.health_max;
                m.dead_since = None;
                changed.push(i + 1);
            }
            continue;
        }

        let mut hasher = DefaultHasher::new();
        (nanos, i).hash(&mut hasher);
        let hash = hasher.finish();
        let max_delta = (m.health_max as f64 * damage_pct) as i64;
        if max_delta == 0 {
            continue;
        }
        let delta = -((hash % (max_delta as u64 + 1)) as i64);
        let new_hp = (m.health as i64 + delta).clamp(0, m.health_max as i64) as i32;
        if new_hp != m.health {
            m.health = new_hp;
            if new_hp == 0 {
                m.dead_since = Some(now);
            }
            changed.push(i + 1);
        }
    }
    changed
}

/// (name, spell_id, icon_file_id, duration_secs, source_unit, can_apply_aura)
type PoolBuff = (&'static str, i32, i32, f64, &'static str, bool);

/// Pick random buffs from the pool (disabled by WOW_SIM_NO_BUFFS=1).
pub fn default_player_buffs() -> Vec<AuraInfo> {
    if std::env::var("WOW_SIM_NO_BUFFS").is_ok() {
        return Vec::new();
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or(0);
    let count = 4 + (nanos % 3); // 4, 5, or 6 buffs
    let pool = seeded_auras::buff_pool();
    let mut indices: Vec<usize> = (0..pool.len()).collect();
    // Simple shuffle using nanos
    for i in (1..indices.len()).rev() {
        let j = (nanos.wrapping_mul(i + 7)) % (i + 1);
        indices.swap(i, j);
    }
    indices.truncate(count);
    indices.sort();
    build_auras_from_indices(&pool, &indices)
}

/// Build AuraInfo vec from selected pool indices.
///
/// `expiration_time` is the absolute GetTime() value when the buff expires.
/// Since GetTime() starts near 0 at startup, this equals the duration itself.
/// Permanent buffs (duration == 0) have expiration_time == 0.
fn build_auras_from_indices(pool: &[PoolBuff], indices: &[usize]) -> Vec<AuraInfo> {
    indices
        .iter()
        .enumerate()
        .map(|(index, &pool_idx)| build_pool_aura(index, pool[pool_idx]))
        .collect()
}

fn build_pool_aura(index: usize, entry: PoolBuff) -> AuraInfo {
    let (name, spell_id, icon, duration, source, can_apply) = entry;
    // GetTime() ≈ 0 at init, so expiration = 0 + duration = duration.
    let expiration_time = if duration > 0.0 { duration } else { 0.0 };
    AuraInfo {
        name: name.to_string(),
        spell_id,
        icon: AuraIcon::FileId(icon),
        duration,
        expiration_time,
        applications: 0,
        source_unit: source.to_string(),
        is_helpful: true,
        is_raid: true,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: can_apply,
        is_from_player_or_player_pet: source == "player",
        dispel_type: None,
        aura_instance_id: (index + 1) as i32,
    }
}

/// Major Factions for the modern Journeys panel. Drives the EncounterJournal
/// "Journeys" panel via `C_MajorFactions.GetMajorFactionIDs` and the per-id
/// `GetMajorFactionData` lookup. Faction ids match `MajorFactions.db2`:
///
/// Midnight (`expansion_filter = 11`):
/// - 2710 Silvermoon Court
/// - 2696 Amani Tribe
/// - 2704 Hara'ti
/// - 2699 The Singularity
///
/// The War Within (`expansion_filter = 10`):
/// - 2590 Council of Dornogal
/// - 2570 Hallowfall Arathi
/// - 2594 The Assembly of the Deeps
/// - 2600 The Severed Threads
///
/// Only Retail and PTR start with them. The Faction table of WoW Forever has none of them; its
/// legacy track is added by `c_major_factions::legacy_track`. INFERRED for the Classic clients,
/// which are older than these expansions: Era and Anniversary do not have the icon atlases.
pub fn default_major_factions() -> HashMap<i64, MajorFactionData> {
    let rows = default_major_faction_rows();
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            let priority = (rows.len() - index) as i32;
            (row.faction_id, row.to_data(priority))
        })
        .collect()
}

struct MajorFactionRow {
    faction_id: i64,
    name: &'static str,
    expansion_filter: i32,
    texture_kit: &'static str,
}

impl MajorFactionRow {
    fn to_data(&self, ui_priority: i32) -> MajorFactionData {
        MajorFactionData {
            faction_id: self.faction_id,
            name: self.name.to_string(),
            expansion_filter: self.expansion_filter,
            max_level: 20,
            renown_level: 1,
            renown_reputation_earned: 0,
            renown_level_threshold: 2500,
            ui_priority,
            is_unlocked: true,
            unlock_description: None,
            celebration_sound_kit: 0,
            renown_fanfare_sound_kit_id: 0,
            texture_kit: self.texture_kit.to_string(),
            faction_font_color: default_faction_font_color(self.faction_id),
            // INFERRED: no imported description/highlight/bounty/toast metadata.
            // Optional companion/effect IDs remain absent until the host seeds them.
            ..Default::default()
        }
    }
}

fn default_major_faction_rows() -> Vec<MajorFactionRow> {
    if !ACTIVE.uses_retail_model() {
        return Vec::new();
    }
    [
        (2710, "Silvermoon Court", 11, "light"),
        (2696, "Amani Tribe", 11, "sky"),
        (2704, "Hara'ti", 11, "root"),
        (2699, "The Singularity", 11, "origin"),
        (2590, "Council of Dornogal", 10, "storm"),
        (2570, "Hallowfall Arathi", 10, "flame"),
        (2594, "The Assembly of the Deeps", 10, "candle"),
        (2600, "The Severed Threads", 10, "web"),
    ]
    .into_iter()
    .map(
        |(faction_id, name, expansion_filter, texture_kit)| MajorFactionRow {
            faction_id,
            name,
            expansion_filter,
            texture_kit,
        },
    )
    .collect()
}

fn default_faction_font_color(faction_id: i64) -> Option<FactionFontColor> {
    // UNKNOWN: Forever display-to-color mapping; do not borrow Retail rows.
    if !ACTIVE.uses_retail_model() {
        return None;
    }
    #[cfg(not(feature = "client-ptr"))]
    const ROWS: &str =
        include_str!("../../data/db2/retail-12.1.5.70783/MajorFactionFontColors.tsv");
    #[cfg(feature = "client-ptr")]
    const ROWS: &str = include_str!("../../data/db2/ptr-12.1.7.70493/MajorFactionFontColors.tsv");
    ROWS.lines().skip(1).find_map(|row| {
        let mut fields = row.split('\t');
        let id = fields.next()?.parse::<i64>().ok()?;
        if id != faction_id {
            return None;
        }
        let base_tag = fields.nth(1)?.to_owned();
        let argb = fields.next()?.parse().ok()?;
        Some(FactionFontColor { base_tag, argb })
    })
}

/// Default Renown level table: levels 1..=20 per faction. The mixin uses the
/// last entry's `level` to clamp the bar (`GetMaxLevel`); milestone/capstone
/// flags are not yet driven by any panel we render.
pub fn default_major_faction_renown_levels() -> HashMap<i64, Vec<RenownLevelInfo>> {
    let mut map = HashMap::new();
    for MajorFactionRow { faction_id, .. } in default_major_faction_rows() {
        let levels = (1..=20)
            .map(|level| RenownLevelInfo {
                faction_id,
                level,
                locked: false,
                is_milestone: false,
                is_capstone: level == 20,
            })
            .collect();
        map.insert(faction_id, levels);
    }
    map
}

/// Pre-populate main action bar (slots 1-12) with Protection Paladin spells.
pub fn default_action_bars() -> HashMap<u32, u32> {
    #[cfg(not(feature = "client-wowforever"))]
    let prot_paladin_bar: &[(u32, u32)] = &[
        (1, 19750),  // Flash of Light (heal)
        (2, 31935),  // Avenger's Shield (pull/interrupt)
        (3, 275779), // Judgment (core rotational)
        (4, 26573),  // Consecration (ground AoE)
        (5, 53600),  // Shield of the Righteous (active mitigation)
        (6, 85673),  // Word of Glory (self-heal)
        (7, 62124),  // Hand of Reckoning (Taunt)
        (8, 853),    // Hammer of Justice (stun)
        (9, 375576), // Divine Toll (AoE ability)
        (10, 31850), // Ardent Defender (defensive CD)
        (11, 86659), // Guardian of Ancient Kings (defensive CD)
        (12, 642),   // Divine Shield (oh-shit button)
    ];
    // Spells of `data/spellbook/wowforever.tsv`, known at the default level.
    #[cfg(feature = "client-wowforever")]
    let prot_paladin_bar: &[(u32, u32)] = &[
        (1, 19750),  // Flash of Light (heal)
        (2, 10314),  // Exorcism (pull)
        (3, 20271),  // Judgement (core rotational)
        (4, 26573),  // Consecration (ground AoE)
        (5, 407632), // Hammer of the Righteous (Protection melee attack)
        (6, 25292),  // Holy Light (self-heal)
        (7, 25780),  // Righteous Fury (threat)
        (8, 853),    // Hammer of Justice (stun)
        (9, 10318),  // Holy Wrath (AoE ability)
        (10, 5573),  // Divine Protection (defensive CD)
        (11, 10278), // Blessing of Protection (defensive CD)
        (12, 642),   // Divine Shield (oh-shit button)
    ];
    prot_paladin_bar.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn party_members_have_the_health_and_mana_of_their_level() {
        let expected = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr => (120_000, 50_000),
            ClientProfile::Mists => (19_200, 3_600),
            ClientProfile::Wrath => (19_200, 4_394),
            ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever => {
                (4_200, 1_512)
            }
        };
        let paladin = make_default_party_member(0, DEFAULT_PARTY_MEMBERS[0]);
        assert_eq!((paladin.health_max, paladin.power_max), expected);
        let warrior = make_default_party_member(1, DEFAULT_PARTY_MEMBERS[1]);
        assert_eq!((warrior.power, warrior.power_max), (0, 100));
    }
}
