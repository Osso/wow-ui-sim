//! keep-models-81: Forever LFG encounter arity (R88h277), Forever currency
//! tooltip account labels (VERIFIED Retail gates), and mount lore slot
//! (VERIFIED 70783 consumer, empty without catalog text).

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn bare_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.set_screen_size(1600.0, 1200.0);
    env
}

// ============================================================================
// Slice 1 — R88h277: Forever (Camelot) GetLFGDungeonEncounterInfo /
// GetLFGProposalEncounter publish four values (string-or-nil, opener,
// boolean, boolean) on every valid numeric call. Missing dungeon, no active
// proposal, and exhausted index all reach the same filler. Invalid
// arguments take the usage-error path (zero results, error raised).
// Retail keeps its VERIFIED R88h254 four-value shape separately.
// Consumer: original Blizzard LFGFrame.lua proposal/reward tooltips.
// ============================================================================

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_encounter_getters_publish_four_on_valid_calls() {
    let env = bare_env();
    env.exec(
        r#"
        local function arity(...)
            return select('#', ...)
        end
        -- Input 1: missing dungeon still publishes the filler tuple.
        assert(arity(GetLFGDungeonEncounterInfo(999999001, 1)) == 4,
            "missing dungeon must publish 4 values on Forever: " ..
                arity(GetLFGDungeonEncounterInfo(999999001, 1)))
        -- Input 2: exhausted index on a known Forever dungeon (1203).
        assert(arity(GetLFGDungeonEncounterInfo(1203, 99)) == 4,
            "exhausted index must publish 4 values on Forever: " ..
                arity(GetLFGDungeonEncounterInfo(1203, 99)))
        local a, b, c, d = GetLFGDungeonEncounterInfo(1203, 99)
        assert(type(c) == "boolean" and type(d) == "boolean",
            "filler positions 3 and 4 must be booleans")
        -- Input 3: no active proposal still publishes the filler tuple.
        assert(arity(GetLFGProposalEncounter(1)) == 4,
            "no proposal must publish 4 values on Forever: " ..
                arity(GetLFGProposalEncounter(1)))
        local p1, p2, p3, p4 = GetLFGProposalEncounter(1)
        assert(type(p3) == "boolean" and type(p4) == "boolean",
            "proposal filler positions 3 and 4 must be booleans")
        -- Valid numeric calls must not raise.
        local ok = pcall(GetLFGDungeonEncounterInfo, 1203, 1)
        assert(ok, "known dungeon call must not raise")
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_encounter_getters_reject_invalid_arguments() {
    let env = bare_env();
    env.exec(
        r#"
        local ok, err = pcall(GetLFGDungeonEncounterInfo)
        assert(not ok, "missing dungeon argument must raise the usage error")
        assert(type(err) == "string" and err:find("GetLFGDungeonEncounterInfo"),
            "usage error must name the getter, got: " .. tostring(err))
        local ok2, err2 = pcall(GetLFGDungeonEncounterInfo, "x", 1)
        assert(not ok2, "non-numeric dungeon argument must raise")
        assert(type(err2) == "string" and err2:find("GetLFGDungeonEncounterInfo"),
            "usage error must name the getter, got: " .. tostring(err2))
        local ok3, err3 = pcall(GetLFGProposalEncounter)
        assert(not ok3, "missing proposal argument must raise the usage error")
        assert(type(err3) == "string" and err3:find("GetLFGProposalEncounter"),
            "usage error must name the getter, got: " .. tostring(err3))
        local ok4, err4 = pcall(GetLFGProposalEncounter, "x")
        assert(not ok4, "non-numeric proposal argument must raise")
        assert(type(err4) == "string" and err4:find("GetLFGProposalEncounter"),
            "usage error must name the getter, got: " .. tostring(err4))
        "#,
    )
    .unwrap();
}

// ============================================================================
// Slice 2 — Currency tooltip account labels. VERIFIED (70688, R84 via
// R88h253): account-wide gate is Flags_0 bit 24 OR Flags_1 bit 3; the
// transfer label needs a positive transfer percentage. Retail already
// publishes both; Forever builds a title-only tooltip and publishes
// neither. Consumer: original GameTooltip:SetCurrencyToken hover.
// Forever inputs come from its own CurrencyTypes.csv rows (1792 has
// Flags_0=2097152 = bit 21 only; no row sets bit 24).
// ============================================================================

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn currency_label_lines(env: &WowLuaEnv, currency_id: i32) -> Vec<String> {
    let raw: String = env
        .eval(&format!(
            r#"
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetCurrencyByID({currency_id})
            local data = GameTooltip:GetPrimaryTooltipData()
            local parts = {{}}
            if data and data.lines then
                for _, line in ipairs(data.lines) do
                    parts[#parts + 1] = tostring(line.leftText or "")
                end
            end
            return table.concat(parts, "\n")
            "#
        ))
        .expect("currency tooltip read");
    raw.lines().map(str::to_owned).collect()
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn currency_tooltip_publishes_account_wide_label_from_flags() {
    let env = bare_env();
    env.exec(
        r#"
        A_Admin.SetCurrencyAccountWide(1166, true)
        A_Admin.SetCurrencyAccountWide(2003, true)
        "#,
    )
    .unwrap();
    let lines_a = currency_label_lines(&env, 1166);
    let lines_b = currency_label_lines(&env, 2003);
    let has_level = |lines: &[String]| {
        lines.iter().any(|line| {
            line.contains("ACCOUNT_LEVEL_CURRENCY")
                || line.contains("Account-wide")
                || line.contains("Account Wide")
        })
    };
    assert!(
        has_level(&lines_a),
        "1166 account-wide label missing: {:?}",
        lines_a
    );
    assert!(
        has_level(&lines_b),
        "2003 account-wide label missing: {:?}",
        lines_b
    );
    assert_ne!(
        lines_a, lines_b,
        "two currencies must not share one tooltip body"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn currency_tooltip_publishes_transfer_label_for_positive_percentage() {
    let env = bare_env();
    env.exec("A_Admin.SetCurrencyAccountWide(2003, false)")
        .unwrap();
    let lines = currency_label_lines(&env, 2003);
    let has_label = lines.iter().any(|line| {
        line.contains("ACCOUNT_TRANSFERRABLE_CURRENCY")
            || line.contains("Transferable")
            || line.contains("transferable")
    });
    assert!(
        has_label,
        "transferable label missing for positive percentage: {:?}",
        lines
    );
}

// ============================================================================
// Slice 3 — Mount lore slot. VERIFIED (70783 consumer): the detail pane
// binds result 2 of GetMountInfoExtraByID to Lore text and result 3 to
// Source text. No Mount catalog is committed, so lore stays empty; the
// preservation claim is the slot contract plus distinct source texts.
// Consumer: original MountJournal detail pane (Classic on Forever,
// Mainline on Retail).
// ============================================================================

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn mount_extra_lore_slot_stays_empty_without_catalog_text() {
    let env = bare_env();
    env.exec(
        r#"
        local function extra(mount_id)
            local _, lore, source = C_MountJournal.GetMountInfoExtraByID(mount_id)
            return lore, source
        end
        -- Input 1 / 2: two distinct seeded mounts keep distinct sources.
        local lore_a, source_a = extra(6)
        local lore_b, source_b = extra(91)
        assert(type(lore_a) == "string" and lore_a == "",
            "lore must stay empty without catalog text, got: " .. tostring(lore_a))
        assert(type(lore_b) == "string" and lore_b == "",
            "lore must stay empty without catalog text, got: " .. tostring(lore_b))
        assert(type(source_a) == "string" and source_a ~= "", "mount 6 source missing")
        assert(type(source_b) == "string" and source_b ~= "", "mount 91 source missing")
        assert(source_a ~= source_b, "seeded mounts must keep distinct sources")
        -- Unknown mount publishes nothing.
        assert(select('#', C_MountJournal.GetMountInfoExtraByID(999999001)) == 0,
            "unknown mount must publish zero values")
        "#,
    )
    .unwrap();
}
