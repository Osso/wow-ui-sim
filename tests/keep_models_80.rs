//! keep-models-80: R88h270 item-tooltip miss arity, R88h254 LFG encounter
//! miss arity, R88h270 loot-roll event arity, R88h275 minimap inset clamp.
//! Each case uses two distinct supplied inputs on its applicable profiles.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn bare_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.set_screen_size(1600.0, 1200.0);
    env
}

// ============================================================================
// Slice 1 — R88h270 §2: initial item lookup miss. Retail/PTR only: the
// item-link resolution branch exists only there. VERIFIED (70688):
// GetItemByID -> one table + dataInstanceID + empty lines; GetHyperlink
// (item link) -> zero values. Successful placeholder (RETRIEVING_ITEM_INFO,
// type 41) is a distinct stage, not exercised here. 70783 arity is
// INFERRED from the 70688 serializer + original UI contract.
// Consumer: loaded GameTooltip (TooltipDataHandler SetHyperlink path).
// ============================================================================

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn hyperlink_item_miss_returns_no_values_while_get_item_by_id_returns_table() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    env.exec(
        r#"
        -- Input 1: initial lookup miss (guaranteed-absent id, not a
        -- catalog-scheduled id such as 19019/25/2772/1208).
        local miss_id = 999999001
        local by_id = C_TooltipInfo.GetItemByID(miss_id)
        assert(select('#', C_TooltipInfo.GetItemByID(miss_id)) == 1,
            "GetItemByID miss must return exactly one value")
        assert(type(by_id) == "table", "GetItemByID miss must return a table")
        assert(by_id.dataInstanceID ~= nil, "miss table must carry dataInstanceID")
        assert(by_id.lines ~= nil and #by_id.lines == 0, "miss lines must be empty")
        local link = "item:" .. miss_id .. ":0:0:0:0:0:0:0:0:0"
        assert(select('#', C_TooltipInfo.GetHyperlink(link)) == 0,
            "GetHyperlink miss must return zero values")
        -- Loaded consumer: GameTooltip:SetHyperlink with no primary data
        -- hides the widget (TooltipDataHandler.lua:245-277 contract).
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetHyperlink(link)
        assert(not GameTooltip:IsShown() or GameTooltip:GetPrimaryTooltipData() == nil,
            "hyperlink miss must not publish tooltip data")
        -- Input 2: known id through the same hyperlink route.
        local ok_link = "item:6948:0:0:0:0:0:0:0:0:0"
        assert(select('#', C_TooltipInfo.GetHyperlink(ok_link)) == 1,
            "known hyperlink must return one value")
        local hit = C_TooltipInfo.GetHyperlink(ok_link)
        assert(type(hit) == "table" and hit.lines ~= nil and #hit.lines >= 1,
            "known hyperlink must carry lines")
        local hit_by_id = C_TooltipInfo.GetItemByID(6948)
        assert(hit_by_id.lines[1].leftText ~= nil, "known item first line must have text")
        GameTooltip:SetHyperlink(ok_link)
        assert(GameTooltip:GetPrimaryTooltipData() ~= nil,
            "known hyperlink must publish tooltip data")
        "#,
    )
    .unwrap();
}

// ============================================================================
// Slice 2 — R88h254 §2: GetLFGDungeonEncounterInfo miss arity. Retail only:
// the zero-values path is VERIFIED for Retail; Forever keeps its legacy
// producer (1 nil / fabricated rows are out of scope here).
// VERIFIED: missing dungeon -> zero values; exhausted index on an existing
// dungeon -> four explicit nils.
// ============================================================================

#[cfg(feature = "client-retail")]
#[test]
fn lfg_dungeon_encounter_info_missing_dungeon_returns_no_values() {
    let env = bare_env();
    env.exec(
        r#"
        -- Input 1: missing dungeon (present in no supplied catalog).
        assert(select('#', GetLFGDungeonEncounterInfo(999999001, 1)) == 0,
            "missing dungeon must return zero values")
        -- Input 2: exhausted index on a known dungeon (seeded 1203)
        -- returns four explicit nils (VERIFIED ordinary path).
        local a, b, c, d = GetLFGDungeonEncounterInfo(1203, 99)
        assert(select('#', GetLFGDungeonEncounterInfo(1203, 99)) == 4,
            "exhausted known dungeon must return 4 values")
        assert(a == nil and b == nil and c == nil and d == nil,
            "exhausted row must be four explicit nils")
        "#,
    )
    .unwrap();
}

// ============================================================================
// Slice 3 — R88h270 §3: START_LOOT_ROLL arity and queryable-at-dispatch.
// VERIFIED (70688 serializer): three positions incl. nil third when absent.
// INFERRED (70783 native dispatch unmeasured; declaration + consumer
// VERIFIED). Producer is the shared admin dispatch on Retail/Forever.
// ============================================================================

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn start_loot_roll_event_carries_third_nil_and_roll_is_queryable_at_dispatch() {
    let env = bare_env();
    env.exec(
        r#"
        local seen = {}
        local f = CreateFrame("Frame")
        f:RegisterEvent("START_LOOT_ROLL")
        f:SetScript("OnEvent", function(self, event, ...)
            local args = {...}
            local _, name_at_dispatch = GetLootRollItemInfo(args[1])
            seen[#seen + 1] = {count = select('#', ...), id = args[1],
                time = args[2], handle = args[3], name = name_at_dispatch}
        end)
        -- Input 1: differing roll/item ids; roll 4242 names item 6948 by link.
        A_Admin.StartLootRoll(4242, 60, "Hearthstone", "Interface\\Icons\\INV_Misc_Rune_01", 1, 1,
            "item:6948:0:0:0:0:0:0:0:0:0")
        assert(#seen == 1, "one dispatch expected")
        assert(seen[1].count == 3, "START_LOOT_ROLL must carry 3 positions, got " .. seen[1].count)
        assert(seen[1].id == 4242 and seen[1].time == 60, "payload identity")
        assert(seen[1].handle == nil, "absent lootHandle must be explicit nil")
        assert(seen[1].name == "Hearthstone",
            "roll must be queryable by roll ID at dispatch, got " .. tostring(seen[1].name))
        local _, name_after = GetLootRollItemInfo(4242)
        assert(name_after == "Hearthstone", "roll stays queryable after dispatch")
        -- Input 2: a second distinct roll id must not alias the first.
        A_Admin.StartLootRoll(4343, 30, "Copper Coin", "Interface\\Icons\\INV_Misc_Coin_01", 0, 1)
        assert(seen[2].count == 3 and seen[2].handle == nil, "second roll arity")
        assert(seen[2].name == "Copper Coin", "second roll name at dispatch")
        local _, first_again = GetLootRollItemInfo(4242)
        assert(first_again == "Hearthstone", "first roll must not be overwritten")
        "#,
    )
    .unwrap();
}

// ============================================================================
// Slice 4 — R88h275: C_Minimap.SetMinimapInsetInfo angle clamp.
// VERIFIED (70688/70707): each angle clamped independently to
// [0, f32 TAU]; unordered (NaN) -> 0 is INFERRED; scalar unclamped.
// Registered on Retail, PTR and Forever. PTR passes an owner id first and
// `isCircular` last (PTR MinimapDocumentation).
// ============================================================================

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn set_inset_call(min: &str, max: &str, scalar: &str) -> String {
    if cfg!(feature = "client-ptr") {
        format!("C_Minimap.SetMinimapInsetInfo('owner', {min}, {max}, {scalar}, true)")
    } else {
        format!("C_Minimap.SetMinimapInsetInfo({min}, {max}, {scalar})")
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn minimap_inset_angles_clamp_independently_scalar_unclamped() {
    let env = bare_env();
    let stored = |env: &WowLuaEnv| env.state().borrow().minimap_inset;
    env.exec(&set_inset_call("-1.5", "99.0", "2.5")).unwrap();
    let (lo, hi, sc) = stored(&env).expect("inset stored");
    assert_eq!(lo, 0.0);
    assert_eq!(hi, f64::from(std::f32::consts::TAU));
    assert_eq!(sc, 2.5);
    env.exec(&set_inset_call("0/0", "1.25", "-7.0")).unwrap();
    let (lo, hi, sc) = stored(&env).expect("inset stored");
    assert_eq!(lo, 0.0, "NaN angle must select zero");
    assert_eq!(hi, 1.25);
    assert_eq!(sc, -7.0, "scalar must stay unclamped");
    env.exec(&set_inset_call("0.5", "1.0", "0.9")).unwrap();
    assert_eq!(stored(&env), Some((0.5, 1.0, 0.9)));
    if cfg!(feature = "client-ptr") {
        env.exec("C_Minimap.ClearMinimapInsetInfo('other')")
            .unwrap();
        assert_eq!(stored(&env), Some((0.5, 1.0, 0.9)));
        env.exec("C_Minimap.ClearMinimapInsetInfo('owner')")
            .unwrap();
    } else {
        env.exec("C_Minimap.ClearMinimapInsetInfo()").unwrap();
    }
    assert_eq!(stored(&env), None);
}
