use crate::lua_api::game_data::{AuraIcon, AuraInfo};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::create_table_with_capacity;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::table_set_num;
use crate::spell_description_resolver::aura_points::aura_points;
use rilua::Val;
use rilua::vm::state::LuaState;

const AURA_DATA_HASH_FIELDS: usize = 23;

#[derive(Clone, Debug, Default)]
pub struct GroupBuffSettings {
    pub visual_alerts: Vec<GroupBuffAlert>,
    pub hidden_spell_ids: Vec<i32>,
}

#[derive(Clone, Debug)]
pub struct GroupBuffAlert {
    pub spell_id: i32,
    pub visual_value: i32,
}

// ── Filter handling ──────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
pub enum AuraFilter {
    Helpful,
    Harmful,
    ExternalDefensive,
    /// Torghast anima powers. The sim has no MAW auras, so this variant
    /// matches nothing — preventing Blizzard_MawBuffs from showing outside
    /// Torghast when the player has any ordinary buff.
    Maw,
}

pub fn aura_matches_filter(aura: &AuraInfo, filter: AuraFilter) -> bool {
    match filter {
        AuraFilter::Helpful => aura.is_helpful,
        AuraFilter::Harmful => !aura.is_helpful,
        AuraFilter::ExternalDefensive => false,
        AuraFilter::Maw => false,
    }
}

pub(crate) fn target_fixture_auras() -> Vec<AuraInfo> {
    let debuffs = crate::lua_api::game_data::target_debuffs();
    let aura = |((name, icon, debuff), instance)| {
        let (spell_id, duration, applications, dispel_type) = debuff;
        target_fixture_aura(
            name,
            spell_id,
            icon,
            duration,
            applications,
            dispel_type,
            instance,
        )
    };
    debuffs.into_iter().zip(1..).map(aura).collect()
}

fn target_fixture_aura(
    name: &str,
    spell_id: i32,
    icon: i32,
    duration: f64,
    applications: i32,
    dispel_type: Option<&str>,
    aura_instance_id: i32,
) -> AuraInfo {
    AuraInfo {
        name: name.to_string(),
        spell_id,
        icon: crate::lua_api::game_data::AuraIcon::FileId(icon),
        duration,
        expiration_time: duration,
        applications,
        source_unit: "target".to_string(),
        is_helpful: false,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: false,
        is_from_player_or_player_pet: false,
        dispel_type: dispel_type.map(str::to_string),
        aura_instance_id,
    }
}

pub fn collect_unit_auras(state: &mut LuaState, unit: &str, filter: AuraFilter) -> Vec<AuraInfo> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    let token = super::unit_misc::normalize_unit_token(unit);
    let unit = super::unit_api::resolve_mouseover(&sim, token.as_ref());
    if !super::group_queries::unit_exists_in_state(&sim, unit) {
        return Vec::new();
    }
    let auras = collect_existing_unit_auras(&sim, unit, filter);
    #[cfg(feature = "retail-12-0-7")]
    let auras = classify_vehicle_auras(auras, &sim.player_controlled_vehicle_sources);
    auras
}

pub fn collect_existing_unit_auras(
    sim: &crate::lua_api::state::SimState,
    unit: &str,
    filter: AuraFilter,
) -> Vec<AuraInfo> {
    let unit = super::unit_api::canonical_unit(sim, unit);
    if unit == "player" {
        return matching_auras(&sim.player.buffs, filter);
    }
    if let Some(index) = super::unit_api::active_group_member_index(sim, unit) {
        return party_member_auras(sim, index, filter);
    }
    if unit == "target" && sim.current_target.is_some() {
        return matching_auras(&sim.target_auras, filter);
    }
    Vec::new()
}

fn matching_auras(auras: &[AuraInfo], filter: AuraFilter) -> Vec<AuraInfo> {
    auras
        .iter()
        .filter(|aura| aura_matches_filter(aura, filter))
        .cloned()
        .collect()
}

/// Party members store helpful and harmful auras in separate lists.
fn party_member_auras(
    sim: &crate::lua_api::state::SimState,
    index: usize,
    filter: AuraFilter,
) -> Vec<AuraInfo> {
    let Some(member) = sim.party_members.get(index) else {
        return Vec::new();
    };
    match filter {
        AuraFilter::Helpful => member.buffs.clone(),
        AuraFilter::Harmful => member.debuffs.clone(),
        AuraFilter::ExternalDefensive | AuraFilter::Maw => Vec::new(),
    }
}

/// INFERRED token identity and live ownership timing; never mutates stored AuraInfo.
#[cfg(feature = "retail-12-0-7")]
fn classify_vehicle_auras(
    auras: Vec<AuraInfo>,
    controlled_sources: &std::collections::HashSet<String>,
) -> Vec<AuraInfo> {
    auras
        .into_iter()
        .map(|mut aura| {
            let controlled_vehicle = controlled_sources.contains(&aura.source_unit);
            aura.is_from_player_or_player_pet |= controlled_vehicle;
            aura
        })
        .collect()
}

// ── UNIT_AURA payload ────────────────────────────────────────────────────────

/// Whether the pinned documentation for `profile` declares the
/// `UnitAuraUpdateInfo` payload on `UNIT_AURA`.
///
/// Retail, PTR and Forever declare it at
/// `Blizzard_APIDocumentationGenerated/UnitConstantsDocumentation.lua:56-64`;
/// Mists, Era and Anniversary declare it at `:32-40` of the same file. Wrath
/// publishes no generated documentation for this event, so it keeps the
/// existing `isFullUpdate`-only payload.
fn declares_unit_aura_update_info(profile: crate::client_profile::ClientProfile) -> bool {
    use crate::client_profile::ClientProfile;
    matches!(
        profile,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    )
}

/// Native `UnitAuraUpdateInfo` for a full update of `unit`.
///
/// `isFullUpdate` is non-nilable; the change lists are nilable, so a full
/// update lists every current aura in `addedAuras` and omits the other lists.
pub(crate) fn full_update_info(state: &mut LuaState, unit: &str) -> Val {
    let info = create_table(state);
    table_set(state, info, "isFullUpdate", Val::Bool(true));
    if !declares_unit_aura_update_info(crate::client_profile::ACTIVE) {
        return info;
    }
    let auras = all_unit_auras(state, unit);
    let added = create_table(state);
    if let Val::Table(added_ref) = added {
        for (index, aura) in auras.iter().enumerate() {
            let aura_data = build_aura_table(state, aura, unit);
            table_set_num(state, added_ref, (index + 1) as f64, aura_data);
        }
    }
    table_set(state, info, "addedAuras", added);
    info
}

/// Native `UnitAuraUpdateInfo` for an incremental removal.
pub(crate) fn removal_info(state: &mut LuaState, instance_ids: &[i32]) -> Val {
    let info = create_table(state);
    table_set(state, info, "isFullUpdate", Val::Bool(false));
    if !declares_unit_aura_update_info(crate::client_profile::ACTIVE) {
        return info;
    }
    let removed = create_table(state);
    if let Val::Table(removed_ref) = removed {
        for (index, instance_id) in instance_ids.iter().enumerate() {
            table_set_num(
                state,
                removed_ref,
                (index + 1) as f64,
                Val::Num(f64::from(*instance_id)),
            );
        }
    }
    table_set(state, info, "removedAuraInstanceIDs", removed);
    info
}

/// Every helpful and harmful aura on `unit`, including display-blocked ones.
pub fn all_unit_auras(state: &mut LuaState, unit: &str) -> Vec<AuraInfo> {
    let mut auras = collect_unit_auras(state, unit, AuraFilter::Helpful);
    for aura in collect_unit_auras(state, unit, AuraFilter::Harmful) {
        if !auras
            .iter()
            .any(|seen| seen.aura_instance_id == aura.aura_instance_id)
        {
            auras.push(aura);
        }
    }
    auras
}

pub fn unit_has_aura(state: &mut LuaState, unit: &str, spell_id: i32) -> bool {
    let auras = all_unit_auras(state, unit);
    auras.iter().any(|aura| aura.spell_id == spell_id)
}

// ── Aura table builder ───────────────────────────────────────────────────────

pub fn build_aura_table(state: &mut LuaState, aura: &AuraInfo, unit: &str) -> Val {
    let t = create_table_with_capacity(state, AURA_DATA_HASH_FIELDS);
    write_aura_identity(state, t, aura, unit);
    write_aura_flags(state, t, aura);
    t
}

fn write_aura_identity(state: &mut LuaState, t: Val, aura: &AuraInfo, unit: &str) {
    let name = create_string(state, &aura.name);
    // R88h269 VERIFIED (70707): sourceUnit resolves from the aura's recorded
    // source, not the recipient: a local-pet source stays "pet" on the player,
    // a player source stays "player". An empty stored token is unmodeled;
    // on the player unit it keeps the established "player" projection.
    let source_unit = if aura.source_unit.is_empty() && unit == "player" {
        "player"
    } else {
        aura.source_unit.as_str()
    };
    let source = create_string(state, source_unit);
    let points = points_table(state, aura, source_unit);
    // Retail contract: dispelName is nilable — absent for non-dispellable auras.
    let dispel = aura.dispel_type.as_deref().map(|d| create_string(state, d));

    table_set(state, t, "name", name);
    write_aura_icon(state, t, &aura.icon);
    table_set(state, t, "applications", Val::Num(aura.applications as f64));
    table_set(state, t, "charges", Val::Num(aura.applications as f64));
    table_set(state, t, "stackCount", Val::Num(aura.applications as f64));
    if let Some(dispel) = dispel {
        table_set(state, t, "dispelName", dispel);
    }
    write_aura_identity_metadata(state, t, aura, source, points);
}

/// VERIFIED (clean room answer 713, A4): a table, also without an amount.
fn points_table(state: &mut LuaState, aura: &AuraInfo, source_unit: &str) -> Val {
    let points = borrow_state(state)
        .map(|sim| aura_points(&sim, aura, source_unit))
        .unwrap_or_default();
    let table = create_table(state);
    if let Val::Table(table_ref) = table {
        for (index, amount) in points.into_iter().enumerate() {
            table_set_num(
                state,
                table_ref,
                (index + 1) as f64,
                Val::Num(f64::from(amount)),
            );
        }
    }
    table
}

fn write_aura_identity_metadata(
    state: &mut LuaState,
    table: Val,
    aura: &AuraInfo,
    source: Val,
    points: Val,
) {
    table_set(state, table, "duration", Val::Num(aura.duration));
    table_set(
        state,
        table,
        "expirationTime",
        Val::Num(aura.expiration_time),
    );
    table_set(state, table, "sourceUnit", source);
    table_set(state, table, "spellId", Val::Num(aura.spell_id as f64));
    table_set(state, table, "timeMod", Val::Num(1.0));
    table_set(state, table, "points", points);
    table_set(
        state,
        table,
        "auraInstanceID",
        Val::Num(aura.aura_instance_id as f64),
    );
}

fn write_aura_icon(state: &mut LuaState, table: Val, icon: &AuraIcon) {
    let value = match icon {
        AuraIcon::FileId(file_id) => Val::Num(*file_id as f64),
        AuraIcon::Path(path) => create_string(state, path),
    };
    table_set(state, table, "icon", value);
}

fn write_aura_flags(state: &mut LuaState, t: Val, aura: &AuraInfo) {
    table_set(state, t, "isStealable", Val::Bool(aura.is_stealable));
    table_set(state, t, "nameplateShowPersonal", Val::Bool(false));
    table_set(state, t, "canApplyAura", Val::Bool(aura.can_apply_aura));
    table_set(state, t, "isBossAura", Val::Bool(false));
    table_set(
        state,
        t,
        "isFromPlayerOrPlayerPet",
        Val::Bool(aura.is_from_player_or_player_pet),
    );
    table_set(state, t, "nameplateShowAll", Val::Bool(false));
    table_set(state, t, "isHelpful", Val::Bool(aura.is_helpful));
    table_set(state, t, "isHarmful", Val::Bool(!aura.is_helpful));
    table_set(
        state,
        t,
        "isNameplateOnly",
        Val::Bool(aura.is_nameplate_only),
    );
    table_set(state, t, "isRaid", Val::Bool(aura.is_raid));
}
