//! Host-supplied startup inputs. These are simulator fixtures, not native defaults.

pub mod bank_access;

use crate::client_profile::{ACTIVE, ClientProfile};
pub use crate::lua_api::globals::auras::GroupBuffAlert;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::collections::{HashMap, HashSet};

// BankType values follow pinned ItemConstantsDocumentation.lua:17-27.
const BANK_TYPE_IDS: [i32; 3] = [0, 1, 2];

/// Explicit inputs for 70532 consumers whose native policy is not established.
/// Empty collections mean the host supplied no entries; false flags describe
/// the empty simulator world, not an inferred native account or character.
#[derive(Debug, Default)]
pub struct StartupInputs {
    /// `HideCursor` ran after the last `ShowCursor`.
    pub cursor_hidden: bool,
    pub ping_enabled: bool,
    pub purchasable_bank_types: HashSet<i32>,
    pub bank_locked_reasons: HashMap<i32, i32>,
    pub max_bank_tab_types: HashSet<i32>,
    pub next_bank_tabs: HashMap<i32, PurchasableBankTab>,
    pub should_use_player_bags_in_bank: bool,
    pub trading_post_available: bool,
    pub tutorials_tab_available: bool,
    pub viewable_bank_types: Vec<i32>,
    pub purchased_bank_tabs: HashMap<i32, Vec<BankTabData>>,
    pub pending_bank_sorts: Vec<i32>,
    pub bank_access: HashMap<i32, bank_access::BankAccess>,
    pub match_complete: bool,
    pub pvp_season_end_elapsed: Option<f64>,
    pub target_spell_id: Option<i32>,
    pub external_event: Option<ExternalEvent>,
    pub group_buff_alerts: Vec<GroupBuffAlert>,
    /// Ordered, host-supplied account locale catalog.
    pub preferred_locales: Vec<(i32, String)>,
    /// Selected provider observation, independent of voice login and connection.
    pub active_voice_provider_id: u8,
    pub preferred_voice_provider_id: u8,
    pub party_voice_provider_id: Option<u8>,
    pub discord_voice_enabled: bool,
}

impl StartupInputs {
    /// Best guesses for the stock simulator scenario, not native observations.
    pub(crate) fn stock() -> Self {
        let mut inputs = Self::default();
        if ACTIVE == ClientProfile::WowForever {
            // Idle stock scenario: no targeting spell. The pinned declaration
            // (SpellDocumentation.lua:631) returns a non-nilable number; zero is
            // a researched best guess, not aso native evidence.
            inputs.target_spell_id = Some(0);
            // The capability byte of the client is 1 on Forever and 0 on PTR: VERIFIED (answer 656, Q19).
            inputs.should_use_player_bags_in_bank = true;
        }
        // A world state of the server decides on Retail and PTR (INFERRED: it is on). Forever has no expression
        // 38537, so the answer is false.
        inputs.trading_post_available =
            matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
        // No client has a condition for the tutorials tab.
        inputs.tutorials_tab_available = true;
        inputs
    }
}

/// Lua and Rust current-value readers share the same effective CVar storage.
pub fn read_current_cvar(state: &LuaState, name: &str) -> LuaResult<Option<String>> {
    Ok(borrow_state(state)?.cvars.get(name))
}

pub fn read_bank_type(value: Val) -> LuaResult<i32> {
    match value {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && number >= f64::from(i32::MIN)
                && number <= f64::from(i32::MAX)
                && BANK_TYPE_IDS.contains(&(number as i32)) =>
        {
            Ok(number as i32)
        }
        _ => Err(rilua::runtime_error(
            "bankType must be a documented Enum.BankType value",
        )),
    }
}

/// Pinned Forever API/selected-consumer event names; registration is not event generation.
pub(crate) fn accepts_event(name: &str) -> bool {
    ACTIVE == ClientProfile::WowForever
        && matches!(
            name,
            "SECURE_TRANSFER_CONFIRM_TAKE_MAIL_MONEY"
                | "SHARD_TRANSFER_CANCELLED"
                | "EXTERNAL_EVENT_LAUNCH_URL_RESULT"
                | "EXTERNAL_EVENT_URL_CHANGED"
                | "SOCIAL_UI_SOCIAL_QUEUE_SYSTEM_STATUS_UPDATED"
                | "SOCIAL_UI_RAID_LIST_SYSTEM_STATUS_UPDATED"
                // Selected Mainline glue consumers register these during OnLoad.
                | "CHARACTER_UNDELETE_STARTED"
                | "SUPER_DISTRICT_LIST_UPDATED"
                | "GAME_RULES_CHANGED"
                | "SKILL_LINES_CHANGED"
                // Forever 70707 GameRulesDocumentation.lua:397–401.
                | "SETTINGS_HEADER_TEXT_UPDATE"
                // Forever 70707 TransmogOutfitInfoDocumentation.lua:855.
                | "VIEWED_TRANSMOG_OUTFIT_SLOT_OPTION_CHANGED"
                | "CHAR_SELECT_BACKGROUND_MODEL_READY"
                | "CHAR_CREATE_BACKGROUND_MODEL_READY"
        )
}

/// Supplied 70532 PurchasableBankTabData offer fields. The supplied
/// canAfford flag is retained for scenario input compatibility but the
/// published value is derived from player money (R88h267 VERIFIED).
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchasableBankTab {
    pub tab_cost: u64,
    #[serde(default)]
    pub can_afford: bool,
    pub purchase_prompt_title: String,
    pub purchase_prompt_body: String,
    pub purchase_prompt_confirmation: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BankTabData {
    #[serde(rename = "ID")]
    pub id: u32,
    pub name: String,
    pub icon: u32,
    pub deposit_flags: u32,
    pub tab_cleanup_confirmation: String,
    pub tab_name_edit_box_header: String,
}

#[derive(Debug)]
pub struct ExternalEvent {
    pub url: String,
    pub can_show: bool,
    pub is_new: bool,
}
