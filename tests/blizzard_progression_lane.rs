//! Progression UI lane analysis: Blizzard_TalentUI, Blizzard_SharedTalentUI,
//! Blizzard_AzeriteUI, Blizzard_AzeriteEssenceUI, Blizzard_AzeriteRespecUI,
//! Blizzard_Soulbinds, Blizzard_LandingSoulbinds.
//!
//! This file is a LANE audit — separate from the per-addon loadability suites
//! (`blizzard_talent_ui_loads.rs`, `blizzard_shared_talent_ui_loads.rs`,
//! `blizzard_azerite_respec_ui_global_strings.rs`, `blizzard_soulbinds_loads.rs`,
//! `blizzard_landing_soulbinds_loads.rs`). The PLAN.md task explicitly asks to
//! "split out per-addon test plans only after identifying which screens require
//! smoke vs startup coverage" — this file produces that classification and pins
//! it as a runnable contract.
//!
//! COVERAGE CLASSIFICATION (per addon):
//!     - STARTUP coverage: addon is non-LoD and appears in the eager Game sweep.
//!       It loads on every Game session and its body must be clean at sim init.
//!       → Only Blizzard_SharedTalentUI fits this profile.
//!
//!     - SMOKE coverage: addon is `## LoadOnDemand: 1`, never appears in the
//!       eager sweep, and only loads when triggered (UIParentLoadAddOn /
//!       C_AddOns.LoadAddOn / show-panel verbs). Test by manually invoking
//!       load_addon and asserting clean parse + global publication.
//!       → Blizzard_AzeriteUI, Blizzard_AzeriteEssenceUI, Blizzard_AzeriteRespecUI,
//!         Blizzard_Soulbinds, Blizzard_LandingSoulbinds fit this profile.
//!
//!     - NEITHER: addon ships a TOC variant the simulator cannot resolve. Direct
//!       parse of the source bytes is the only available probe; eager + LOD
//!       paths both fail at find_toc_file.
//!       → Blizzard_TalentUI fits this profile (Mists-only TOC; the variant
//!         resolver explicitly excludes `_Mists.toc` filenames).

use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

const LANE_ADDONS: &[&str] = &[
    "Blizzard_SharedTalentUI",
    "Blizzard_TalentUI",
    "Blizzard_AzeriteUI",
    "Blizzard_AzeriteEssenceUI",
    "Blizzard_AzeriteRespecUI",
    "Blizzard_Soulbinds",
    "Blizzard_LandingSoulbinds",
];

// The Classic clients ship only `Blizzard_TalentUI` and, after Wrath, `Blizzard_SharedTalentUI` of this
// lane: the tests that need the others are not built there.
const STARTUP_LANE_ADDONS: &[&str] = &["Blizzard_SharedTalentUI"];

const SMOKE_LANE_ADDONS: &[&str] = &[
    "Blizzard_AzeriteUI",
    "Blizzard_AzeriteEssenceUI",
    "Blizzard_AzeriteRespecUI",
    "Blizzard_Soulbinds",
    "Blizzard_LandingSoulbinds",
];

fn parse_lane_toc(name: &str) -> TocFile {
    let dir = blizzard_ui_dir().join(name);
    let toc = find_toc_file(&dir).unwrap_or_else(|| {
        panic!("`{name}` TOC must resolve via find_toc_file (use parse_unresolvable_toc instead for Mists-only addons)");
    });
    TocFile::from_file(&toc).unwrap_or_else(|err| panic!("`{name}` TOC parses: {err}"))
}

fn parse_unresolvable_toc(name: &str, explicit_filename: &str) -> TocFile {
    let path = blizzard_ui_dir().join(name).join(explicit_filename);
    TocFile::from_file(&path)
        .unwrap_or_else(|err| panic!("`{name}/{explicit_filename}` parses: {err}"))
}

fn fresh_lane_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv constructs");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }
    wow_ui_sim::xml::register_intrinsic_templates();
    env
}

#[cfg(modern_retail_api)]
#[test]
fn each_lane_addon_directory_exists_on_disk() {
    if toc_layout::unified_toc_tree() {
        assert!(!blizzard_ui_dir().join("Blizzard_TalentUI").exists());
    }
    for name in LANE_ADDONS {
        if toc_layout::unified_toc_tree() && *name == "Blizzard_TalentUI" {
            // The pinned PTR/Forever manifests contain no TalentUI entries.
            continue;
        }
        let dir = blizzard_ui_dir().join(name);
        if toc_layout::unified_toc_tree() && *name == "Blizzard_TalentUI" {
            assert!(
                !dir.exists(),
                "PTR/Forever pinned caches omit Blizzard_TalentUI; their active talent UI is \
                 represented by Blizzard_SharedTalentUI/Blizzard_SharedTalentUI.toc:3-42 \
                 and Blizzard_PlayerSpells"
            );
            continue;
        }
        assert!(
            dir.is_dir(),
            "Lane addon `{name}` directory must exist at \
             `Interface/BlizzardUI/{name}/`. The progression UI lane covers per-character \
             power systems (talents / azerite / soulbinds); missing any directory means the \
             corresponding gameplay system has no UI surface available for SMOKE-load tests"
        );
    }
}

#[cfg(modern_retail_api)]
#[test]
fn shared_talent_ui_is_the_only_eager_load_in_the_lane() {
    let shared = parse_lane_toc("Blizzard_SharedTalentUI");
    assert!(
        !shared.is_load_on_demand(),
        "Blizzard_SharedTalentUI carries `## LoadOnDemand: 0` (eager). It is the SHARED utility \
         layer for talent-tree UIs (button templates, edge templates, anim mixins) and must be \
         live before any consumer addon (TalentUI, ClassTalentUI, PlayerSpells) instantiates a \
         talent button. The shared layer publishes virtual templates like \
         SharedTalentButtonTemplate that consumers inherit via XML, so it cannot be lazy-loaded"
    );

    for smoke in SMOKE_LANE_ADDONS {
        let toc = parse_lane_toc(smoke);
        assert!(
            toc.is_load_on_demand(),
            "Lane SMOKE addon `{smoke}` MUST carry `## LoadOnDemand: 1` — the progression UI \
             surfaces are panel-style modals (AzeriteEmpoweredItemUI / AzeriteEssenceUI / \
             AzeriteRespecFrame / SoulbindViewer / LandingPageSoulbindPanelTemplate) that only \
             open in response to a player action. Eager-loading them on every session would \
             waste startup time"
        );
    }
}

#[test]
fn talent_ui_ships_only_a_mists_toc_variant_unresolvable_by_find_toc_file() {
    let talent_ui_dir = blizzard_ui_dir().join("Blizzard_TalentUI");

    if toc_layout::unified_toc_tree() {
        assert!(
            !talent_ui_dir.exists(),
            "Pinned PTR/Forever manifest must not ship the classic-only Blizzard_TalentUI"
        );
        return;
    }

    let resolved = find_toc_file(&talent_ui_dir);
    let expected: Option<&str> = if toc_layout::mists() {
        Some("Blizzard_TalentUI_Mists.toc")
    } else if toc_layout::wrath() {
        Some("Blizzard_TalentUI.toc")
    } else if toc_layout::classic_cache() {
        Some("Blizzard_TalentUI_Vanilla.toc")
    } else {
        None
    };
    assert_eq!(
        resolved
            .as_deref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str()),
        expected,
        "the Retail cache ships only `_Mists.toc`, which its suffix list never probes; each \
         classic profile resolves its own flavor TOC. Got: {resolved:?}"
    );

    if toc_layout::wrath() {
        let bare = talent_ui_dir.join("Blizzard_TalentUI.toc");
        assert!(
            bare.exists(),
            "the Wrath cache ships the bare Blizzard_TalentUI.toc"
        );
        let toc = TocFile::from_file(&bare).expect("Wrath Blizzard_TalentUI TOC parses");
        assert!(toc.is_load_on_demand());
        assert!(toc.dependencies().is_empty());
        return;
    }

    let mists_toc = talent_ui_dir.join("Blizzard_TalentUI_Mists.toc");
    assert!(
        mists_toc.exists(),
        "Mists-flavor TOC must exist on disk for direct-parse tests, even though the variant \
         resolver skips it on Mainline runs"
    );

    let toc = parse_unresolvable_toc("Blizzard_TalentUI", "Blizzard_TalentUI_Mists.toc");
    assert!(
        toc.is_load_on_demand(),
        "TalentUI's Mists TOC carries `## LoadOnDemand: 1` — even if a future Mists-aware \
         variant resolver lit this addon up, it would only load when the player opens the \
         legacy talent panel"
    );
    assert_eq!(
        toc.dependencies(),
        vec!["Blizzard_HelpPlate".to_string()],
        "TalentUI Mists TOC depends only on Blizzard_HelpPlate — the contextual-tutorial \
         tooltips that float beside the talent grid"
    );
}

#[cfg(modern_retail_api)]
#[test]
fn lane_dep_edges_classify_each_addons_load_floor() {
    let shared = parse_lane_toc("Blizzard_SharedTalentUI");
    let azerite_main = parse_lane_toc("Blizzard_AzeriteUI");
    let azerite_essence = parse_lane_toc("Blizzard_AzeriteEssenceUI");
    let azerite_respec = parse_lane_toc("Blizzard_AzeriteRespecUI");
    let soulbinds = parse_lane_toc("Blizzard_Soulbinds");
    let landing_soulbinds = parse_lane_toc("Blizzard_LandingSoulbinds");

    let expected_shared_deps: &[&str] = if cfg!(feature = "client-ptr") {
        // PTR SharedTalentUI.toc:3 requires SpellTypeIconOverlay; Forever
        // SharedTalentUI.toc:3 lists only SpellSearch, as does Retail.
        &["Blizzard_SpellSearch", "Blizzard_SpellTypeIconOverlay"]
    } else {
        &["Blizzard_SpellSearch"]
    };
    assert_eq!(
        shared.dependencies(),
        expected_shared_deps
            .iter()
            .map(|dependency| dependency.to_string())
            .collect::<Vec<_>>(),
        "SharedTalentUI dependencies must match the active pinned TOC. Only PTR \
         SharedTalentUI.toc:3 adds Blizzard_SpellTypeIconOverlay to the Retail dependency. \
         Got: {:?}",
        shared.dependencies()
    );

    assert_eq!(
        azerite_main.dependencies(),
        vec!["Blizzard_TransformTree".to_string()],
        "AzeriteUI depends on Blizzard_TransformTree — the empowered-item visualization uses \
         transform-tree primitives to position the concentric power rings. The dep is unique \
         in this lane (no other progression addon needs TransformTree)"
    );

    assert_eq!(
        azerite_essence.dependencies(),
        vec!["Blizzard_Colors".to_string()],
        "AzeriteEssenceUI depends on Blizzard_Colors — the major/minor essence slots use \
         themed border colors per essence rank. Note that this is the ONE dep declared even \
         though the addon also visually depends on PortraitFrameTemplate (from FrameXMLBase \
         via UIPanelTemplates); the missing edge is implicit because PortraitFrameTemplate \
         is published by an eager addon"
    );

    assert!(
        azerite_respec.dependencies().is_empty(),
        "AzeriteRespecUI declares NO dependencies — the only progression-lane addon with an \
         empty dep list. The respec dialog is structurally a thin wrapper over \
         EtherealFrameTemplate (from FrameXMLBase) and StaticPopup confirmation; both come \
         from eager addons. Got: {:?}",
        azerite_respec.dependencies()
    );

    assert_eq!(
        soulbinds.dependencies(),
        vec![
            "Blizzard_Colors".to_string(),
            "Blizzard_GameMenuEsc".to_string(),
        ],
        "Retail 12.1.0.69497 Soulbinds depends on Blizzard_Colors and Blizzard_GameMenuEsc"
    );

    assert!(
        landing_soulbinds.dependencies().is_empty(),
        "LandingSoulbinds declares NO dependencies — minimal panel for the covenant landing \
         page. All template inheritance points (ResizeLayoutFrame) come from eager foundation \
         lane addons. Got: {:?}",
        landing_soulbinds.dependencies()
    );
}

#[test]
fn smoke_lane_addons_do_not_appear_in_eager_game_discovery() {
    let ui = blizzard_ui_dir();
    let names: Vec<String> = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game)
        .into_iter()
        .map(|(n, _)| n)
        .collect();

    for smoke in SMOKE_LANE_ADDONS {
        assert!(
            !names.contains(&smoke.to_string()),
            "Lane SMOKE addon `{smoke}` MUST NOT appear in eager Game discovery — \
             `## LoadOnDemand: 1` excludes it from the eager sweep at \
             `discover_blizzard_addons_for_screen`. The LOD pool entry only joins the active \
             load list if a non-LOD addon explicitly depends on it (see \
             `pull_required_lod_addons`); none of the eager addons depend on these progression \
             panels at file scope, so they remain unloaded until UIParentLoadAddOn or \
             C_AddOns.LoadAddOn triggers them. If this regresses, eager startup time inflates \
             with panel-shaped XML that won't be needed for most sessions"
        );
    }

    assert!(
        !names.contains(&"Blizzard_TalentUI".to_string()),
        "Blizzard_TalentUI MUST NOT appear in eager Game discovery — its Mists-only TOC is \
         invisible to find_toc_file (see talent_ui_ships_only_a_mists_toc_variant_unresolvable_by_find_toc_file)"
    );
}

/// Wrath ships no `Blizzard_SharedTalentUI`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn shared_talent_ui_appears_in_eager_game_discovery_as_the_lane_startup_anchor() {
    let ui = blizzard_ui_dir();
    let names: Vec<String> = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game)
        .into_iter()
        .map(|(n, _)| n)
        .collect();

    for startup in STARTUP_LANE_ADDONS {
        assert!(
            names.contains(&startup.to_string()),
            "Lane STARTUP addon `{startup}` MUST appear in eager Game discovery — it carries \
             `## LoadOnDemand: 0` (or no LoadOnDemand directive at all, which means eager). \
             The shared talent-button / edge / anim layer is the load-floor for every \
             talent-tree-shaped consumer addon (TalentUI, ClassTalentUI from Blizzard_PlayerSpells, \
             hero-talent overlays). If this regresses, every consumer panel fails its \
             template-inherit lookup at parse time"
        );
    }
}

#[test]
fn lane_addons_do_not_load_on_glue_screens() {
    let ui = blizzard_ui_dir();
    let glue_screens = [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ];

    for screen in glue_screens {
        let names: Vec<String> = discover_blizzard_addons_for_screen(&ui, screen)
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        for lane_addon in LANE_ADDONS {
            assert!(
                !names.contains(&lane_addon.to_string()),
                "Progression lane addon `{lane_addon}` MUST NOT appear in {screen:?} eager \
                 discovery. None of the lane TOCs declare `## AllowLoad: Both` or \
                 `## AllowLoad: Glue` — the implicit default is Game-only. Per-character \
                 power systems are meaningful only after the player has selected a character"
            );
        }
    }
}

prefork_full_ui_case! {
fn shared_talent_ui_is_loaded_after_eager_sweep_for_full_game_ui(env: &WowLuaEnv) {

    for startup in STARTUP_LANE_ADDONS {
        let loaded: bool = env
            .eval(&format!("return C_AddOns.IsAddOnLoaded('{startup}')"))
            .unwrap_or_else(|err| panic!("IsAddOnLoaded({startup}) probe failed: {err}"));
        assert!(
            loaded,
            "C_AddOns.IsAddOnLoaded('{startup}') must return true after the eager Game sweep. \
             SharedTalentUI provides the talent-button utility globals (TalentButtonUtil / \
             TalentButtonAnimUtil / SharedTalentButtonTemplate) that consumer talent UIs \
             reference at file-scope template-inherit time — must be live before any LOD \
             talent panel triggers"
        );
    }
}
}

prefork_full_ui_case! {
fn smoke_lane_addons_remain_unloaded_after_eager_sweep_until_explicitly_triggered(env: &WowLuaEnv) {

    for smoke in SMOKE_LANE_ADDONS {
        let loaded: bool = env
            .eval(&format!("return C_AddOns.IsAddOnLoaded('{smoke}') == true"))
            .unwrap_or_else(|err| panic!("IsAddOnLoaded({smoke}) probe failed: {err}"));
        assert!(
            !loaded,
            "Lane SMOKE addon `{smoke}` MUST remain unloaded after the eager Game sweep. The \
             classification contract states: SMOKE addons load only when explicitly triggered \
             (UIParentLoadAddOn / C_AddOns.LoadAddOn / panel-show verbs). If this regresses, \
             the eager sweep is mis-pulling LOD addons — likely via a transitive dep edge \
             from a non-LOD addon, which would cascade into longer startup times"
        );
    }
}
}

prefork_full_ui_case! {
fn shared_talent_ui_publishes_talent_button_utility_globals_after_full_load(env: &WowLuaEnv) {

    let utility_globals = [
        ("TalentButtonUtil", "table"),
        ("TalentButtonAnimUtil", "table"),
    ];
    for (global, expected_kind) in utility_globals {
        let actual: String = env
            .eval(&format!("return type({global})"))
            .unwrap_or_else(|err| panic!("type({global}) probe failed: {err}"));
        assert_eq!(
            actual, expected_kind,
            "SharedTalentUI utility global `{global}` must publish as `{expected_kind}` after \
             the eager Game sweep. These are the consumer-facing surfaces that downstream \
             talent UIs inherit from at file scope. If this regresses, every consumer panel's \
             `OnLoad` path crashes on a nil reference. Source: \
             Interface/BlizzardUI/Blizzard_SharedTalentUI/Blizzard_SharedTalentUtil.lua \
             (TalentButtonUtil) and Blizzard_TalentButtonAnimUtil.lua (TalentButtonAnimUtil)"
        );
    }
}
}

prefork_full_ui_case! {
fn lane_emits_no_addon_specific_lua_errors_during_full_load(env: &WowLuaEnv) {

    let load_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| LANE_ADDONS.iter().any(|name| message.contains(name)))
        .cloned()
        .collect();

    assert!(
        load_errors.is_empty(),
        "Progression lane MUST load without lane-specific Lua errors during eager Game sweep. \
         Only SharedTalentUI is eagerly loaded; the SMOKE addons are LOD and don't run at \
         this point. Any error here indicates SharedTalentUI's body broke. Got:\n  {}",
        load_errors.join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn smoke_lane_addons_can_be_loaded_on_demand_after_eager_sweep_completes(env: &WowLuaEnv) {

    for smoke in SMOKE_LANE_ADDONS {
        let toc_path = blizzard_ui_dir().join(smoke);
        let toc = find_toc_file(&toc_path).unwrap_or_else(|| {
            panic!("`{smoke}` TOC must resolve via find_toc_file before LOD-trigger probe");
        });
        let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc);
        assert!(
            result.is_ok(),
            "SMOKE addon `{smoke}` must load cleanly when triggered after the eager Game \
             sweep. The eager sweep brings in every dep this addon needs (Colors / \
             TransformTree / FrameXMLBase / etc.); the LOD load itself is just an XML+Lua \
             body sweep with no fresh dep resolution. If this fails, the SMOKE coverage \
             classification is wrong — the addon would need a different harness shape than \
             plain load_addon. Got: {result:?}"
        );

        let loaded: bool = env
            .eval(&format!("return C_AddOns.IsAddOnLoaded('{smoke}')"))
            .unwrap_or_else(|err| panic!("post-LOD IsAddOnLoaded({smoke}) probe failed: {err}"));
        assert!(
            loaded,
            "After explicit load_addon, IsAddOnLoaded('{smoke}') must flip to true. The \
             loader updates the AddonInfo.loaded flag at end-of-load_addon"
        );
    }
}
}

#[test]
fn lane_required_harness_shape_helpers_exist() {
    assert!(
        blizzard_ui_dir().is_dir(),
        "Harness invariant: blizzard_ui_dir() (Interface/BlizzardUI) must resolve. Every lane \
         test sets `state.addon_base_paths = vec![blizzard_ui_dir()]`"
    );

    let env = fresh_lane_env();
    let kind: String = env
        .eval("return type(_G)")
        .expect("fresh env must expose _G");
    assert_eq!(
        kind, "table",
        "Harness invariant: a fresh WowLuaEnv must expose `_G` even before any addon loads. \
         Per-addon SMOKE tests for the progression lane should use the same 7-step harness \
         documented in `tests/blizzard_core_frame_lane.rs`: \
         (1) WowLuaEnv::new() (pre-creates UIParent/WorldFrame/panel-attrs); \
         (2) set_screen_size(1024, 768) + set_screen_mode(ScreenKind::Game); \
         (3) state.addon_base_paths = vec![blizzard_ui_dir()]; \
         (4) register_intrinsic_templates(); \
         (5) discover_blizzard_addons_for_screen(&ui, ScreenKind::Game) + per-result load_addon \
             (eager sweep — brings in SharedTalentUI for STARTUP coverage); \
         (6) apply_post_load_workarounds(); \
         (7) fire_startup_events_for_screen(&env, ScreenKind::Game). \
         For SMOKE coverage, append step (8): manually call load_addon with the LOD TOC path"
    );
}

#[cfg(feature = "client-retail")]
fn trait_consumer_env() -> WowLuaEnv {
    let env = fresh_lane_env();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn original_trait_config_consumers_use_supplied_observations() {
    crate::common::with_timeout(120, || {
        let env = trait_consumer_env();
        env.exec(r#"
            A_Admin.SetTraitOperations([[{"configs":{"201":{"treeId":672,"editError":"","widgetSetId":19},"202":{"treeId":672,"editError":"Not permitted","widgetSetId":72}},"readyForCommit":true}]])
            local frame = CreateFromMixins(TalentFrameBaseMixin, AutoCommitTraitFrameMixin)
            frame.configurationInfo = {ID=201}
            local currency = CreateFromMixins(TalentFrameCurrencyDisplayMixin)
            currency.talentFrame = frame
            assert(frame:IsLocked() == false)
            assert(frame:CheckAndReportCommitOperation())
            currency:UpdateWidgetSet()
            assert(currency.uiWidgetSetID == 19)
            frame.configurationInfo.ID = 202
            local locked, reason = frame:IsLocked()
            assert(locked and reason == "Not permitted")
            currency:UpdateWidgetSet()
            assert(currency.uiWidgetSetID == 72)
            A_Admin.SetTraitOperations([[{"readyForCommit":false}]])
            assert(not frame:CheckAndReportCommitOperation())
        "#).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_trait_tooltip_displays_supplied_item_increases() {
    crate::common::with_timeout(120, || {
        let env = trait_consumer_env();
        env.exec(r#"
            A_Admin.SetTraitOperations([[{"increases":[{"nodeId":5,"entryId":6,"itemNameIncreasing":"Amber Token","itemQualityIncreasing":2,"numPointsIncreased":1},{"nodeId":7,"entryId":8,"itemNameIncreasing":"Azure Token","itemQualityIncreasing":3,"numPointsIncreased":2}]}]])
            local button = CreateFromMixins(TalentButtonSpendMixin)
            button.nodeInfo = {currentRank=3,maxRanks=3,flags=0,ranksIncreased=1}
            button.GetSpellID = function() return nil end
            button.GetNodeID = function(self) return self.node end
            button.GetEntryID = function(self) return self.entry end
            for _, input in ipairs({{5,6,"Amber Token",1},{7,8,"Azure Token",2}}) do
                button.node, button.entry = input[1], input[2]
                local tooltip = {lines={}, AddLine=function(self,text) table.insert(self.lines,text) end}
                button:AddTooltipInfo(tooltip)
                assert(#tooltip.lines == 2)
                assert(tooltip.lines[2]:find(input[3],1,true))
                assert(tooltip.lines[2]:find(tostring(input[4]),1,true))
            end
        "#).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_class_talent_inspect_copy_uses_supplied_string() {
    crate::common::with_timeout(120, || {
        let env = trait_consumer_env();
        env.exec(r#"assert(C_AddOns.LoadAddOn("Blizzard_PlayerSpells"))
            A_Admin.SetTraitOperations([[{"inspectStrings":{"target":"TalentsTarget42","party1":"TalentsParty29"}}]])
            TraitCopyFixture = CreateFromMixins(ClassTalentsFrameMixin)
            TraitCopyFixture.GetInspectUnit = function(self) return self.unit end
        "#).unwrap();
        for (unit, expected) in [("target", "TalentsTarget42"), ("party1", "TalentsParty29")] {
            env.exec(&format!(
                "TraitCopyFixture.unit = {unit:?}; TraitCopyFixture:CopyInspectLoadout()"
            ))
            .unwrap();
            assert_eq!(
                env.state().borrow().clipboard.last_text.as_deref(),
                Some(expected)
            );
        }
    });
}

#[cfg(feature = "client-retail")]
const TRAIT_PATH_FIXTURE: &str = r#"
    assert(C_AddOns.LoadAddOn("Blizzard_RemixArtifactUI"))
    local cfg = C_ClassTalents.GetActiveConfigID()
    local tree = C_Traits.GetConfigInfo(cfg).treeIDs[1]
    local nodes = {}
    for _, node in ipairs(C_Traits.GetTreeNodes(tree)) do
        local info = C_Traits.GetNodeInfo(cfg,node)
        if #info.entryIDs == 1 and info.ranksPurchased == 0 and info.canPurchaseRank then
            table.insert(nodes,node)
        end
        if #nodes == 2 then break end
    end
    assert(#nodes == 2)
    local a,b = nodes[1],nodes[2]
    local info = C_Traits.GetNodeInfo(cfg,b)
    local entry = info.entryIDs[1]
    A_Admin.SetTraitOperations(string.format([[{"readyForCommit":true,"configs":{"%d":{"treeId":%d,"editError":"","purchasePaths":{"%d":[%d],"%d":[%d]},"refundPaths":{"%d":[%d,%d],"%d":[%d]}}}}]],cfg,tree,a,a,b,b,b,a,b,a,a))
    local frame = CreateFromMixins(TalentFrameBaseMixin, RemixArtifactFrameMixin)
    frame.configurationInfo = {ID=cfg}
    frame.CommitConfigControls = {UpdateConfigButtonsState=function() end}
    frame.PlaySelectSoundForNode = function() end
    frame.ShowPurchaseVisuals = function() end
    frame.PlayDeselectSoundForNode = function() end
    frame.MarkTreeDirty = function() end
    local function rank(node) return C_Traits.GetNodeInfo(cfg,node).ranksPurchased end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_remix_trait_paths_and_refund_history_change_ranks() {
    crate::common::with_timeout(120, || {
        let env = trait_consumer_env();
        env.exec(&format!(
            "{TRAIT_PATH_FIXTURE}{}",
            r#"
            assert(frame:TryPurchaseToNode(a) and rank(a) == 1 and rank(b) == 0)
            assert(frame:TryPurchaseToNode(b) and rank(a) == 1 and rank(b) == 1)
            assert(frame:TryRefundToNode(b,entry) and rank(a) == 0 and rank(b) == 0)
            assert(frame:CascadeRepurchaseRanks(b) and rank(a) == 1 and rank(b) == 1)
            assert(frame:TryRefundToNode(a,C_Traits.GetNodeInfo(cfg,a).entryIDs[1]))
            assert(rank(a) == 0 and rank(b) == 1)
            assert(frame:CascadeRepurchaseRanks(a) and rank(a) == 1 and rank(b) == 1)
            assert(frame:RefundAllRanks(a) and rank(a) == 0 and rank(b) == 1)
            assert(frame:RefundAllRanks(b) and rank(a) == 0 and rank(b) == 0)
            C_Traits.ClearCascadeRepurchaseHistory(cfg)
            assert(not frame:CascadeRepurchaseRanks(b) and rank(b) == 0)
        "#
        ))
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_remix_reset_callback_refunds_supplied_tree() {
    crate::common::with_timeout(120, || {
        let env = trait_consumer_env();
        env.exec(&format!(
            "{TRAIT_PATH_FIXTURE}{}",
            r#"
            local real = RemixArtifactFrame
            real.configurationInfo = {ID=cfg}
            real.talentTreeID = tree
            for _, node in ipairs({a,b}) do
                assert(frame:TryPurchaseToNode(node))
                assert(rank(node) == 1)
                real.CommitConfigControls.resetPopupData.callback()
                assert(rank(node) == 0)
            end
        "#
        ))
        .unwrap();
    });
}
