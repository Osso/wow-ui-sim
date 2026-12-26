//! Console Variable (CVar) storage.
//!
//! CVars are configuration values that addons can read/write.
//! Defaults come from WoW's built-in cvars, overrides are persisted to disk.

use std::collections::{BTreeMap, HashMap, HashSet, hash_map::Entry};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// CVar storage with defaults and overrides.
pub struct CVarStorage {
    /// Default values (lowercase key -> value)
    defaults: HashMap<String, String>,
    /// Original-case names (lowercase key -> original name)
    original_names: HashMap<String, String>,
    /// Native profile CVars whose metadata has no default value.
    no_default: HashSet<String>,
    /// CVars that Lua code registered (lowercase key).
    lua_registered: RwLock<HashMap<String, LuaRegistration>>,
    /// Stored values (lowercase key -> value), also of names without a registration.
    overrides: RwLock<HashMap<String, String>>,
    /// Effective session-only values, never included in persisted overrides.
    session_overrides: RwLock<HashMap<String, SessionCVar>>,
    /// Hidden host/server mirrors, separate from Lua-visible CVar reads.
    server_mirrored: RwLock<HashMap<String, String>>,
    /// Path to persist overrides.
    storage_path: PathBuf,
    // The store lives as long as the session state that uses its writable directory.
    test_session: Option<crate::paths::TestSessionDirectory>,
}

/// Clean rooms 287 and 318 (VERIFIED on Retail and Mists, INFERRED on PTR, Forever, Era and
/// Anniversary): the client gives no value for a name without a registration. UNKNOWN for the Wrath client, which shows each stored value here.
pub(crate) const REFUSES_UNREGISTERED_CVARS: bool = !cfg!(feature = "client-wrath");

/// A CVar that Lua code registered with `RegisterCVar`.
struct LuaRegistration {
    /// The name as the first registration wrote it.
    name: String,
    /// The value while nothing is stored.
    initial: String,
    default: Option<String>,
    /// The stored value before the registration, if another client has this CVar. All clients share
    /// one file, so this value stays in it.
    kept: Option<String>,
}

#[derive(Default)]
struct SessionCVar {
    /// Startup values replaced by regular writes.
    imported: Option<String>,
    /// Explicit temporary values that survive regular writes until removed.
    temporary: Option<String>,
}

impl CVarStorage {
    /// Create storage with defaults parsed from YAML, loading persisted overrides from disk.
    pub fn new() -> Self {
        let (root, session) = crate::paths::default_constructor_session_wtf_path();
        let mut storage = Self::with_session_wtf_path(&root);
        storage.retain_test_session(session);
        storage
    }

    /// Load and persist CVars in an explicitly selected session directory.
    pub fn with_session_wtf_path(root: &Path) -> Self {
        Self::with_path(root.join("cvars.json"))
    }

    fn with_path(path: PathBuf) -> Self {
        let (mut defaults, mut original_names, no_default) = parse_default_cvars();
        insert_social_ui_cvar(&mut defaults, &mut original_names);
        let overrides = load_overrides(&path);
        Self {
            defaults,
            original_names,
            no_default,
            lua_registered: RwLock::new(HashMap::new()),
            overrides: RwLock::new(overrides),
            session_overrides: RwLock::new(HashMap::new()),
            server_mirrored: RwLock::new(server_mirrored_store_defaults()),
            storage_path: path,
            test_session: None,
        }
    }

    pub(crate) fn retain_test_session(
        &mut self,
        session: Option<crate::paths::TestSessionDirectory>,
    ) {
        self.test_session = session;
    }

    /// Isolate persisted subsystem models by this store's identity and client profile.
    pub(crate) fn model_storage_dir(&self) -> PathBuf {
        self.storage_path
            .with_extension("")
            .join(crate::client_profile::ACTIVE.cache_subdir())
            .join("SavedVariables")
    }

    /// The effective value (temporary, imported, persisted, then default) of a registered CVar.
    pub fn get(&self, name: &str) -> Option<String> {
        if self.is_hidden(&name.to_lowercase()) {
            return None;
        }
        self.get_entry(name)
    }

    /// Like `get`, also for the stored value of a name without a registration.
    pub fn get_entry(&self, name: &str) -> Option<String> {
        let key = name.to_lowercase();
        if let Some(value) = self
            .session_overrides
            .read()
            .unwrap()
            .get(&key)
            .and_then(|values| values.temporary.as_ref().or(values.imported.as_ref()))
        {
            return Some(value.clone());
        }
        if let Some(value) = self.overrides.read().unwrap().get(&key) {
            return Some(value.clone());
        }
        // Fall back to defaults
        self.defaults.get(&key).cloned().or_else(|| {
            let registered = self.lua_registered.read().unwrap();
            registered.get(&key).map(|cvar| cvar.initial.clone())
        })
    }

    /// Get the default value for a CVar.
    pub fn get_default(&self, name: &str) -> Option<String> {
        let key = name.to_lowercase();
        if self.no_default.contains(&key) {
            return None;
        }
        self.defaults.get(&key).cloned().or_else(|| {
            let registered = self.lua_registered.read().unwrap();
            registered.get(&key).and_then(|cvar| cvar.default.clone())
        })
    }

    /// Whether the client has a CVar with this name, from its catalog or from `RegisterCVar`.
    /// A stored value alone does not make one.
    pub(crate) fn is_registered(&self, name: &str) -> bool {
        self.is_registered_key(&name.to_lowercase())
    }

    fn is_registered_key(&self, key: &str) -> bool {
        self.defaults.contains_key(key) || self.lua_registered.read().unwrap().contains_key(key)
    }

    /// A stored value of a name without a registration waits for its registration.
    fn is_hidden(&self, key: &str) -> bool {
        REFUSES_UNREGISTERED_CVARS && !self.is_registered_key(key)
    }

    /// Whether this name was registered at runtime rather than supplied by the catalog.
    pub(crate) fn is_runtime_registered(&self, name: &str) -> bool {
        self.lua_registered
            .read()
            .unwrap()
            .contains_key(&name.to_lowercase())
    }

    /// Get a CVar as a boolean ("1" = true, anything else = false).
    pub fn get_bool(&self, name: &str) -> bool {
        self.get(name).as_deref() == Some("1")
    }

    /// Native cached-integer truth projection (R50). Overflow and locale-specific
    /// input remain outside the verified domain; generic GetCVarBool is unchanged.
    pub(crate) fn cached_integer_nonzero(&self, name: &str) -> Option<bool> {
        self.get(name).map(|value| cached_integer_nonzero(&value))
    }

    /// Bounded cached-integer projection using the verified R50 prefix rules.
    /// Overflow and locale-specific input remain outside coverage.
    pub(crate) fn cached_integer(&self, name: &str) -> Option<i32> {
        let value = self.get(name)?;
        let (digits, radix, sign) = if let Some(hex) = value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))
        {
            (hex, 16, 1_i64)
        } else {
            let trimmed = value.trim_start_matches(|ch: char| ch.is_ascii_whitespace());
            (
                trimmed
                    .strip_prefix('+')
                    .or_else(|| trimmed.strip_prefix('-'))
                    .unwrap_or(trimmed),
                10,
                if trimmed.starts_with('-') { -1 } else { 1 },
            )
        };
        let mut number = 0_i64;
        for digit in digits.chars().map_while(|ch| ch.to_digit(radix)) {
            number = number
                .checked_mul(i64::from(radix))?
                .checked_add(i64::from(digit))?;
        }
        i32::try_from(number.checked_mul(sign)?).ok()
    }

    /// Set the value of a registered CVar and persist it. Another name keeps its stored value.
    pub fn set(&self, name: &str, value: &str) -> bool {
        if self.is_hidden(&name.to_lowercase()) {
            return false;
        }
        self.set_entry(name, value);
        true
    }

    /// Like `set`, also for a name without a registration.
    pub(crate) fn set_entry(&self, name: &str, value: &str) {
        let key = name.to_lowercase();
        self.overrides
            .write()
            .unwrap()
            .insert(key.clone(), value.to_string());
        if let Entry::Occupied(mut entry) = self.session_overrides.write().unwrap().entry(key) {
            entry.get_mut().imported = None;
            if entry.get().temporary.is_none() {
                entry.remove();
            }
        }
        self.save();
    }

    /// Seed an imported value for this launch without writing it to disk.
    pub fn set_imported(&self, name: &str, value: &str) {
        self.session_overrides
            .write()
            .unwrap()
            .entry(name.to_lowercase())
            .or_default()
            .imported = Some(value.to_string());
    }

    /// Replace one known host/server mirror value without exposing it to CVar getters.
    pub(crate) fn set_server_mirrored(&self, name: &str, value: &str) -> Option<String> {
        let key = name.to_lowercase();
        let mut server_mirrored = self.server_mirrored.write().unwrap();
        let current = server_mirrored.get_mut(&key)?;
        Some(std::mem::replace(current, value.to_owned()))
    }

    /// Read a hidden server mirror as a CVar boolean.
    pub(crate) fn get_server_mirrored_bool(&self, name: &str) -> Option<bool> {
        self.server_mirrored
            .read()
            .unwrap()
            .get(&name.to_lowercase())
            .map(|value| value == "1")
    }

    /// Whether the selected profile has a hidden server-mirrored CVar with this name.
    pub(crate) fn is_server_mirrored(&self, name: &str) -> bool {
        self.server_mirrored
            .read()
            .unwrap()
            .contains_key(&name.to_lowercase())
    }

    /// Set an effective temporary value without changing or saving persisted state.
    pub(crate) fn set_temporary(&self, name: &str, value: &str) {
        self.session_overrides
            .write()
            .unwrap()
            .entry(name.to_lowercase())
            .or_default()
            .temporary = Some(value.to_owned());
    }

    /// Remove a temporary value so reads reveal the next available value.
    pub(crate) fn remove_temporary(&self, name: &str) {
        if let Entry::Occupied(mut entry) = self
            .session_overrides
            .write()
            .unwrap()
            .entry(name.to_lowercase())
        {
            entry.get_mut().temporary = None;
            if entry.get().imported.is_none() {
                entry.remove();
            }
        }
    }

    /// All registered CVar names in original case.
    pub fn all_keys(&self) -> Vec<String> {
        let mut keys: std::collections::HashSet<String> = self.defaults.keys().cloned().collect();
        let server_mirrored = self.server_mirrored.read().unwrap();
        for key in self.lua_registered.read().unwrap().keys() {
            keys.insert(key.clone());
        }
        for key in self.overrides.read().unwrap().keys() {
            keys.insert(key.clone());
        }
        keys.extend(
            self.session_overrides
                .read()
                .unwrap()
                .iter()
                .filter(|(_, values)| values.imported.is_some())
                .map(|(key, _)| key.clone()),
        );
        keys.retain(|key| !self.is_hidden(key) && !server_mirrored.contains_key(key));
        drop(server_mirrored);
        let mut sorted: Vec<String> = keys
            .into_iter()
            .map(|k| {
                self.original_names
                    .get(&k)
                    .cloned()
                    .or_else(|| {
                        let registered = self.lua_registered.read().unwrap();
                        registered.get(&k).map(|cvar| cvar.name.clone())
                    })
                    .unwrap_or(k)
            })
            .collect();
        sorted.sort_by_key(|name| name.to_lowercase());
        sorted
    }

    /// Names exposed as CVar console records in the active native profile.
    pub fn console_keys(&self) -> Vec<String> {
        let keys = self.all_keys();
        if sim_data_profile::cvar_profile::CVARS.is_empty() {
            return keys;
        }
        let registered = self.lua_registered.read().unwrap();
        keys.into_iter()
            .filter(|name| {
                let key = name.to_lowercase();
                sim_data_profile::cvar_profile::CVARS.contains_key(key.as_str())
                    || registered.contains_key(&key)
            })
            .collect()
    }

    /// Register a CVar from Lua; a CVar of the client does not change. Clean room 318 (VERIFIED):
    /// a stored value stays the current value. Without one, the first registration gives the
    /// current value only, and the second fills the default.
    pub fn register(&self, name: &str, default: Option<&str>) {
        let key = name.to_lowercase();
        if self.defaults.contains_key(&key) {
            return;
        }
        let value = default.unwrap_or("0").to_owned();
        let fills_default = !REFUSES_UNREGISTERED_CVARS || self.has_stored_value(&key);
        let kept = is_client_cvar(&key).then(|| self.overrides.read().unwrap().get(&key).cloned());
        match self.lua_registered.write().unwrap().entry(key) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().default.get_or_insert(value);
            }
            Entry::Vacant(entry) => {
                entry.insert(LuaRegistration {
                    name: name.to_owned(),
                    default: fills_default.then(|| value.clone()),
                    initial: value,
                    kept: kept.flatten(),
                });
            }
        }
    }

    fn has_stored_value(&self, key: &str) -> bool {
        let session = self.session_overrides.read().unwrap();
        self.overrides.read().unwrap().contains_key(key)
            || session.get(key).is_some_and(|cvar| cvar.imported.is_some())
    }

    /// Persist current overrides to disk, except session-only CVars. Clean room 318 (VERIFIED on
    /// Retail and Mists, INFERRED on PTR, Forever, Era and Anniversary): the client writes the value
    /// of a name without a registration back, but not the value of a CVar that Lua registered. An
    /// addon keeps such a value in its SavedVariables.
    fn save(&self) {
        if let Some(parent) = self.storage_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let overrides = self.overrides.read().unwrap();
        let registered = self.lua_registered.read().unwrap();
        let persisted: HashMap<&String, &String> = overrides
            .iter()
            .filter(|(key, _)| !is_session_only_cvar_key(key))
            .filter_map(|(key, value)| match registered.get(key) {
                Some(cvar) if REFUSES_UNREGISTERED_CVARS => Some((key, cvar.kept.as_ref()?)),
                _ => Some((key, value)),
            })
            .collect();
        if let Ok(json) = serde_json::to_string_pretty(&persisted) {
            let _ = crate::fs_atomic::write_atomic(&self.storage_path, json.as_bytes());
        }
    }
}

impl Default for CVarStorage {
    fn default() -> Self {
        Self::new()
    }
}

fn server_mirrored_store_defaults() -> HashMap<String, String> {
    // R87 verifies only this store mirror/default on Forever.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        return HashMap::from([("bpaystoreenable".to_owned(), "0".to_owned())]);
    }
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        return HashMap::new();
    }

    let mut defaults = HashMap::from([
        ("bpaystoreenable".to_owned(), "0".to_owned()),
        ("shop2enabled".to_owned(), "1".to_owned()),
    ]);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        // R75: PTR MirrorVar input with a verified false default.
        defaults.insert("rewardsshopoverrideenabled".to_owned(), "0".to_owned());
        // docs/specs/ptr-rewards-shop.md: a mirror that is false without a supplied value.
        defaults.insert("rewardsshopenabled".to_owned(), "0".to_owned());
    }
    defaults
}

fn insert_social_ui_cvar(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return;
    }
    for name in ["socialUIEnabledClient", "legacyFriendSystemEnabledClient"] {
        defaults.insert(name.to_lowercase(), "0".into());
        original_names.insert(name.to_lowercase(), name.into());
    }
}

fn parse_default_cvars() -> (
    HashMap<String, String>,
    HashMap<String, String>,
    HashSet<String>,
) {
    let (mut defaults, mut original_names) = parse_cvar_yaml(include_str!("cvars.yaml"));
    let no_default = profile_no_default_keys(&defaults);
    // Wowless product defaults fill the profile registry first; later
    // profile-specific blocks carry stronger native evidence and win.
    apply_profile_cvars(&mut defaults, &mut original_names);
    insert_collected_journal_cvar(&mut defaults, &mut original_names);
    insert_preset_and_forever_cvars(&mut defaults, &mut original_names);
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wrath"))]
    insert_legacy_profile_cvars(&mut defaults, &mut original_names);
    insert_profile_cvars(&mut defaults, &mut original_names);
    insert_script_bucket_cvars(&mut defaults, &mut original_names);
    remove_profile_cvars(&mut defaults, &mut original_names);
    #[cfg(classic_client_api)]
    remove_classic_absent_cvars(&mut defaults, &mut original_names);
    (defaults, original_names, no_default)
}

#[cfg(classic_client_api)]
const CLASSIC_ABSENT_CVARS: &[&str] = &[
    "showingamenavigation",
    "empowertapcontrols",
    "actionbuttonusekeyheldspell",
    // Patch 6.0.2 added `BreakUpLargeNumbers`; no 12340 file of the client has the CVar.
    #[cfg(feature = "client-wrath")]
    "breakuplargenumbers",
];

/// Classic GlobalStrings have no name for these settings, and the Settings code
/// skips a row whose CVar is absent. INFERRED: the classic clients lack them.
#[cfg(classic_client_api)]
fn remove_classic_absent_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    for key in CLASSIC_ABSENT_CVARS {
        defaults.remove(*key);
        original_names.remove(*key);
    }
}

fn apply_profile_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    // Wowless fills only keys without stronger curated or profile evidence,
    // and on the Classic clients it also replaces the Retail values of the YAML.
    for (&name, metadata) in sim_data_profile::cvar_profile::CVARS.entries() {
        let key = name.to_lowercase();
        original_names
            .entry(key.clone())
            .or_insert_with(|| name.to_owned());
        match metadata.default {
            Some(default) if native_default_replaces_yaml(&key) => {
                defaults.insert(key, default.to_owned());
            }
            _ => {
                defaults
                    .entry(key)
                    .or_insert_with(|| metadata.default.unwrap_or_default().to_owned());
            }
        }
    }
    #[cfg(not(feature = "client-wrath"))]
    insert_capture_excluded_cvar(defaults, original_names);
}

/// The wowless captures leave this native CVar out by name (`data/cvars-info/provenance.json`).
/// Default: `data/patch-api/sources/9.1.5-api-changes.wikitext:227` and `3.4.1-api-changes.wikitext:353`.
#[cfg(not(feature = "client-wrath"))]
fn insert_capture_excluded_cvar(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    let name = "TTSUseCharacterSettings";
    defaults.insert(name.to_lowercase(), "1".to_owned());
    original_names.insert(name.to_lowercase(), name.to_owned());
}

/// Values that the simulator chooses for all clients: no tutorial popups and
/// unlocked action bars. `lastCharacterGuid` is a login value of the capture.
const SIMULATOR_CVAR_CHOICES: &[&str] = &["lastcharacterguid", "lockactionbars", "showtutorials"];

/// `cvars.yaml` holds Retail values, so a Classic capture is stronger evidence.
fn native_default_replaces_yaml(key: &str) -> bool {
    cfg!(classic_client_api) && !SIMULATOR_CVAR_CHOICES.contains(&key)
}

fn profile_no_default_keys(curated: &HashMap<String, String>) -> HashSet<String> {
    sim_data_profile::cvar_profile::CVARS
        .entries()
        .filter(|(name, metadata)| {
            metadata.default.is_none() && !curated.contains_key(&name.to_lowercase())
        })
        .map(|(&name, _)| name.to_lowercase())
        .collect()
}

fn insert_preset_and_forever_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    // R47: real registered local CVar, with distinct PTR/Forever declarations.
    let preset_default = match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Ptr => Some("1"),
        crate::client_profile::ClientProfile::WowForever => Some("0"),
        _ => None,
    };
    if let Some(value) = preset_default {
        let name = "hasSelectedExperiencePreset";
        defaults.insert(name.to_lowercase(), value.to_owned());
        original_names.insert(name.to_lowercase(), name.to_owned());
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        // Forever 1.60.1.70707 WM77b native registration.
        defaults.insert("minimaptrackedinfov4".into(), "2162728".into());
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wrath"))]
fn insert_legacy_profile_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    #[cfg(feature = "retail-12-0-0")]
    insert_retail_fog_cvars(defaults, original_names);
    #[cfg(feature = "client-wrath")]
    insert_wrath_legacy_cvars(defaults, original_names);
}

#[cfg(feature = "retail-12-0-0")]
fn insert_retail_fog_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    for name in [
        "minimapTrackedInfov2",
        "useCompactPartyFrames",
        "volumeFogDisableLightScattering",
        "volumeFogDisableNoise",
        "volumeFogDisableShadows",
        "volumeFogUse16BitTexture",
    ] {
        // Fog defaults documented by the 11.2.0 page; other zeros are inferred.
        // A default from the profile capture is newer evidence and stays.
        let key = name.to_lowercase();
        defaults
            .entry(key.clone())
            .or_insert_with(|| "0".to_owned());
        original_names.insert(key, name.to_owned());
    }
}

/// CVars that the Wrath vendor code reads. INFERRED for 12340: sources and
/// exceptions are in `docs/specs/wrath-cvar-defaults.md`.
#[cfg(feature = "client-wrath")]
const WRATH_VENDOR_CVAR_DEFAULTS: &[(&str, &str)] = &[
    ("advancedWorldMap", "0"),
    ("alwaysShowActionBars", "0"),
    ("autoRangedCombat", "1"),
    ("cameraDistanceMaxFactor", "1.0"),
    ("CombatDamage", "1"),
    ("CombatHealing", "1"),
    ("CombatLogPeriodicSpells", "1"),
    ("combatTextFloatMode", "1"),
    ("consolidateBuffs", "0"),
    ("conversationMode", "popout"),
    ("desktopGamma", "0"),
    ("displayFreeBagSlots", "0"),
    ("enableCombatText", "1"),
    ("EnableMicrophone", "1"),
    ("EnableVoiceChat", "0"),
    ("environmentDetail", "1.0"),
    ("extShadowQuality", "0"),
    ("fctAuras", "0"),
    ("fctCombatState", "0"),
    ("fctComboPoints", "0"),
    ("fctDamageReduction", "0"),
    ("fctDodgeParryMiss", "0"),
    ("fctEnergyGains", "0"),
    ("fctFriendlyHealers", "0"),
    ("fctHonorGains", "0"),
    ("fctLowManaHealth", "1"),
    ("fctPeriodicEnergyGains", "0"),
    ("fctReactives", "0"),
    ("fctRepChanges", "0"),
    ("fctSpellMechanics", "0"),
    ("fctSpellMechanicsOther", "0"),
    ("fullSizeFocusFrame", "0"),
    ("guildRecruitmentChannel", "1"),
    ("gxCursor", "1"),
    ("gxRefresh", "75"),
    ("gxStereoConvergence", "1"),
    ("gxStereoEnabled", "0"),
    ("gxStereoSeparation", "25"),
    ("gxTripleBuffer", "0"),
    ("gxVSync", "1"),
    ("hidePartyInRaid", "0"),
    ("InboundChatVolume", "1.0"),
    ("mapQuestDifficulty", "0"),
    ("nameplateAllowOverlap", "1"),
    ("nameplateShowFriendlyGuardians", "1"),
    ("nameplateShowFriendlyPets", "1"),
    ("nameplateShowFriendlyTotems", "1"),
    ("nameplateShowFriends", "0"),
    ("OutboundChatVolume", "1.0"),
    ("partyStatusText", "0"),
    ("PetMeleeDamage", "1"),
    ("petStatusText", "0"),
    ("playerStatusText", "0"),
    ("predictedHealth", "1"),
    ("predictedPower", "1"),
    ("previewTalents", "0"),
    ("PushToTalkButton", "`"),
    ("questFadingDisable", "0"),
    ("removeChatDelay", "0"),
    ("ShowAllSpellRanks", "1"),
    ("showCastableDebuffs", "0"),
    ("ShowClassColorInNameplate", "0"),
    ("showClock", "1"),
    ("showGameTips", "1"),
    ("showItemLevel", "0"),
    ("showKeyring", "0"),
    ("showLootSpam", "1"),
    ("showNewbieTips", "1"),
    ("showPartyBackground", "0"),
    ("showRaidRange", "0"),
    ("showTokenFrameHonor", "0"),
    ("Sound_EnableHardware", "0"),
    ("Sound_EnableSoftwareHRTF", "0"),
    ("Sound_OutputQuality", "1"),
    ("spamFilter", "1"),
    ("statusTextPercentage", "0"),
    ("talentFrameShown", "0"),
    ("targetStatusText", "0"),
    ("useEnglishAudio", "0"),
    ("VoiceActivationSensitivity", "0.4"),
    ("VoiceChatSelfMute", "0"),
    ("windowResizeLock", "0"),
];

#[cfg(feature = "client-wrath")]
fn insert_wrath_legacy_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    for (name, value) in [
        // Blizzard Wrath FrameXML/InterfaceOptionsFrame.lua:319 UI default.
        ("targetOfTargetMode", "5"),
        // User-approved Wrath simulator policy (2026-10-17), not a native default.
        ("BaseMip", "0"),
        // INFERRED for 12340: the 3.4.0 CVar list gives 0 for both, and
        // FrameXML/WatchFrame.lua:4 and :57 start with the same settings.
        ("watchFrameWidth", "0"),
        ("trackerSorting", "0"),
        // INFERRED for 12340 from the same list. WatchFrame.lua:1438-1441 does
        // arithmetic on the value, so nil is wrong; 7 shows all tracked entries.
        ("trackerFilter", "7"),
        // PaperDollFrame.lua:163-173 selects the columns for the class when the
        // value is empty.
        ("playerStatLeftDropdown", ""),
        ("playerStatRightDropdown", ""),
    ]
    .iter()
    .chain(WRATH_VENDOR_CVAR_DEFAULTS)
    {
        defaults.insert(name.to_lowercase(), value.to_string());
        original_names.insert(name.to_lowercase(), name.to_string());
    }
}

fn insert_script_bucket_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    // PTR shares the retail-12-1-5 epoch and publishes the throttle
    // getter, so it needs the same registered defaults as Retail.
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return;
    }
    for (name, value) in [
        ("luaScriptBucketThrottleEnabled", "1"),
        ("luaScriptBucketThrottleMaxMsPerSecondNormal", "800"),
        ("luaScriptBucketThrottleMaxMsPerSecondRestricted", "500"),
        ("luaScriptBucketThrottleMaxMsBurstNormal", "20000"),
        ("luaScriptBucketThrottleMaxMsBurstRestricted", "1000"),
        ("hardcoreScriptThrottlingEnabled", "1"),
    ] {
        let key = name.to_lowercase();
        defaults.insert(key.clone(), value.to_owned());
        original_names.insert(key, name.to_owned());
    }
}

/// Collections journal CVar shipped by the PTR and WowForever pins only.
///
/// The pinned CVar dumps list it with `default=1` and `scope=Account`:
/// `data/patch-api/source-cache/legacy-2026-10-09/1.60.1-wikitext.txt:2046`
/// and `data/patch-api/sources/12.1.7-inherited-1.60.1.wikitext:1986`. The
/// Wowless catalogs carry the same account flag on PTR
/// (`crates/sim-data-profile/data/cvar_info_ptr.rs:1153`) and WowForever
/// (`cvar_info_wowforever.rs:1161`). The Retail 12.1.5 catalog omits the name
/// and no Retail pin consumes it, so it stays unregistered on the other
/// profiles.
fn insert_collected_journal_cvar(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return;
    }
    let name = "onlyShowCollectedItemsInJournal";
    let key = name.to_lowercase();
    original_names.insert(key.clone(), name.to_string());
    defaults.insert(key, "1".to_string());
}

#[cfg(feature = "retail-12-0-5")]
fn insert_profile_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    insert_cvar_defaults(defaults, original_names, PATCH_12_0_5_CVARS);
    #[cfg(feature = "retail-12-0-7")]
    insert_cvar_defaults(defaults, original_names, PATCH_12_0_7_CVARS);
    #[cfg(feature = "retail-12-1-0")]
    insert_cvar_defaults(defaults, original_names, PATCH_12_1_CVARS);
    if crate::client_profile::is_active_retail_12_1_5() {
        // Clean-room 2026-12-20 item 11: Retail 70688 float registrations.
        // VERIFIED (12.1.0 wikitext:1333): Retail userFontScaleGlue default=1.390000.
        // Retail 12.1.5 text is INFERRED from the convention in :1322 and :1333.
        insert_cvar_defaults(
            defaults,
            original_names,
            &[
                ("userFontScale", "1.000000"),
                ("userFontScaleGlue", "1.390000"),
            ],
        );
    }
}

#[cfg(feature = "client-wowforever")]
fn insert_profile_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    insert_cvar_defaults(defaults, original_names, FOREVER_PROFILE_CVARS);
}

#[cfg(feature = "client-wowforever")]
const FOREVER_PROFILE_CVARS: &[(&str, &str)] = &[
    // Native Forever 1.60.1.69913 probe; see docs/specs/forever-gamepad-cvars.md.
    ("GamepadPossessBarOverride", "4"),
    ("GamepadStanceBarOverride", "3"),
    // Clean-room 2026-12-20 item 11: Forever 70707 float registrations.
    // Six-decimal text is INFERRED from data/patch-api/sources/
    // 12.1.0-api-changes.wikitext:1322 and :1333.
    ("GamePadCameraPitchSpeed", "1.000000"),
    ("GamePadCameraYawSpeed", "1.300000"),
    ("userFontScale", "1.000000"),
    ("userFontScaleGlue", "1.390000"),
    // PingSystem.lua registers a Number setting; All is the modeled default.
    ("pingTarget", "0"),
    // INFERRED minimum-quality simulator defaults, not native device measurements.
    // Forever Graphics.lua consumes these when its pinned capabilities are enabled.
    ("graphicsPBRLiquidDetail", "0"),
    ("raidGraphicsPBRLiquidDetail", "0"),
    ("graphicsLightMode", "0"),
    ("raidGraphicsLightMode", "0"),
    // INFERRED offline narration preferences, independent of voice availability.
    // AudioAssist.lua registers numeric controls even with voice chat disabled.
    ("accessibilityScreenNarrationEnabled", "0"),
    ("accessibilityScreenNarrationSpeechRate", "1.0"),
    ("accessibilityScreenNarrationSpeechVolume", "1.0"),
    ("accessibilityScreenNarrationVoice", "0"),
];

#[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
fn insert_profile_cvars(
    _defaults: &mut HashMap<String, String>,
    _original_names: &mut HashMap<String, String>,
) {
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn insert_cvar_defaults(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
    values: &[(&str, &str)],
) {
    for &(name, value) in values {
        let key = name.to_lowercase();
        original_names.insert(key.clone(), name.to_string());
        defaults.insert(key, value.to_string());
    }
}

#[cfg(any(
    feature = "retail-12-0-0",
    feature = "retail-12-0-7",
    feature = "retail-12-1-0"
))]
fn remove_profile_cvars(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
) {
    remove_cvar_defaults(defaults, original_names, PATCH_12_0_0_REMOVED_CVARS);
    #[cfg(feature = "retail-12-0-5")]
    remove_cvar_defaults(defaults, original_names, PATCH_12_0_1_REMOVED_CVARS);
    #[cfg(feature = "retail-12-0-5")]
    remove_cvar_defaults(defaults, original_names, PATCH_12_0_5_REMOVED_CVARS);
    #[cfg(feature = "retail-12-0-7")]
    remove_cvar_defaults(defaults, original_names, PATCH_12_0_7_REMOVED_CVARS);
    #[cfg(feature = "retail-12-1-0")]
    remove_cvar_defaults(defaults, original_names, PATCH_12_1_REMOVED_CVARS);
}

#[cfg(not(any(
    feature = "retail-12-0-0",
    feature = "retail-12-0-7",
    feature = "retail-12-1-0"
)))]
fn remove_profile_cvars(
    _defaults: &mut HashMap<String, String>,
    _original_names: &mut HashMap<String, String>,
) {
}

#[cfg(any(
    feature = "retail-12-0-0",
    feature = "retail-12-0-7",
    feature = "retail-12-1-0"
))]
fn remove_cvar_defaults(
    defaults: &mut HashMap<String, String>,
    original_names: &mut HashMap<String, String>,
    names: &[&str],
) {
    for key in names.iter().map(|name| name.to_lowercase()) {
        defaults.remove(&key);
        original_names.remove(&key);
    }
}

#[cfg(feature = "retail-12-0-0")]
const PATCH_12_0_0_REMOVED_CVARS: &[&str] = &[
    "NamePlateHorizontalScale",
    "NamePlateVerticalScale",
    "ShowClassColorInFriendlyNameplate",
];

// 12.0.5 is the first supported epoch after the 12.0.1 removal.
#[cfg(feature = "retail-12-0-5")]
const PATCH_12_0_1_REMOVED_CVARS: &[&str] = &[
    "minimapTrackedInfov2",
    "useCompactPartyFrames",
    "nameplateLargerScale",
    "nameplatePlayerLargerScale",
    "nameplateSelfAlpha",
];

// Only names cvars.yaml still carries; nameplateShowFriends and
// unlockedExpansionLandingPages return in later patches.
#[cfg(feature = "retail-12-0-5")]
const PATCH_12_0_5_REMOVED_CVARS: &[&str] = &[
    "cameraDistanceFixedValue",
    "endeavorInitiativesLastPoints",
    "secretChallengeModeRestrictionsForced",
    "secretCombatRestrictionsForced",
    "secretEncounterRestrictionsForced",
    "secretMapRestrictionsForced",
    "secretPvPMatchRestrictionsForced",
];

#[cfg(feature = "retail-12-0-5")]
const PATCH_12_0_5_CVARS: &[(&str, &str)] = &[
    ("addonChallengeModeRestrictionsForced", "0"),
    ("addonCombatRestrictionsForced", "0"),
    ("addonEncounterRestrictionsForced", "0"),
    ("addonMapRestrictionsForced", "0"),
    ("addonPvPMatchRestrictionsForced", "0"),
    ("AllowSpectateMode", "1"),
    // INFERRED simulator default; the 12.0.5 page lists no default.
    ("endeavorInitiativesLastPointsMap", ""),
    ("houseExterior_Hide_Decor", "1"),
    ("transmogPreviewedWeaponToggle", "0"),
];

#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
const PATCH_12_0_7_REMOVED_CVARS: &[&str] = &[
    "debugGameEvents",
    "frontendMatchingModes_WowLabs",
    "last_matchmaking_party_size",
    "lastCharacterGuid",
    "skipStartGear",
];

#[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
const PATCH_12_0_7_CVARS: &[(&str, &str)] = &[
    // INFERRED simulator default; the retained 12.0.7 excerpt names this CVar only.
    ("assistedCombatReduceHighlights", "1"),
    ("developerLog", "0"),
    // INFERRED simulator defaults; native historical filter defaults are unproved.
    ("developerLogFilterDebug", "0"),
    ("developerLogFilterError", "1"),
    ("developerLogFilterFatal", "1"),
    ("developerLogFilterNormal", "1"),
    ("developerLogFilterSpam", "0"),
    ("developerLogFilterWarning", "1"),
    ("developerLogWriteToFile", "1"),
    ("housingDecorLightRadiusIndicatorsEnabled", "1"),
    ("housingOtherDecorLightRadiusIndicatorType", "1"),
    ("housingSelectedDecorLightRadiusIndicatorType", "1"),
    ("KioskCanSessionExpire", "1"),
    ("KioskCharacterTemplateSet", "0"),
    ("KioskLobbyKickSeconds", "30"),
    ("ThreadPoolPerThreadAllocator", "1"),
    ("useBLEEP", "0"),
    ("gxWindowedResolution", "auto"),
    // INFERRED simulator default (no landing page unlocked); the page lists none.
    ("unlockedExpansionLandingPages", "0"),
    // {{Test-inline}} rows, published like 12.1.0 AftermathShaderDebug.
    ("Aftermath", "1"),
    ("AftermathCallstacks", "0"),
    ("enableMemoryTrap", "1"),
];

#[cfg(feature = "retail-12-1-0")]
const PATCH_12_1_REMOVED_CVARS: &[&str] = &[
    "auctionDisplayOnCharacter",
    "auctionSortByBuyoutPrice",
    "auctionSortByUnitPrice",
    "lastLockedDelvesCompanionAbilities",
    "SlugSupersampling",
];

#[cfg(feature = "retail-12-1-0")]
const PATCH_12_1_CVARS: &[(&str, &str)] = &[
    ("accessibilityScreenNarrationEnabled", "0"),
    ("accessibilityScreenNarrationSpeechRate", "1.0"),
    ("accessibilityScreenNarrationSpeechVolume", "1.0"),
    ("accessibilityScreenNarrationVoice", ""),
    ("AftermathShaderDebug", "0"),
    ("discordClientEnabled", "0"),
    ("discordDisplayName", ""),
    ("nameplateCheckDistanceForTarget", "60"),
    ("nameplateForceShowUnitName", "0"),
    ("nameplateNotSelectedAlpha", "0.600000"),
    ("nameplatePlayRemovalAnimation", "1"),
    ("nameplateShowAllPersonalAuras", "1"),
    ("nameplateShowFriendlyRealmName", "0"),
    ("nameplateShowFriends", "0"),
    ("pingTarget", "0"),
    ("raidFramesDispelIndicatorOverlayAnimation", "1"),
    ("showPingsOnRaidFrames", "1"),
    ("showScreenNarrationDialog", "1"),
    ("taintLogObjectSecrets", "0"),
    // INFERRED simulator defaults (off); the 12.1.0 page names these CVars only.
    ("tooltipShowAuraSpellIDs", "0"),
    ("userFontScaleGlue", "1.0"),
    ("worldMapShowCursorCoords", "0"),
    ("worldMapShowPlayerCoords", "0"),
];

/// Whether one of the clients has a built-in CVar with this lower-case name.
fn is_client_cvar(key: &str) -> bool {
    let names = &sim_data_profile::cvar_names::CVAR_NAMES;
    names.binary_search(&key).is_ok()
}

/// CVars whose value resets every session (lowercase keys). The 12.1.0 page:
/// "This cvar will not persist between sessions."
const SESSION_ONLY_CVAR_KEYS: &[&str] = &["tooltipshowauraspellids"];

fn is_session_only_cvar_key(key: &str) -> bool {
    SESSION_ONLY_CVAR_KEYS.contains(&key)
}

/// Load persisted overrides from disk, dropping session-only CVars.
fn load_overrides(path: &PathBuf) -> HashMap<String, String> {
    let mut overrides: HashMap<String, String> = match std::fs::read_to_string(path) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
        Err(_) => HashMap::new(),
    };
    overrides.retain(|key, _| !is_session_only_cvar_key(key));
    if let Some(value) = overrides.get_mut("lastlockedtieredentrancecompanionabilities")
        && let Some(migrated) = migrate_legacy_delves_abilities(value)
    {
        *value = migrated;
    }
    overrides
}

/// Older simulator codecs wrote JSON in place of Base64 CBOR. Recognize
/// only the Delves companion's PDE ID → locked node ID → 1 shape in the
/// persisted simulator store. Loading never rewrites the file.
fn migrate_legacy_delves_abilities(value: &str) -> Option<String> {
    fn id(key: &str) -> Option<u32> {
        let value: u32 = key.parse().ok()?;
        (value > 0 && value.to_string() == key).then_some(value)
    }

    if !value.starts_with('{') {
        return None;
    }
    let maps: BTreeMap<String, BTreeMap<String, f64>> = serde_json::from_str(value).ok()?;
    let maps = maps
        .into_iter()
        .map(|(pde, nodes)| {
            let flags = nodes
                .into_iter()
                .map(|(node, flag)| if flag == 1.0 { id(&node) } else { None })
                .collect::<Option<Vec<_>>>()?;
            Some((id(&pde)?, flags))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(crate::c_api::encoding_util::encode_persisted_id_flag_maps(
        &maps,
    ))
}

/// Parse YAML in format `key: 'value'` or `key: value`.
/// Returns (defaults: lowercase_key->value, original_names: lowercase_key->original_key).
fn parse_cvar_yaml(yaml: &str) -> (HashMap<String, String>, HashMap<String, String>) {
    let mut defaults = HashMap::new();
    let mut original_names = HashMap::new();
    for line in yaml.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            let original_key = key.trim().to_string();
            let lower_key = original_key.to_lowercase();
            let value = value.trim();
            // Strip surrounding quotes and process escapes for double-quoted strings
            let (value, is_double_quoted) = if let Some(inner) =
                value.strip_prefix('"').and_then(|v| v.strip_suffix('"'))
            {
                (inner, true)
            } else if let Some(inner) = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\''))
            {
                (inner, false)
            } else {
                (value, false)
            };
            let value = if is_double_quoted {
                process_yaml_escapes(value)
            } else {
                value.to_string()
            };
            original_names.insert(lower_key.clone(), original_key);
            defaults.insert(lower_key, value);
        }
    }
    (defaults, original_names)
}

/// Process YAML double-quoted string escape sequences (\\xHH hex escapes).
fn process_yaml_escapes(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() && bytes[i + 1] == b'x' {
            let hex = &s[i + 2..i + 4];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                result.push(byte as char);
                i += 4;
                continue;
            }
        }
        result.push(bytes[i] as char);
        i += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_parse_yaml() {
        let yaml = r#"
            someVar: '1'
            otherVar: "hello"
            plainVar: 50
        "#;
        let (defaults, original_names) = parse_cvar_yaml(yaml);
        assert_eq!(defaults.get("somevar"), Some(&"1".to_string()));
        assert_eq!(defaults.get("othervar"), Some(&"hello".to_string()));
        assert_eq!(defaults.get("plainvar"), Some(&"50".to_string()));
        // Original case preserved
        assert_eq!(original_names.get("somevar"), Some(&"someVar".to_string()));
        assert_eq!(
            original_names.get("othervar"),
            Some(&"otherVar".to_string())
        );
        assert_eq!(
            original_names.get("plainvar"),
            Some(&"plainVar".to_string())
        );
    }

    #[test]
    fn script_bucket_cvars_match_the_registered_defaults() {
        use crate::client_profile::{ACTIVE, ClientProfile};

        let storage = CVarStorage::new();
        let expected = matches!(
            ACTIVE,
            ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
        );
        for (name, value) in [
            ("luaScriptBucketThrottleEnabled", "1"),
            ("luaScriptBucketThrottleMaxMsPerSecondNormal", "800"),
            ("luaScriptBucketThrottleMaxMsPerSecondRestricted", "500"),
            ("luaScriptBucketThrottleMaxMsBurstNormal", "20000"),
            ("luaScriptBucketThrottleMaxMsBurstRestricted", "1000"),
            ("hardcoreScriptThrottlingEnabled", "1"),
        ] {
            assert_eq!(
                storage.get_default(name).as_deref(),
                expected.then_some(value)
            );
        }
    }

    #[test]
    fn test_get_set() {
        let storage = CVarStorage::new();
        // Test default
        assert!(storage.get("nameplateShowEnemies").is_some());
        // Test override
        storage.set("nameplateShowEnemies", "0");
        assert_eq!(storage.get("nameplateShowEnemies"), Some("0".to_string()));
        // Test case insensitivity
        assert_eq!(
            storage.get("NAMEPLATESHOWENEMIES"),
            storage.get("nameplateShowEnemies")
        );
    }

    #[test]
    fn store_mirror_cvars_have_the_pinned_client_defaults() {
        use crate::client_profile::{ACTIVE, ClientProfile};

        if !matches!(
            ACTIVE,
            ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
        ) {
            return;
        }

        let directory = tempfile::tempdir().unwrap();
        let storage = CVarStorage::with_path(directory.path().join("cvars.json"));
        // R87 verifies only bpayStoreEnable's default on Forever.
        assert_eq!(
            storage.get_server_mirrored_bool("bpayStoreEnable"),
            Some(false)
        );
        if ACTIVE == ClientProfile::WowForever {
            return;
        }
        for name in ["bpayStoreEnable", "shop2Enabled"] {
            assert!(storage.get(name).is_none());
            assert!(storage.get_default(name).is_none());
            assert!(
                !storage
                    .all_keys()
                    .iter()
                    .any(|key| key.eq_ignore_ascii_case(name)),
                "{name} must stay out of the Lua-visible CVar registry"
            );
        }
        assert_eq!(
            storage
                .get_default("seenAsiaCharacterUpgradePopup")
                .as_deref(),
            Some("0")
        );
        assert_eq!(
            storage.get_server_mirrored_bool("bpayStoreEnable"),
            Some(false)
        );
        assert_eq!(storage.get_server_mirrored_bool("shop2Enabled"), Some(true));
    }

    #[test]
    fn test_persistence_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");

        // Set overrides and verify they're written to disk
        {
            let storage = CVarStorage::with_path(path.clone());
            storage.set("checkaddonversion", "0");
            storage.set("Sound_MasterVolume", "0.73");
            assert!(path.exists(), "cvars.json should exist after set()");
        }

        // Load from same path — overrides should survive
        {
            let storage = CVarStorage::with_path(path.clone());
            assert_eq!(
                storage.get("checkaddonversion"),
                Some("0".to_string()),
                "persisted override should take precedence over default"
            );
            // Keys are stored lowercase, so any casing resolves the same value
            assert_eq!(
                storage.get("Sound_MasterVolume"),
                Some("0.73".to_string()),
                "case-insensitive lookup should find persisted value"
            );
            assert_eq!(
                storage.get("sound_mastervolume"),
                Some("0.73".to_string()),
                "lowercase lookup should also work"
            );
        }
    }

    /// Clean room 318: the client keeps the value and shows it after a registration only.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn a_stored_value_of_an_unregistered_name_waits_for_its_registration() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");
        fs::write(&path, r#"{"herotalentscollapse": "1"}"#).unwrap();

        let storage = CVarStorage::with_path(path.clone());
        let is_listed = || {
            let names = storage.all_keys();
            names.iter().any(|name| name == "heroTalentsCollapse")
        };
        assert_eq!(storage.get("heroTalentsCollapse"), None);
        assert!(!storage.set("heroTalentsCollapse", "2"));
        assert!(!is_listed());
        storage.set("checkaddonversion", "0");
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains("herotalentscollapse")
        );

        storage.register("heroTalentsCollapse", Some("0"));
        assert_eq!(storage.get("HeroTalentsCollapse").as_deref(), Some("1"));
        assert_eq!(
            storage.get_default("heroTalentsCollapse").as_deref(),
            Some("0")
        );
        assert!(is_listed());
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn the_file_does_not_keep_the_value_of_a_cvar_that_lua_registered() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");
        fs::write(&path, r#"{"addonsaved": "1", "addonabsent": "2"}"#).unwrap();

        let storage = CVarStorage::with_path(path.clone());
        storage.register("addonSaved", None);
        storage.register("addonNew", None);
        assert!(storage.set("addonNew", "3"));

        let saved: HashMap<String, String> =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved, HashMap::from([("addonabsent".into(), "2".into())]));
        assert_eq!(storage.get("addonSaved").as_deref(), Some("1"));
        assert_eq!(storage.get("addonNew").as_deref(), Some("3"));
    }

    /// All clients share the file: the value of a CVar that only another client has stays in it.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn the_file_keeps_the_value_of_a_cvar_of_another_client() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");
        let absent = CVarStorage::with_path(path.clone());
        let mut others = sim_data_profile::cvar_names::CVAR_NAMES
            .iter()
            .filter(|name| !absent.is_registered(name) && !is_session_only_cvar_key(name));
        let (stored, new) = (others.next().unwrap(), others.next().unwrap());
        fs::write(&path, format!(r#"{{"{stored}": "1"}}"#)).unwrap();

        let storage = CVarStorage::with_path(path.clone());
        for name in [stored, new] {
            storage.register(name, Some("0"));
            assert!(storage.set(name, "7"));
        }
        assert!(storage.set("checkAddonVersion", "0"));

        let saved: HashMap<String, String> =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved.get(*stored).map(String::as_str), Some("1"));
        assert_eq!(saved.get(*new), None);
        assert_eq!(storage.get(stored).as_deref(), Some("7"));
    }

    #[test]
    fn the_name_list_has_each_cvar_of_this_client() {
        let names = &sim_data_profile::cvar_names::CVAR_NAMES;
        assert!(names.is_sorted());
        let dir = tempfile::tempdir().unwrap();
        let storage = CVarStorage::with_path(dir.path().join("cvars.json"));
        let missing: Vec<_> = storage
            .defaults
            .keys()
            .filter(|key| !is_client_cvar(key))
            .collect();
        assert!(missing.is_empty(), "run gen_cvar_profiles.py: {missing:?}");
    }

    /// Lua cannot take over a CVar of the client, so its value stays in the file.
    #[test]
    fn the_file_keeps_the_value_of_a_client_cvar_that_lua_registers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");
        let storage = CVarStorage::with_path(path.clone());
        assert!(storage.set("Sound_MasterVolume", "0.73"));
        assert!(storage.set("hideHelptips", "0")); // from cvars.yaml only
        for name in sim_data_profile::cvar_profile::CVARS.keys() {
            storage.register(name, Some("7"));
            assert!(!storage.is_runtime_registered(name), "{name}");
        }
        storage.register("Sound_MasterVolume", Some("7"));
        storage.register("hideHelptips", Some("7"));
        storage.set("checkAddonVersion", "0");

        let saved: HashMap<String, String> =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["sound_mastervolume"], "0.73");
        assert_eq!(saved["hidehelptips"], "0");
    }

    /// 12.1.0: autoLootDefault is account wide and survives a new session;
    /// tooltipShowAuraSpellIDs resets to its default every session.
    #[cfg(feature = "retail-12-1-0")]
    #[test]
    fn patch_12_1_cvar_scope_survives_or_resets_across_sessions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");
        {
            let storage = CVarStorage::with_path(path.clone());
            storage.set("autoLootDefault", "1");
            storage.set("tooltipShowAuraSpellIDs", "1");
            assert_eq!(storage.get("tooltipShowAuraSpellIDs").as_deref(), Some("1"));
        }
        let storage = CVarStorage::with_path(path.clone());
        assert_eq!(storage.get("autoLootDefault").as_deref(), Some("1"));
        assert_eq!(storage.get("tooltipShowAuraSpellIDs").as_deref(), Some("0"));
        assert!(
            !fs::read_to_string(&path)
                .unwrap()
                .contains("tooltipshowauraspellids")
        );
    }

    #[test]
    fn test_persistence_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nonexistent").join("cvars.json");

        // No file — should fall back to defaults without error
        let storage = CVarStorage::with_path(path.clone());
        assert_eq!(storage.get("checkaddonversion"), Some("1".to_string()));

        // set() should create parent dirs
        storage.set("checkaddonversion", "0");
        assert!(path.exists());
    }

    #[test]
    fn test_persistence_corrupt_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cvars.json");
        fs::write(&path, "not valid json {{{").unwrap();

        // Corrupt file — should fall back to defaults
        let storage = CVarStorage::with_path(path);
        assert_eq!(storage.get("checkaddonversion"), Some("1".to_string()));
    }

    #[cfg(feature = "client-wrath")]
    #[test]
    fn wrath_vendor_cvars_have_defaults() {
        let storage = CVarStorage::new();
        for (name, value) in [
            ("watchFrameWidth", "0"),
            ("trackerSorting", "0"),
            ("trackerFilter", "7"),
            ("playerStatLeftDropdown", ""),
            ("playerStatRightDropdown", ""),
        ] {
            assert_eq!(storage.get_default(name).as_deref(), Some(value), "{name}");
        }
    }

    #[test]
    fn test_register_exposes_runtime_default_without_override() {
        let storage = CVarStorage::new();
        storage.register("PraiseTheSun", Some("1"));
        assert_eq!(storage.get("PraiseTheSun"), Some("1".to_string()));
        // The second call fills the default.
        storage.register("PraiseTheSun", Some("1"));
        assert_eq!(storage.get_default("PraiseTheSun"), Some("1".to_string()));
        assert!(storage.all_keys().iter().any(|key| key == "PraiseTheSun"));
    }

    #[cfg(feature = "retail-12-0-5")]
    #[test]
    fn patch_12_0_5_renamed_restriction_cvars() {
        let storage = CVarStorage::new();
        assert_eq!(
            storage.get_default("addonCombatRestrictionsForced"),
            Some("0".to_string())
        );
        assert_eq!(storage.get("AllowSpectateMode"), Some("1".to_string()));
        assert_eq!(storage.get("secretCombatRestrictionsForced"), None);
        assert_eq!(storage.get_default("cameraDistanceFixedValue"), None);
    }

    #[cfg(feature = "retail-12-0-7")]
    #[test]
    fn patch_12_0_7_cvar_defaults_match_retail() {
        let storage = CVarStorage::new();
        for (name, value) in PATCH_12_0_7_CVARS {
            assert_eq!(storage.get(name), Some((*value).to_string()), "{name}");
            assert_eq!(
                storage.get_default(name),
                Some((*value).to_string()),
                "{name}"
            );
        }
        assert!(storage.get_bool("assistedCombatReduceHighlights"));
        assert!(!storage.get_bool("developerLogFilterDebug"));
        assert_eq!(
            storage.get("gxWindowedResolution"),
            Some("auto".to_string())
        );
        for name in PATCH_12_0_7_REMOVED_CVARS {
            assert_eq!(storage.get(name), None, "{name}");
        }
    }
}

/// Hex selection precedes whitespace/sign handling in the native cache parser.
fn cached_integer_nonzero(value: &str) -> bool {
    let (digits, radix) = if let Some(hex) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        (hex, 16)
    } else {
        let trimmed = value.trim_start_matches(|ch: char| ch.is_ascii_whitespace());
        (
            trimmed
                .strip_prefix('+')
                .or_else(|| trimmed.strip_prefix('-'))
                .unwrap_or(trimmed),
            10,
        )
    };
    digits
        .chars()
        .map_while(|ch| ch.to_digit(radix))
        .any(|digit| digit != 0)
}

#[test]
fn native_cached_integer_truth_prefixes() {
    for value in ["-1", "+1", " 8", "08", "8 ", "8junk", "0x10", "0Xf"] {
        assert!(cached_integer_nonzero(value), "{value:?}");
    }
    for value in [
        "-0", "+0x10", "-0x10", " 0x10", "+ 1", "true", "false", "junk", "0x0junk",
    ] {
        assert!(!cached_integer_nonzero(value), "{value:?}");
    }
}
