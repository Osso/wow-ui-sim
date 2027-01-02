#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

fn delves_companion_configuration_toc() -> PathBuf {
    blizzard_ui_dir()
        .join("Blizzard_DelvesCompanionConfiguration/Blizzard_DelvesCompanionConfiguration.toc")
}

#[test]
fn blizzard_delves_companion_configuration_toc_declares_three_deps_standard_only() {
    let toc = TocFile::from_file(&delves_companion_configuration_toc())
        .expect("Blizzard_DelvesCompanionConfiguration TOC should parse");
    assert!(
        !toc.is_load_on_demand(),
        "Blizzard_DelvesCompanionConfiguration is non-LOD — the companion configuration + \
         ability list panels auto-load on Game-screen bring-up so the GENERIC_TRAIT_FRAME_* \
         and DELVES_GREAT_VAULT_FRAME_* / TRAIT_TREE_CHANGED listeners are wired before the \
         Brann Bronzebeard Delves NPC interaction occurs"
    );
    assert!(
        !toc.is_secure_env(),
        "Blizzard_DelvesCompanionConfiguration does not declare UseSecureEnvironment"
    );

    let deps = toc.dependencies();
    for required in [
        "Blizzard_SharedTalentUI",
        "Blizzard_PagedContent",
        "Blizzard_Colors",
    ] {
        assert!(
            deps.contains(&required.to_string()),
            "Blizzard_DelvesCompanionConfiguration should declare `## Dependencies: \
             Blizzard_SharedTalentUI, Blizzard_PagedContent, Blizzard_Colors` (the \
             configuration frame inherits TalentFrameBaseTemplate and uses the TalentDisplayMixin \
             from SharedTalentUI for the ability tree, the PagedContent ScrollBox templates for \
             the ability-list pagination, and the Blizzard_Colors palette for the role-icon \
             tinting). Missing: {required}, got {deps:?}"
        );
    }

    let toc_text = std::fs::read_to_string(delves_companion_configuration_toc())
        .expect("Blizzard_DelvesCompanionConfiguration TOC should read");
    assert!(
        toc_text.contains("## AllowLoadGameType: standard"),
        "Blizzard_DelvesCompanionConfiguration declares `## AllowLoadGameType: standard` (the \
         Brann companion + Delves system is mainline-retail-only — Classic flavors don't ship \
         this UI)"
    );
}

#[test]
fn blizzard_delves_companion_configuration_appears_in_game_discovery() {
    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    let in_game = addons
        .iter()
        .any(|(name, _)| name == "Blizzard_DelvesCompanionConfiguration");
    assert!(
        in_game,
        "Blizzard_DelvesCompanionConfiguration (non-LOD with `## AllowLoadGameType: standard` + \
         3 non-LOD deps) should appear in Game-screen auto-discovery so DelvesCompanionConfigurationFrame \
         is registered with UIParent before the player opens the Brann Bronzebeard companion \
         configuration via the Delves UI"
    );
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_loads_without_errors(env: &WowLuaEnv) {

    let addon_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| {
            message.contains("DelvesCompanionConfiguration")
                || message.contains("DelvesCompanionAbilityList")
                || message.contains("CompanionConfigSlot")
                || message.contains("CompanionPortrait")
                || message.contains("CompanionExperienceRing")
                || message.contains("CompanionLevel")
                || message.contains("CompanionInfo")
        })
        .cloned()
        .collect();
    assert!(
        addon_errors.is_empty(),
        "Blizzard_DelvesCompanionConfiguration emitted Lua errors during load:\n  {}",
        addon_errors.join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_toplevel_frames_are_created(env: &WowLuaEnv) {

    let frames_present: bool = env
        .eval(
            "return type(DelvesCompanionConfigurationFrame) == 'table' \
                and DelvesCompanionConfigurationFrame:GetParent() == UIParent \
                and DelvesCompanionConfigurationFrame:IsShown() == false \
                and type(DelvesCompanionAbilityListFrame) == 'table' \
                and DelvesCompanionAbilityListFrame:GetParent() == UIParent \
                and DelvesCompanionAbilityListFrame:IsShown() == false",
        )
        .expect("Delves Companion toplevel frame query should succeed");
    assert!(
        frames_present,
        "Blizzard_DelvesCompanionConfiguration.xml line 199 should create the toplevel \
         `DelvesCompanionConfigurationFrame` (parent=UIParent, toplevel=true, hidden=true, \
         inherits=InsetFrameTemplate, mixin=DelvesCompanionConfigurationFrameMixin) — the main \
         Brann customization panel — and Blizzard_DelvesCompanionAbilityList.xml line 47 should \
         create `DelvesCompanionAbilityListFrame` (parent=UIParent, toplevel=true, hidden=true, \
         inherits=PortraitFrameTemplate + TalentFrameBaseTemplate, mixin=\
         DelvesCompanionAbilityListFrameMixin) — the ability-tree panel that shows when the \
         player clicks `View Abilities`"
    );
}
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_main_mixin_is_published(env: &WowLuaEnv) {

    let mixin_present: bool = env
        .eval(
            "return type(DelvesCompanionConfigurationFrameMixin) == 'table' \
                and type(DelvesCompanionConfigurationFrameMixin.OnLoad) == 'function' \
                and type(DelvesCompanionConfigurationFrameMixin.OnShow) == 'function' \
                and type(DelvesCompanionConfigurationFrameMixin.OnHide) == 'function' \
                and type(DelvesCompanionConfigurationFrameMixin.OnEvent) == 'function' \
                and type(DelvesCompanionConfigurationFrameMixin.Refresh) == 'function' \
                and type(DelvesCompanionConfigurationFrameMixin.TryShowSeasonHelptip) == 'function'",
        )
        .expect("DelvesCompanionConfigurationFrameMixin query should succeed");
    assert!(
        mixin_present,
        "Blizzard_DelvesCompanionConfiguration.lua line 81 should publish \
         DelvesCompanionConfigurationFrameMixin with 7 lifecycle/refresh methods: OnLoad / \
         OnShow (registers GENERIC_TRAIT_FRAME_* / DELVES_GREAT_VAULT_FRAME_OPEN / \
         TRAIT_TREE_CHANGED) / OnHide / OnEvent / Refresh (drives the per-slot widget \
         reconfiguration) / TryShowSeasonHelptip (gates the LE_FRAME_TUTORIAL_DELVES_COMPANION \
         HelpTip)"
    );
}
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_companion_widget_mixins_are_published(env: &WowLuaEnv) {

    let mixins_present: bool = env
        .eval(
            "return type(CompanionPortraitFrameMixin) == 'table' \
                and type(CompanionPortraitFrameMixin.Refresh) == 'function' \
                and type(CompanionPortraitFrameMixin.OnEnter) == 'function' \
                and type(CompanionPortraitFrameMixin.OnLeave) == 'function' \
                and type(CompanionExperienceRingFrameMixin) == 'table' \
                and type(CompanionExperienceRingFrameMixin.Refresh) == 'function' \
                and type(CompanionLevelFrameMixin) == 'table' \
                and type(CompanionLevelFrameMixin.Refresh) == 'function' \
                and type(CompanionInfoFrameMixin) == 'table' \
                and type(CompanionInfoFrameMixin.Refresh) == 'function'",
        )
        .expect("Companion widget mixin query should succeed");
    assert!(
        mixins_present,
        "Blizzard_DelvesCompanionConfiguration.lua should publish 4 widget mixins for the \
         Brann portrait composition: CompanionPortraitFrameMixin (line 188 — Refresh / OnEnter \
         / OnLeave with GameTooltip), CompanionExperienceRingFrameMixin (line 205 — Refresh \
         pulling C_DelvesUI experience), CompanionLevelFrameMixin (line 216 — Refresh stamping \
         the level number text), CompanionInfoFrameMixin (line 225 — Refresh aggregating the \
         portrait + ring + level + role icon)"
    );
}
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_slot_mixin_is_published(env: &WowLuaEnv) {

    let mixin_present: bool = env
        .eval(
            "return type(CompanionConfigSlotTemplateMixin) == 'table' \
                and type(CompanionConfigSlotTemplateMixin.OnLoad) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.OnEvent) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.OnShow) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.OnHide) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.OnEnter) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.OnLeave) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.OnMouseDown) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.SetSeenCurios) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.HasActiveEntry) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.HasSelectionAndInfo) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.CheckToggleAllowed) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.Refresh) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.PopulateOptionsList) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.GetSlotLabelText) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.GetSelectionNodeID) == 'function' \
                and type(CompanionConfigSlotTemplateMixin.BuildSelectionNodeOptions) == 'function' \
                and type(CompanionConfigSlotOptionsListMixin) == 'table' \
                and type(CompanionConfigSlotOptionsListMixin.OnShow) == 'function' \
                and type(CompanionConfigSlotOptionsListMixin.OnHide) == 'function' \
                and type(CompanionConfigListButtonMixin) == 'table' \
                and type(CompanionConfigListButtonMixin.OnClick) == 'function' \
                and type(CompanionConfigListButtonMixin.OnEnter) == 'function' \
                and type(CompanionConfigShowAbilitiesButtonMixin) == 'table'",
        )
        .expect("CompanionConfigSlot mixin query should succeed");
    assert!(
        mixin_present,
        "Blizzard_DelvesCompanionConfiguration.lua line 248 should publish \
         CompanionConfigSlotTemplateMixin with 16 methods (OnLoad / OnEvent / OnShow / OnHide \
         lifecycle, OnEnter / OnLeave / OnMouseDown input, SetSeenCurios for the new-curio \
         indicator, HasActiveEntry / HasSelectionAndInfo / CheckToggleAllowed for state \
         queries, Refresh + PopulateOptionsList + GetSlotLabelText + GetSelectionNodeID + \
         BuildSelectionNodeOptions for the SharedTalentUI tree integration) — backed by the \
         CompanionConfigSlotOptionsListMixin (lines 634-651, OnShow/OnHide), \
         CompanionConfigListButtonMixin (lines 651-735, OnClick/OnEnter for the dropdown rows), \
         and CompanionConfigShowAbilitiesButtonMixin (line 736 — the `View Abilities` button \
         that opens DelvesCompanionAbilityListFrame)"
    );
}
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_ability_list_mixins_are_published(env: &WowLuaEnv) {

    let mixins_present: bool = env
        .eval(
            "return type(DelvesCompanionAbilityListFrameMixin) == 'table' \
                and type(DelvesCompanionAbilityMixin) == 'table' \
                and DelvesCompanionAbilityMixin.Init ~= nil \
                and DelvesCompanionAbilityMixin.OnEnter ~= nil \
                and type(DelvesCompanionRoleDropdownMixin) == 'table' \
                and type(DelvesCompanionAbilityListPagingControlsMixin) == 'table'",
        )
        .expect("DelvesCompanionAbilityList mixin query should succeed");
    assert!(
        mixins_present,
        "Blizzard_DelvesCompanionAbilityList.lua should publish 4 mixins: \
         DelvesCompanionAbilityListFrameMixin (line 44 — the ability-tree page lifecycle), \
         DelvesCompanionAbilityMixin (line 275 — `CreateFromMixins(TalentDisplayMixin)` so it \
         inherits TalentDisplayMixin.Init / OnEnter / SetTooltipInternal from \
         Blizzard_SharedTalentUI/Blizzard_TalentDisplay.lua), \
         DelvesCompanionRoleDropdownMixin (line 336 — the role-filter dropdown), and \
         DelvesCompanionAbilityListPagingControlsMixin (line 417 — the per-page navigation \
         strip backed by Blizzard_PagedContent)"
    );
}
}

prefork_full_ui_case! {
fn blizzard_delves_companion_configuration_xml_templates_are_registered(env: &WowLuaEnv) {
    let _env = env;

    let expected_templates = [
        "CompanionConfigSlotTemplate",
        "CompanionConfigListTemplate",
        "CompanionConfigListButtonTemplate",
        "DelvesCompanionAbilityTemplate",
    ];
    for template_name in expected_templates {
        assert!(
            wow_ui_sim::xml::get_template(template_name).is_some(),
            "Blizzard_DelvesCompanionConfiguration should register `{template_name}` in the \
             Frame template registry — used by DelvesCompanionConfigurationFrame for the per-\
             slot widgets, the SharedTalentUI tree's option list, the dropdown rows, and the \
             per-ability TalentDisplayMixin wrapper"
        );
    }
}
}

const COMPANION_PORTRAIT_HOVER: &str = r#"
        A_Admin.SetInteractionCatalog([[{"currentCompanionId":1,"companionFactions":{"1":2507}}]])
        local factionID=C_DelvesUI.GetFactionForCompanion(1)
        A_Admin.SetReputationFactions({{factionID=factionID,name='Test Companion',description='Supplied faction',
            reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500}})
        C_AddOns.LoadAddOn('Blizzard_DelvesCompanionConfiguration')
        A_Admin.FireEvent('SHOW_DELVES_COMPANION_CONFIGURATION_UI')
        local portrait = EnumerateFrames()
        while portrait and not (portrait:IsVisible() and portrait.OnEnter==CompanionPortraitFrameMixin.OnEnter) do
            portrait=EnumerateFrames(portrait)
        end
        assert(portrait, 'companion portrait absent')
        local setID=Constants.DelvesConsts.DELVES_COMPANION_TOOLTIP_WIDGET_SET_ID
        for _, text in ipairs({'Companion healing role','Companion damage role'}) do
            A_Admin.SetUIWidgetSet(setID, string.format([[
                {"layoutDirection":0,"verticalPadding":0,"widgets":[{"widgetID":760801,"visualization":{"TextWithState":{
                "shownState":1,"enabledState":3,"text":"%s","tooltip":"","textSizeType":1,"fontType":0,
                "bottomPadding":0,"tooltipLoc":4,"hAlign":0,"widgetSizeSetting":180,"textureKit":"",
                "frameTextureKit":"","hasTimer":false,"orderIndex":1,"widgetTag":"test-companion",
                "inAnimType":0,"outAnimType":0,"widgetScale":0,"layoutDirection":1,"modelSceneLayer":0,
                "scriptedAnimationEffectID":0}}}]}]],text))
            A_Admin.SetMouseOverFrame(portrait); portrait:GetScript('OnEnter')(portrait)
            local container=assert(GameTooltip.widgetContainer)
            local row=assert(container.widgetFrames[760801], 'supplied widget absent')
            assert(GameTooltip:IsVisible() and container:IsVisible() and row:IsVisible(), 'tooltip hidden')
            assert(container.shownWidgetCount==1 and row.Text:GetText()==text, 'tooltip text mismatch')
            portrait:GetScript('OnLeave')(portrait)
        end
    "#;

prefork_full_ui_case! {
fn original_companion_portrait_hover_uses_supplied_widget_text(env: &WowLuaEnv) {
    env.exec(COMPANION_PORTRAIT_HOVER).unwrap();
}
}

const COMPANION_TRAIT_ROUTE: &str = r#"
        assert(debug.getinfo(TraitUtil.OpenTraitFrame,'S').source:find('TraitUtil.lua',1,true))
        C_AddOns.LoadAddOn('Blizzard_DelvesCompanionConfiguration')
        local panel=DelvesCompanionConfigurationFrame
        local otherTree
        TraitUtil.RegisterTraitFrameCallbackByPredicate(function() return true end,function(id) otherTree=id end)
        A_Admin.SetReputationFactions({{factionID=2640,name='Brann',description='Explorer',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500},
            {factionID=2744,name='Valeera',description='Scout',reaction=6,currentReactionThreshold=9000,nextReactionThreshold=21000,currentStanding=12000}})
        for _, row in ipairs({{10,2640,1151,'Brann','Explorer'},{12,2744,1223,'Valeera','Scout'}}) do
            A_Admin.SetInteractionCatalog(string.format([[{"currentCompanionId":%d,"companionFactions":{"10":2640,"12":2744},"companionTraitTrees":[%d]}]],row[1],row[3]))
            TraitUtil.OpenTraitFrame(9999)
            assert(otherTree==9999 and not panel:IsShown())
            TraitUtil.OpenTraitFrame(row[3])
            assert(otherTree==9999 and panel:IsVisible())
            assert(C_DelvesUI.GetCompanionInfoForActivePlayer()==row[1])
            assert(C_DelvesUI.GetFactionForCompanion()==row[2] and C_DelvesUI.GetFactionForCompanion(row[1])==row[2])
            assert(panel.CompanionInfoFrame.CompanionName:GetText()==row[4])
            assert(panel.CompanionInfoFrame.CompanionDescription:GetText()==row[5])
            panel:Refresh() -- direct original call must finish, including slots and layout
            assert(panel.CompanionSlots.CompanionCombatRoleSlot.Label:GetText() ~= "")
            HideUIPanel(panel)
        end
    "#;

prefork_full_ui_case! {
fn original_trait_util_routes_supplied_companion_trees(env: &WowLuaEnv) {
    let initial_errors = env.state().borrow().lua_errors.len();
    env.exec(COMPANION_TRAIT_ROUTE).unwrap();
    let state = env.state().borrow();
    assert!(state.lua_errors[initial_errors..].is_empty(), "refresh errors: {:?}", &state.lua_errors[initial_errors..]);
}
}

prefork_full_ui_case! {
fn the_ability_list_previews_a_role_and_does_not_keep_it(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    let errors = env.state().borrow().lua_errors.len();
    env.exec(
        r#"
        ShowUIPanel(DelvesCompanionConfigurationFrame)
        local list = DelvesCompanionAbilityListFrame
        ShowUIPanel(list)
        assert(list:IsVisible(), 'ability list')
        assert(#list.buttons > 0, 'abilities of the previewed role')
        local config, node = list:GetConfigID(), C_DelvesUI.GetRoleNodeForCompanion()
        for _, button in ipairs(list.buttons) do
            assert(C_Traits.GetNodeInfo(config, button.nodeID).type ~= Enum.TraitNodeType.SubTreeSelection)
            assert(button.Name:GetText() ~= '', button.nodeID)
        end
        HideUIPanel(list)
        assert(not C_Traits.GetNodeInfo(config, node).activeEntry, 'the preview is not kept')
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    assert!(state.lua_errors[errors..].is_empty(), "{:?}", &state.lua_errors[errors..]);
}
}
