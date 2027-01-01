//! INFERRED: Retail tracking rows and mask behavior follow the mainline menu consumer;
//! R88dp (native evidence pending).

use super::helpers::{ensure_namespace, global_val};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, create_table_with_fields,
    val_to_string,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

mod poi_texture_coords;

/// PTR 12.1.7 and Forever: up to `VendorAmmo`. Retail ends at `AccountBanker` (answer 462).
const AMMO_FILTER_MASK: i32 = 0x1ff_ffff;
const RETAIL_FILTER_MASK: i32 = 0x7f_ffff;
/// Retail build 70688 initialized tracking-default mask.
const RETAIL_TRACKING_DEFAULT_MASK: u32 = 0x2f5aef;
const FOREVER_DEFAULT_MASK: u32 = 2_162_728;

struct TrackingRow {
    key: &'static str,
    filter: u32,
    texture: u32,
    subtype: i32,
    /// Bit `1 << class ID`; zero has no class limit. INFERRED (answer 462): 16 is rogue, 26 is
    /// warrior, hunter and rogue.
    classes: u32,
}
const ROWS: &[TrackingRow] = &[
    TrackingRow {
        key: "AUCTIONEER",
        filter: 1,
        texture: 136452,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "BANKER",
        filter: 2,
        texture: 136453,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "BANKER",
        filter: 4194304,
        texture: 136453,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "BARBER",
        filter: 262144,
        texture: 3852099,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "BATTLEMASTER",
        filter: 4,
        texture: 136454,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "FLIGHTMASTER",
        filter: 8,
        texture: 136456,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "VENDOR_FOOD",
        filter: 16,
        texture: 136457,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "VENDOR_POISON",
        filter: 1048576,
        texture: 136462,
        subtype: 2,
        classes: 16,
    },
    TrackingRow {
        key: "VENDOR_AMMO",
        filter: 16777216,
        texture: 136451,
        subtype: 2,
        classes: 26,
    },
    TrackingRow {
        key: "INNKEEPER",
        filter: 32,
        texture: 136458,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "ITEM_UPGRADE_MASTER",
        filter: 524288,
        texture: 4025144,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "MAILBOX",
        filter: 64,
        texture: 136459,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "TRAINER_CLASS",
        filter: 8388608,
        texture: 136455,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "TRAINER_PROFESSION",
        filter: 128,
        texture: 136463,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "VENDOR_REAGENT",
        filter: 256,
        texture: 136464,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "REPAIR",
        filter: 512,
        texture: 136465,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "STABLEMASTER",
        filter: 2048,
        texture: 136466,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "TRANSMOGRIFIER",
        filter: 4096,
        texture: 1598183,
        subtype: 2,
        classes: 0,
    },
    TrackingRow {
        key: "TRIVIAL_QUESTS",
        filter: 1024,
        texture: 237607,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "ACCOUNT_COMPLETED_QUESTS",
        filter: 2097152,
        texture: 4675649,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "POI",
        filter: 8192,
        texture: 457292,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "TARGET",
        filter: 16384,
        texture: 524052,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "FOCUS",
        filter: 32768,
        texture: 524051,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "QUEST_POIS",
        filter: 65536,
        texture: 535616,
        subtype: -1,
        classes: 0,
    },
    TrackingRow {
        key: "DIGSITES",
        filter: 131072,
        texture: 535615,
        subtype: -1,
        classes: 0,
    },
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Minimap")?;
    if tracking_filter_mask() != 0 {
        register_filter_queries(state, namespace)?;
    }
    if ACTIVE.shares_retail_12_api() {
        register_modern_queries(state, namespace)?;
        table_set_rust_fn_static(state, namespace, "SetMinimapInsetInfo", set_minimap_inset)?;
        table_set_rust_fn_static(
            state,
            namespace,
            "ClearMinimapInsetInfo",
            clear_minimap_inset,
        )?;
    }
    // The six wowless lists name it. Wrath has the global `WorldMap_GetPOITextureCoords`.
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetPOITextureCoords",
            poi_texture_coords::query,
        )?;
    }
    table_set_rust_fn_static(state, namespace, "GetViewRadius", get_view_radius)?;
    table_set_rust_fn_static(state, namespace, "GetTrackingFilter", get_tracking_filter)?;
    // Mists, Era and Anniversary track with spells: `classic_tracking` publishes these.
    if !cfg!(classic_client_api) {
        register_row_queries(state, namespace)?;
    }
    Ok(())
}

fn register_row_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetNumTrackingTypes", |state| {
        let count = eligible_rows(state)?.count();
        state.push(Val::Num(count as f64));
        Ok(1)
    })?;
    table_set_rust_fn_static(state, namespace, "GetTrackingInfo", get_tracking_info)?;
    table_set_rust_fn_static(state, namespace, "SetTracking", set_tracking)?;
    table_set_rust_fn_static(state, namespace, "ClearAllTracking", clear_tracking)
}

fn register_filter_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // MinimapDocumentation.lua:34,142 (PTR 70493, Retail, Forever).
    table_set_rust_fn_static(state, namespace, "GetDefaultTrackingValue", query_default)?;
    table_set_rust_fn_static(state, namespace, "IsFilteredOut", is_filtered_out)
}

fn register_modern_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "ShouldUseHybridMinimap",
        should_use_hybrid_minimap,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsTrackingHiddenQuests",
        tracks_hidden_quests,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE.shares_retail_12_api() {
        builder
            .set_function("SetMinimapTrackingMask", set_tracking_mask)?
            .set_function("SetShouldUseHybridMinimap", set_should_use_hybrid_minimap)?
            .set_function("SetMinimapViewRadius", set_view_radius)
    } else {
        Ok(builder)
    }
}

fn get_view_radius(state: &mut LuaState) -> LuaResult<u32> {
    let radius = borrow_state(state)?.minimap_view_radius;
    state.push(Val::Num(radius));
    Ok(1)
}

fn set_view_radius(state: &mut LuaState) -> LuaResult<u32> {
    let radius = f64::from_stack(state, 1)?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(runtime_error(
            "minimap view radius must be positive and finite",
        ));
    }
    borrow_state_mut(state)?.minimap_view_radius = radius;
    Ok(0)
}

fn should_use_hybrid_minimap(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = borrow_state(state)?
        .should_use_hybrid_minimap
        .unwrap_or(false);
    state.push(Val::Bool(supplied));
    Ok(1)
}

fn set_should_use_hybrid_minimap(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.should_use_hybrid_minimap = Some(supplied);
    Ok(0)
}

fn set_tracking_mask(state: &mut LuaState) -> LuaResult<u32> {
    let mask = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.minimap_tracking_mask = Some(mask);
    Ok(0)
}

fn tracking_filter_mask() -> i32 {
    match ACTIVE {
        ClientProfile::Ptr | ClientProfile::WowForever => AMMO_FILTER_MASK,
        ClientProfile::Retail => RETAIL_FILTER_MASK,
        // No legacy tracking rows are supplied in this simulator scenario.
        _ => 0,
    }
}

fn tracking_default_mask() -> u32 {
    if ACTIVE == ClientProfile::WowForever {
        FOREVER_DEFAULT_MASK
    } else {
        RETAIL_TRACKING_DEFAULT_MASK
    }
}

fn eligible_rows(state: &mut LuaState) -> LuaResult<impl Iterator<Item = &'static TrackingRow>> {
    let sim = borrow_state(state)?;
    let class_mask = if sim.player.present {
        u32::try_from(sim.player.class_index)
            .ok()
            .and_then(|class_id| 1u32.checked_shl(class_id))
            .unwrap_or(0)
    } else {
        0
    };
    Ok(ROWS.iter().filter(move |row| {
        row.filter <= tracking_filter_mask() as u32
            && (row.classes == 0 || row.classes & class_mask != 0)
    }))
}

fn tracking_row(state: &mut LuaState) -> LuaResult<Option<&'static TrackingRow>> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(index) = value else {
        return Ok(None);
    };
    if index < 1.0 || index.fract() != 0.0 {
        return Ok(None);
    }
    Ok(eligible_rows(state)?.nth(index as usize - 1))
}

fn tracking_mask(state: &mut LuaState) -> LuaResult<u32> {
    let eligible = eligible_rows(state)?.fold(0, |mask, row| mask | row.filter);
    let mut sim = borrow_state_mut(state)?;
    let initial = sim
        .cvars
        .get("minimapTrackedInfov4")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or_else(tracking_default_mask)
        & eligible;
    Ok(*sim.minimap_tracking_mask.get_or_insert(initial))
}

fn query_default(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Nil => return Err(runtime_error("GetDefaultTrackingValue requires filterType")),
        Val::Num(number) => number,
        Val::Str(_) => val_to_string(state, value)
            .and_then(|s| s.trim().parse::<f64>().ok())
            .unwrap_or(0.0),
        _ => 0.0,
    };
    if !number.is_finite() || number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        return Err(runtime_error(
            "GetDefaultTrackingValue filterType integer overflow",
        ));
    }
    let filter = number as i32;
    let max_filter = tracking_filter_mask();
    let default_mask = tracking_default_mask();
    if !(0..=max_filter).contains(&filter) {
        return Err(runtime_error(
            "GetDefaultTrackingValue filterType out of range",
        ));
    }
    let filter = filter as u32;
    state.push(Val::Bool(default_mask & filter == filter));
    Ok(1)
}

fn is_filtered_out(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(filter) = value else {
        return Err(runtime_error("IsFilteredOut requires a numeric filterType"));
    };
    if !(0.0..=f64::from(tracking_filter_mask())).contains(&filter) || filter.fract() != 0.0 {
        return Err(runtime_error("IsFilteredOut filterType out of range"));
    }
    let filter = filter as u32;
    let mask = tracking_mask(state)?;
    state.push(Val::Bool(filter != 0 && filter & mask == 0));
    Ok(1)
}

fn tracks_hidden_quests(state: &mut LuaState) -> LuaResult<u32> {
    // R88h139 and MinimapConstantsDocumentation.lua: MinimapTrackingFilter.TrivialQuests.
    const TRIVIAL_QUESTS: u32 = 1024;
    let present = borrow_state(state)?.player.present;
    let tracks = present && tracking_mask(state)? & TRIVIAL_QUESTS != 0;
    state.push(Val::Bool(tracks));
    Ok(1)
}

fn get_tracking_filter(state: &mut LuaState) -> LuaResult<u32> {
    let row = tracking_row(state)?;
    let table = if let Some(row) = row {
        create_table_with_fields(state, &[("filterID", Val::Num(f64::from(row.filter)))])
    } else if tracking_filter_mask() == 0 {
        // Preserve the existing legacy empty-catalog return shape.
        create_table_with_fields(
            state,
            &[("filterID", Val::Num(0.0)), ("spellID", Val::Num(0.0))],
        )
    } else {
        create_table_with_fields(state, &[])
    };
    state.push(table);
    Ok(1)
}

fn get_tracking_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = tracking_row(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let active = tracking_mask(state)? & row.filter != 0;
    let key = format!("MINIMAP_TRACKING_{}", row.key);
    let name = match global_val(state, &key) {
        name @ Val::Str(_) => name,
        _ => create_string(state, &key),
    };
    let tracking_type = create_string_static(state, "other");
    let info = create_table_with_fields(
        state,
        &[
            ("name", name),
            ("texture", Val::Num(f64::from(row.texture))),
            ("active", Val::Bool(active)),
            ("type", tracking_type),
            ("subType", Val::Num(f64::from(row.subtype))),
        ],
    );
    state.push(info);
    Ok(1)
}

fn set_tracking(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = tracking_row(state)? else {
        return Ok(0);
    };
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let Val::Bool(enabled) = value else {
        return Err(runtime_error("SetTracking requires a boolean"));
    };
    if !borrow_state(state)?.player.present {
        return Ok(0);
    }
    let mask = tracking_mask(state)?;
    let new_mask = if enabled {
        mask | row.filter
    } else {
        mask & !row.filter
    };
    if mask != new_mask {
        borrow_state_mut(state)?.minimap_tracking_mask = Some(new_mask);
        fire_named_event_state(state, "MINIMAP_UPDATE_TRACKING", &[]);
    }
    Ok(0)
}

fn clear_tracking(state: &mut LuaState) -> LuaResult<u32> {
    let mask = tracking_mask(state)?;
    let new_mask = mask & !(tracking_filter_mask() as u32);
    if mask != new_mask {
        borrow_state_mut(state)?.minimap_tracking_mask = Some(new_mask);
        fire_named_event_state(state, "MINIMAP_UPDATE_TRACKING", &[]);
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    fn installs_minimap_tracking_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        // A mage has no tracking spell; the default paladin knows Sense Undead.
        env.exec("A_Admin.SetPlayerClass(8)").expect("class");

        let result: String = env
            .eval(
                r#"
                local filter = C_Minimap.GetTrackingFilter()
                if C_Minimap.GetNumTrackingTypes() ~= 0 then return "tracking-count" end
                if C_Minimap.GetTrackingInfo(1) ~= nil then return "tracking-info" end
                if filter.filterID ~= 0 or filter.spellID ~= 0 then return "filter" end
                if C_Minimap.SetTracking(1, true) ~= nil then return "set" end
                if C_Minimap.ClearAllTracking() ~= nil then return "clear" end
                if C_Minimap.GetViewRadius() ~= 200 then return "radius" end
                return "ok"
                "#,
            )
            .expect("minimap tracking defaults should be callable");

        assert_eq!(result, "ok");
    }

    #[test]
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    fn class_limits_select_the_poison_ammo_and_trainer_rows() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.state().borrow_mut().player.present = true;
        let has_ammo_filter = !cfg!(feature = "client-retail");
        env.exec(&format!("HAS_AMMO_FILTER = {has_ammo_filter}"))
            .expect("client flag");
        env.exec(
            r#"
            local POISON, TRAINER, AMMO = 1048576, 8388608, 16777216
            local function rows()
                local found = {}
                for index = 1, C_Minimap.GetNumTrackingTypes() do
                    found[C_Minimap.GetTrackingFilter(index).filterID] = true
                end
                return found
            end
            local cases = {
                { class = 1, name = "warrior", ammo = true },
                { class = 2, name = "paladin" },
                { class = 3, name = "hunter", ammo = true },
                { class = 4, name = "rogue", poison = true, ammo = true },
                { class = 5, name = "priest" },
            }
            for _, case in ipairs(cases) do
                A_Admin.SetPlayerClass(case.class)
                local found = rows()
                local ammo = HAS_AMMO_FILTER and case.ammo
                assert((found[POISON] or false) == (case.poison or false), case.name .. " poison")
                assert((found[AMMO] or false) == (ammo or false), case.name .. " ammo")
                assert((found[TRAINER] or false) == HAS_AMMO_FILTER, case.name .. " trainer")
            end

            for _, filter in ipairs({ TRAINER, AMMO }) do
                assert(pcall(C_Minimap.IsFilteredOut, filter) == HAS_AMMO_FILTER)
                assert(pcall(C_Minimap.GetDefaultTrackingValue, filter) == HAS_AMMO_FILTER)
            end
            assert(not pcall(C_Minimap.IsFilteredOut, 2 * AMMO))
            assert(C_Minimap.IsFilteredOut(0) == false)
            "#,
        )
        .expect("tracking rows follow the class limits");
    }

    #[test]
    fn preserves_existing_minimap_tracking_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_Minimap = C_Minimap or __wow_namespace()

            function C_Minimap.GetNumTrackingTypes()
                return 2
            end
            function C_Minimap.GetViewRadius()
                return 333
            end
            "#,
        )
        .expect("fixture should install existing C_Minimap providers");

        env.apply_post_load_workarounds();

        let result: (i32, i32) = env
            .eval(
                r#"
                return C_Minimap.GetNumTrackingTypes(),
                    C_Minimap.GetViewRadius()
                "#,
            )
            .expect("existing C_Minimap providers should remain callable");

        assert_eq!(result, (2, 333));
    }
}

// MinimapDocumentation.lua:24,222. VERIFIED (R88h275, 70688/70707): each
// angle clamps independently to [0, f32 TAU]; unordered selects 0
// (INFERRED from compare semantics); scalar stored unclamped.
fn clamp_inset_angle(value: f64) -> f64 {
    if value.is_nan() || value < 0.0 {
        0.0
    } else {
        value.min(f64::from(std::f32::consts::TAU))
    }
}

fn set_minimap_inset(state: &mut LuaState) -> LuaResult<u32> {
    // PTR MinimapDocumentation: (id, minAngle, maxAngle, scalar, isCircular).
    // Retail: (minAngle, maxAngle, scalar). `isCircular` has no model reader.
    let first = if cfg!(feature = "client-ptr") { 2 } else { 1 };
    let min = clamp_inset_angle(f64::from_stack(state, first)?);
    let max = clamp_inset_angle(f64::from_stack(state, first + 1)?);
    let scalar = f64::from_stack(state, first + 2)?;
    #[cfg(feature = "client-ptr")]
    {
        let id = String::from_stack(state, 1)?;
        borrow_state_mut(state)?.minimap_inset_id = Some(id);
    }
    borrow_state_mut(state)?.minimap_inset = Some((min, max, scalar));
    Ok(0)
}

fn clear_minimap_inset(state: &mut LuaState) -> LuaResult<u32> {
    // PTR clears by id: another owner's inset stays.
    #[cfg(feature = "client-ptr")]
    {
        let id = String::from_stack(state, 1)?;
        if borrow_state(state)?.minimap_inset_id.as_deref() != Some(id.as_str()) {
            return Ok(0);
        }
    }
    borrow_state_mut(state)?.minimap_inset = None;
    Ok(0)
}
