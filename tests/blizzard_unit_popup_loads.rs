use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn unit_popup_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_UnitPopup")
}

fn unit_popup_toc() -> PathBuf {
    wow_ui_sim::loader::find_toc_file(&unit_popup_dir()).expect("Blizzard_UnitPopup TOC resolves")
}

const GLUE_SCREENS: &[ScreenKind] = &[
    ScreenKind::Login,
    ScreenKind::CharacterSelect,
    ScreenKind::CharacterCreate,
];

#[cfg(not(classic_client_api))]
const TOC_DEPENDENCIES: &[&str] = &["Blizzard_UnitPopupShared", "Blizzard_SocialUIShared"];
#[cfg(classic_client_api)]
const TOC_DEPENDENCIES: &[&str] = &["Blizzard_UnitPopupShared", "Blizzard_VoiceToggleButton"];

const REPRESENTATIVE_BODY_FILES: &[&str] = &[
    "UnitPopupSlider.lua",
    "UnitPopupSlider.xml",
    "UnitPopupCustomControls.lua",
    "UnitPopupCustomControls.xml",
    "[Family]\\UnitPopupUtils.lua",
    "[Family]\\UnitPopup.lua [AllowLoadGameType mainline]",
];

const FAMILY_PLACEHOLDER_BODY_FILE: &str = "[Family]\\UnitPopup.lua";
#[cfg(not(classic_client_api))]
const FAMILY_PLACEHOLDER_RESOLVED_RELATIVE: &str = "Mainline/UnitPopup.lua";
// Each Classic TOC names the directory itself.
#[cfg(feature = "client-mists")]
const FAMILY_PLACEHOLDER_RESOLVED_RELATIVE: &str = "TBC/UnitPopup.lua";
#[cfg(vanilla_client_api)]
const FAMILY_PLACEHOLDER_RESOLVED_RELATIVE: &str = "Vanilla/UnitPopup.lua";

const GAME_PLACEHOLDER_BODY_FILES: &[&str] = &[
    "[Game]\\UnitPopupButtons.lua [AllowLoadGameType standard, plunderstorm, wowhack, vanilla, tbc, wrath]",
    "[Game]\\UnitPopupMenus.lua [AllowLoadGameType standard, plunderstorm, wowhack, vanilla, tbc, wrath]",
];

// The unified PTR TOC splits the Standard/Camelot buttons and menus into
// separate family and game entries.
const PTR_GAME_PLACEHOLDER_BODY_FILES: &[&str] = &[
    "[Family]\\UnitPopupButtons.lua [AllowLoadGameType standard, camelot]",
    "[Game]\\UnitPopupButtons.lua [AllowLoadGameType plunderstorm, wowhack, vanilla, tbc, wrath]",
    "[Family]\\UnitPopupMenus.lua [AllowLoadGameType standard, camelot]",
    "[Game]\\UnitPopupMenus.lua [AllowLoadGameType plunderstorm, wowhack, vanilla, tbc, wrath, camelot]",
];

const CLASSIC_REPRESENTATIVE_BODY_FILES: &[&str] = &[
    "UnitPopupSlider.lua",
    "UnitPopupSlider.xml",
    "UnitPopupCustomControls.lua",
    "UnitPopupCustomControls.xml",
    "Classic\\UnitPopupUtils.lua",
    "Classic\\UnitPopupButtons_Shared.lua",
];

fn representative_body_files() -> &'static [&'static str] {
    if toc_layout::classic_cache() {
        CLASSIC_REPRESENTATIVE_BODY_FILES
    } else {
        REPRESENTATIVE_BODY_FILES
    }
}

fn game_placeholder_body_files() -> &'static [&'static str] {
    if toc_layout::classic_cache() {
        &[]
    } else if toc_layout::unified_toc_tree() {
        PTR_GAME_PLACEHOLDER_BODY_FILES
    } else {
        GAME_PLACEHOLDER_BODY_FILES
    }
}

const GAME_PLACEHOLDER_RESOLVED_RELATIVES: &[&str] = &[
    "Standard/UnitPopupButtons.lua",
    "Standard/UnitPopupMenus.lua",
];

const REPRESENTATIVE_VOICE_MIXINS: &[&str] = &[
    "UnitPopupAttachableFrameMixin",
    "UnitPopupVoiceMemberInfoMixin",
    "UnitPopupVoiceToggleButtonMixin",
    "UnitPopupVoiceLevelsMixin",
    "UnitPopupToggleMuteMixin",
    "UnitPopupToggleDeafenMixin",
    "UnitPopupToggleUserMuteMixin",
    "UnitPopupVoiceMicrophoneVolumeSliderMixin",
    "UnitPopupVoiceSpeakerVolumeSliderMixin",
    "UnitPopupVoiceUserVolumeSliderMixin",
    "UnitPopupSliderMixin",
];

const REPRESENTATIVE_BUTTON_MIXINS: &[&str] = &[
    "UnitPopupBnetAddFavoriteButtonMixin",
    "UnitPopupBnetRemoveFavoriteButtonMixin",
    "UnitPopupDungeonDifficulty3ButtonMixin",
    "UnitPopupRafRemoveRecruitButtonMixin",
    "UnitPopupGuildSettingButtonMixin",
    "UnitPopupGuildRecruitmentSettingButtonMixin",
    "UnitPopupGuildInviteButtonMixin",
    "UnitPopupLootMethodButtonMixin",
    "UnitPopupLootFreeForAllButtonMixin",
    "UnitPopupLootRoundRobinButtonMixin",
    "UnitPopupMasterLooterButtonMixin",
    "UnitPopupGroupLootButtonMixin",
    "UnitPopupNeedBeforeGreedButtonMixin",
];

const REPRESENTATIVE_TOPLEVEL_MENUS: &[&str] = &[
    "UnitPopupMenuSelf",
    "UnitPopupMenuParty",
    "UnitPopupMenuEnemyPlayer",
    "UnitPopupMenuRaidPlayer",
    "UnitPopupMenuBnFriend",
    "UnitPopupMenuBnFriendOffline",
    "UnitPopupMenuCommunitiesWowMember",
    "UnitPopupMenuCommunitiesGuildMember",
    "UnitPopupRafRecruit",
];

const REPRESENTATIVE_VIRTUAL_TEMPLATES: &[&str] = &[
    "UnitPopupSliderTemplate",
    "UnitPopupVoiceToggleButtonTemplate",
    "UnitPopupVoiceSliderTemplate",
    "UnitPopupVoiceTextTemplate",
    "UnitPopupVoiceLevelsTemplate",
    "UnitPopupVoiceSpeakerVolumeTemplate",
    "UnitPopupVoiceMicrophoneVolumeTemplate",
    "UnitPopupVoiceUserVolumeTemplate",
];

// Literal cached inputs absent from Wrath manifest1-382/cache; behavior cases stay enabled.
post_wrath_ui_fixture! {
#[test]
fn find_toc_file_resolves_mainline_variant() {
    let resolved = find_toc_file(&unit_popup_dir()).expect("UnitPopup TOC resolves");
    assert_eq!(
        resolved.file_name().and_then(|name| name.to_str()),
        Some(toc_layout::expected_toc_name("Blizzard_UnitPopup").as_str()),
        "find_toc_file resolves the active profile's UnitPopup TOC: Retail ships the bare \
         TOC, Mists `_Mists.toc` and Era/Anniversary `_Vanilla.toc`"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_is_eager_with_one_dependency() {
    let toc = TocFile::from_file(&unit_popup_toc()).expect("TOC parses");

    assert!(
        !toc.is_load_on_demand(),
        "No `## LoadOnDemand` directive → eagerly loaded. The unit \
         popup menus are wired into Blizzard_FrameXML's right-click \
         dispatch path; UnitPopup must be alive at PLAYER_ENTERING_WORLD \
         so right-clicking a player frame, party member, or chat link \
         can show the popup without a load stall"
    );

    let deps = toc.dependencies();
    if toc_layout::classic_cache() {
        assert_eq!(
            deps,
            vec![
                "Blizzard_UnitPopupShared".to_string(),
                "Blizzard_VoiceToggleButton".to_string()
            ],
            "the classic TOC adds Blizzard_VoiceToggleButton as a second hard dependency"
        );
        assert!(toc.optional_deps().is_empty());
        assert!(toc.load_with().is_empty());
        assert!(toc.saved_variables().is_empty());
        assert!(toc.saved_variables_per_character().is_empty());
        assert!(!toc.is_load_first());
        assert!(toc.default_enabled());
        return;
    }
    assert_eq!(
        deps, TOC_DEPENDENCIES,
        "TOC must declare exactly Blizzard_UnitPopupShared as a hard \
         dep. Blizzard_UnitPopupShared publishes the cross-flavor base \
         tables (UnitPopupButtonBaseMixin, UnitPopupRadioButtonMixin, \
         UnitPopupSharedUtil util namespace, UnitPopupManager registry) \
         that this addon's local mixins extend via CreateFromMixins(\
         UnitPopupButtonBaseMixin) and that the menu definitions \
         augment in-place. Got: {deps:?}"
    );

    assert!(toc.optional_deps().is_empty());
    assert!(toc.load_with().is_empty());
    assert!(toc.saved_variables().is_empty());
    assert!(toc.saved_variables_per_character().is_empty());
    assert!(!toc.is_load_first());
    assert!(toc.default_enabled());
}
}

post_wrath_ui_fixture! {
#[test]
fn allow_load_game_restricts_to_in_world() {
    let toc = TocFile::from_file(&unit_popup_toc()).expect("TOC parses");

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "No `## AllowLoad` directive defaults to Game-only. Right-click unit popups are unit-targeted; \
         glue screens (Login, CharacterSelect, CharacterCreate) have \
         no UnitId concept and no chat/party plumbing"
    );
    for screen in GLUE_SCREENS {
        assert!(
            !toc.allows_screen(*screen),
            "Glue screen {screen:?} must be excluded — `AllowLoad: game` \
             matches only the Game variant via toc.rs:308"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn no_allow_load_game_type_means_unrestricted() {
    let toc = TocFile::from_file(&unit_popup_toc()).expect("TOC parses");

    assert!(
        !toc.is_game_type_restricted(),
        "Mainline TOC has no `## AllowLoadGameType` directive — \
         is_game_type_restricted() at toc.rs:294-302 returns false \
         when the metadata key is absent (unwrap_or(false) branch). \
         The mainline build loads it without flavor filtering"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_raw_bytes_pin_directives_and_representative_body_files() {
    let raw = std::fs::read_to_string(unit_popup_toc()).expect("TOC reads utf-8");

    let expected_directives: &[&str] = if toc_layout::classic_cache() {
        &[
            "## Title: Blizzard_UnitPopup",
            "## Author: Blizzard Entertainment",
            "## DefaultState: enabled",
            "## Dependencies: Blizzard_UnitPopupShared, Blizzard_VoiceToggleButton",
            "## AllowLoad: game",
        ]
    } else {
        &[
            "## Title: Blizzard_UnitPopup",
            "## Dep: Blizzard_UnitPopupShared",
            "## Dep: Blizzard_SocialUIShared [AllowLoadGameType mainline]",
        ]
    };

    for line in expected_directives {
        assert!(raw.contains(line), "Raw TOC must pin directive `{line}`");
    }

    for path in representative_body_files() {
        assert!(
            raw.contains(path),
            "Raw TOC must pin body path `{path}`. Body order layers \
             root-level shared XML/Lua (UnitPopupSlider, \
             UnitPopupCustomControls — used cross-flavor) BEFORE \
             family-specific Mainline\\ files. Mainline\\UnitPopupUtils \
             augments UnitPopupSharedUtil with mainline-only BNet \
             helpers; Mainline\\UnitPopup defines the RAID_TOGGLE_MAP \
             table and SetRaidDifficulties() that the dungeon-difficulty \
             button mixins call"
        );
    }

    for path in game_placeholder_body_files() {
        assert!(
            raw.contains(path),
            "Raw TOC must pin the `[Game]`/`[Family]` body line `{path}`. The \
             `[Game]` placeholder is substituted at toc.rs:146 to the \
             build's game directory (`Standard` for the Mainline \
             build). The inline `[AllowLoadGameType ...]` annotation is then evaluated at \
             toc.rs:141 via is_allowed_game_type — `standard` is in \
             the allowed-set at toc.rs:56 ({{mainline, standard}}), so \
             the allowed line passes the filter and the resolved \
             Standard\\UnitPopupButtons.lua / UnitPopupMenus.lua get \
             loaded"
        );
    }

    assert!(!raw.contains("## LoadOnDemand"));
    assert!(!raw.contains("## LoadFirst"));
    assert!(!raw.contains("## LoadWith"));
    assert!(!raw.contains("## OptionalDeps"));
    assert!(!raw.contains("## SavedVariables"));
    if toc_layout::classic_cache() {
        assert!(raw.contains("## AllowLoadGameType:"));
    } else {
        assert!(
            !raw.contains("## AllowLoadGameType"),
            "Mainline TOC must not carry an AllowLoadGameType directive — \
             the absence is what makes is_game_type_restricted() return \
             false; presence with anything other than mainline/standard \
             would skip the TOC at discovery"
        );
    }
}
}

#[test]
fn family_placeholder_resolves_to_mainline_directory() {
    if cfg!(feature = "client-wrath") {
        let toc = crate::common::native_framexml_toc();
        let xml = std::fs::read_to_string(toc.addon_dir.join("UnitPopup.xml")).unwrap();
        assert!(xml.contains(r#"<Script file="UnitPopup.lua""#));
        assert!(toc.addon_dir.join("UnitPopup.lua").is_file());
        return;
    }
    let resolved = unit_popup_dir().join(FAMILY_PLACEHOLDER_RESOLVED_RELATIVE);
    assert!(
        resolved.is_file(),
        "`{FAMILY_PLACEHOLDER_BODY_FILE}` resolves to \
         `{resolved:?}` on disk. Mainline\\UnitPopup.lua holds \
         RAID_TOGGLE_MAP plus SetRaidDifficulties() — the Mainline \
         build's body file must exist at the resolved path or \
         load_addon will fail with a missing-file error"
    );
}

post_wrath_ui_fixture! {
#[test]
fn game_placeholder_resolves_to_standard_directory() {
    let toc = TocFile::from_file(&unit_popup_toc()).expect("UnitPopup TOC parses");
    let body: Vec<String> = toc
        .files
        .iter()
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .collect();

    if toc_layout::ptr() {
        // PTR TOC:11,14 selects Family/Mainline files; :12,15 filter the
        // Standard-only Game files out of the active mainline body.
        for relative in ["Mainline/UnitPopupButtons.lua", "Mainline/UnitPopupMenus.lua"] {
            assert!(unit_popup_dir().join(relative).is_file(), "missing {relative}");
            assert!(body.iter().any(|entry| entry == relative));
        }
        assert!(!body.iter().any(|entry| entry.starts_with("Standard/")));
        return;
    }

    if toc_layout::forever() {
        // Forever keeps Mainline buttons and resolves its Camelot game menu separately.
        for relative in [
            "Mainline/UnitPopupButtons.lua",
            "Mainline/UnitPopupMenus.lua",
            "Camelot/UnitPopupMenus.lua",
        ] {
            assert!(unit_popup_dir().join(relative).is_file(), "missing {relative}");
        }
        assert!(
            toc.files.contains(&PathBuf::from("Camelot/UnitPopupMenus.lua")),
            "Forever [Game] menu entry must resolve to Camelot"
        );
        assert!(
            !toc.files.iter().any(|path| path.starts_with("Standard/")),
            "Forever does not select Standard [Game] paths"
        );
        return;
    }

    if toc_layout::classic_cache() {
        assert!(!body.iter().any(|entry| entry.starts_with("Standard/")));

        return;
    }

    for relative in GAME_PLACEHOLDER_RESOLVED_RELATIVES {
        let resolved = unit_popup_dir().join(relative);
        assert!(
            resolved.is_file(),
            "`[Game]` placeholder must resolve to existing Standard body file at \
             {resolved:?} for this profile"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn game_placeholder_resolves_to_active_profile_variant() {
    game_placeholder_resolves_to_standard_directory();
}
}

post_wrath_ui_fixture! {
#[test]
fn appears_in_game_eager_discovery() {
    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    let found = addons.iter().any(|(name, _)| name == "Blizzard_UnitPopup");
    assert!(
        found,
        "Blizzard_UnitPopup must appear in Game eager discovery — the \
         right-click unit popup is wired into PlayerFrame, TargetFrame, \
         CompactRaidFrame, ChatFrame chat-link clicks, and \
         CommunitiesFrame member rows; it must be alive at \
         PLAYER_ENTERING_WORLD"
    );
}
}

#[test]
fn absent_from_glue_screens_eager_discovery() {
    for screen in GLUE_SCREENS {
        let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), *screen);
        let found = addons.iter().any(|(name, _)| name == "Blizzard_UnitPopup");
        assert!(
            !found,
            "Blizzard_UnitPopup must NOT appear on {screen:?} — \
             AllowLoad:game restricts to in-world via toc.rs:308, \
             checked at loader/mod.rs:527 BEFORE pool partitioning"
        );
    }
}

#[test]
fn dep_directories_exist_on_disk() {
    if cfg!(feature = "client-wrath") {
        let toc = crate::common::native_framexml_toc();
        for file in ["UIDropDownMenu.xml", "UnitPopup.xml"] {
            assert!(
                toc.files
                    .iter()
                    .any(|path| path == std::path::Path::new(file)),
                "native dependency absent from committed FrameXML order: {file}"
            );
            assert!(
                toc.addon_dir.join(file).is_file(),
                "native dependency missing on disk: {file}"
            );
        }
        return;
    }
    for dep in TOC_DEPENDENCIES {
        let dir = blizzard_ui_dir().join(dep);
        assert!(
            dir.is_dir(),
            "Hard-dep directory `{dep}` must exist on disk"
        );
        assert!(
            find_toc_file(&dir).is_some(),
            "{dep} must have a discoverable TOC"
        );
    }
}

prefork_full_ui_case! {
fn full_game_load_publishes_voice_mixins(env: &WowLuaEnv) {

    for mixin in REPRESENTATIVE_VOICE_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|err| panic!("{mixin} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin} must be a global table after load. The voice \
             mixin family powers the in-popup voice-volume sliders + \
             mute/deafen toggles: UnitPopupAttachableFrameMixin is the \
             contextData-aware base; UnitPopupVoiceLevels = \
             CreateFromMixins(UnitPopupAttachableFrame) hosts the \
             slider+toggle pair and registers \
             VOICE_CHAT_MUTED_CHANGED / VOICE_CHAT_DEAFENED_CHANGED / \
             VOICE_CHAT_CHANNEL_MEMBER_* events on show; the three \
             VolumeSlider mixins (Microphone/Speaker/User) bind \
             accessor+mutator to C_VoiceChat.{{Get,Set}}{{Input,Output, \
             Member}}Volume; the three Toggle mixins \
             (Mute/Deafen/UserMute) wire RegisterStateUpdateEvent to \
             keep the UI synced with backend voice state changes"
        );
    }
}
}

prefork_full_ui_case! {
fn full_game_load_publishes_button_mixins(env: &WowLuaEnv) {

    for mixin in REPRESENTATIVE_BUTTON_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|err| panic!("{mixin} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin} must be a global table after load. \
             Standard\\UnitPopupButtons.lua publishes ~33 \
             menu-entry mixins: BnetAddFavorite/BnetRemoveFavorite \
             (with mutually-exclusive CanShow checks against \
             UnitPopupSharedUtil.IsPlayerFavorite); \
             DungeonDifficulty3 = CreateFromMixins(DungeonDifficulty1) \
             with overridden GetDifficultyID returning 23; \
             RafRemoveRecruit driving the CONFIRM_RAF_REMOVE_RECRUIT \
             popup; GuildSetting/GuildInvite/GuildRecruitmentSetting \
             gated on IsGuildLeader / CanGuildInvite / \
             C_ClubFinder.IsEnabled; the LootMethod hierarchy \
             (LootMethod parent → LootFreeForAll = \
             CreateFromMixins(UnitPopupRadioButtonMixin) → \
             LootRoundRobin/MasterLooter/GroupLoot/NeedBeforeGreed all \
             extending LootFreeForAll). The radio-button hierarchy is \
             the canonical CreateFromMixins chain pattern"
        );
    }
}
}

prefork_full_ui_case! {
fn full_game_load_publishes_top_level_menus(env: &WowLuaEnv) {

    for menu in REPRESENTATIVE_TOPLEVEL_MENUS {
        let kind: String = env
            .eval(&format!("return type({menu})"))
            .unwrap_or_else(|err| panic!("{menu} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{menu} must be a global table after load. \
             Standard\\UnitPopupMenus.lua augments 8 menu tables that \
             Blizzard_UnitPopupShared registers via \
             UnitPopupManager:RegisterMenu (UnitPopupMenuSelf, \
             UnitPopupMenuParty, UnitPopupMenuEnemyPlayer, \
             UnitPopupMenuRaidPlayer, UnitPopupMenuBnFriend, \
             UnitPopupMenuBnFriendOffline, \
             UnitPopupMenuCommunitiesWowMember, \
             UnitPopupMenuCommunitiesGuildMember) by overriding \
             GetEntries() to return the per-context menu-entry list. \
             UnitPopupRafRecruit is uniquely defined inline at \
             UnitPopupMenus.lua:169 via \
             `CreateFromMixins(UnitPopupTopLevelMenuMixin)` + \
             `UnitPopupManager:RegisterMenu(\"RAF_RECRUIT\", ...)` — \
             this is the only menu table this addon creates from \
             scratch rather than augmenting"
        );
    }
}
}

prefork_full_ui_case! {
fn full_game_load_registers_representative_virtual_templates(env: &WowLuaEnv) {
    let _env = env;

    for template in REPRESENTATIVE_VIRTUAL_TEMPLATES {
        let resolved = wow_ui_sim::xml::get_template(template);
        assert!(
            resolved.is_some(),
            "Virtual template `{template}` must be registered. \
             Blizzard_UnitPopup ships exactly 8 virtual templates \
             (every XML element in the addon is virtual=\"true\" — \
             zero non-virtual frames): UnitPopupSliderTemplate \
             (PropertySliderTemplate base, mixin=UnitPopupSliderMixin) \
             and the seven voice-control templates that compose into \
             the right-click voice-volume row. \
             UnitPopupVoiceLevelsTemplate is the parent shell; the \
             three concrete UnitPopupVoiceSpeakerVolume/\
             MicrophoneVolume/UserVolumeTemplate variants inherit it \
             and set per-instance Toggle/Slider mixins (Mute vs \
             Deafen vs UserMute, MicrophoneVolume vs SpeakerVolume vs \
             UserVolume slider). UnitPopupVoiceUserVolumeTemplate's \
             slider stacks two mixins \
             (UnitPopupVoiceUserVolumeSliderMixin + \
             UnitPopupVoiceMemberInfoMixin) — the only multi-mixin \
             slider in the addon"
        );
    }
}
}

#[cfg(not(feature = "client-wrath"))]
prefork_full_ui_case! {
fn full_player_name_has_a_server_only_for_a_unit_without_realm_relation(env: &WowLuaEnv) {
    env.exec(r#"
        local function full_name()
            return UnitPopupSharedUtil.GetFullPlayerName({name = 'Talker', server = 'Realm', unit = 'target'})
        end
        A_Admin.SetTarget('Talker', 60, 1, false)
        assert(full_name() == 'Talker', 'player on the same realm: ' .. full_name())
        A_Admin.SetTarget('Talker', 60, 1, true)
        assert(full_name() == 'Talker-Realm', 'unit that is no player: ' .. full_name())
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn full_game_load_emits_no_addon_specific_errors(env: &WowLuaEnv) {

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    let addon_specific: Vec<&String> = errors
        .iter()
        .filter(|e| e.contains("Blizzard_UnitPopup/"))
        .collect();

    assert!(
        addon_specific.is_empty(),
        "Full game-screen load must emit zero Blizzard_UnitPopup body \
         errors. The 8 active body files (~1306 lua+xml lines, modest \
         compared to UnitFrame's ~16868) span the slider/custom-control \
         XML pair, the voice mixins (CustomControls.lua), the \
         per-flavor Mainline overlay (UnitPopup.lua + UnitPopupUtils.lua), \
         and the Standard-flavor button/menu trees — any failure \
         breaks the right-click context menu on every frame in-world. \
         Found: {addon_specific:?}"
    );
}
}
