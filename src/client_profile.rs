//! WoW client profile selection — retail, PTR, wrath, mists, era, anniversary, Forever.
//!
//! Exactly one client profile marker must be enabled. The active profile
//! determines which profile-scoped Blizzard UI cache the addon loader reads;
//! cumulative retail epoch features select the exposed API version separately.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientProfile {
    Retail,
    Ptr,
    Wrath,
    Mists,
    Era,
    Anniversary,
    WowForever,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetailApiEpoch {
    Retail12_0_0,
    Retail12_0_5,
    Retail12_0_7,
    Retail12_1_0,
    Retail12_1_5,
}

impl RetailApiEpoch {
    pub const ALL: [RetailApiEpoch; 5] = [
        RetailApiEpoch::Retail12_0_0,
        RetailApiEpoch::Retail12_0_5,
        RetailApiEpoch::Retail12_0_7,
        RetailApiEpoch::Retail12_1_0,
        RetailApiEpoch::Retail12_1_5,
    ];

    pub const fn interface_version(self) -> u32 {
        match self {
            RetailApiEpoch::Retail12_0_0 => 120000,
            RetailApiEpoch::Retail12_0_5 => 120005,
            RetailApiEpoch::Retail12_0_7 => 120007,
            RetailApiEpoch::Retail12_1_0 => 120100,
            RetailApiEpoch::Retail12_1_5 => 120105,
        }
    }
}

#[cfg(feature = "retail-12-1-5")]
pub const ACTIVE_RETAIL_API_EPOCH: RetailApiEpoch = RetailApiEpoch::Retail12_1_5;

#[cfg(all(not(feature = "retail-12-1-5"), feature = "retail-12-1-0"))]
pub const ACTIVE_RETAIL_API_EPOCH: RetailApiEpoch = RetailApiEpoch::Retail12_1_0;

#[cfg(all(
    not(feature = "retail-12-1-5"),
    not(feature = "retail-12-1-0"),
    feature = "retail-12-0-7"
))]
pub const ACTIVE_RETAIL_API_EPOCH: RetailApiEpoch = RetailApiEpoch::Retail12_0_7;

#[cfg(all(
    not(feature = "retail-12-1-5"),
    not(feature = "retail-12-1-0"),
    not(feature = "retail-12-0-7"),
    feature = "retail-12-0-5"
))]
pub const ACTIVE_RETAIL_API_EPOCH: RetailApiEpoch = RetailApiEpoch::Retail12_0_5;

#[cfg(all(
    not(feature = "retail-12-1-5"),
    not(feature = "retail-12-1-0"),
    not(feature = "retail-12-0-7"),
    not(feature = "retail-12-0-5"),
    feature = "retail-12-0-0"
))]
pub const ACTIVE_RETAIL_API_EPOCH: RetailApiEpoch = RetailApiEpoch::Retail12_0_0;

#[cfg(not(feature = "retail-12-0-0"))]
pub const ACTIVE_RETAIL_API_EPOCH: RetailApiEpoch = RetailApiEpoch::Retail12_0_7;

pub const RETAIL_API_INTERFACE_VERSION: u32 = ACTIVE_RETAIL_API_EPOCH.interface_version();

pub const ACTIVE_INTERFACE_VERSION: u32 = ACTIVE.interface_version();

pub(crate) const HAS_VECTOR_GRAPHICS: bool = cfg!(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever"
));

/// `ignoreParentAlpha`, `ignoreParentScale`, `collapsesLayout`, `ignoreChildrenForBounds`,
/// `fixedFrameStrata`, `registerForDrag` and `passThroughButtons` of UI.xsd.
pub(crate) const XML_HAS_LAYOUT_FLAGS: bool = !cfg!(feature = "client-wrath");

/// `SetRoundLayoutToNearestPixel` and `roundLayoutToNearestPixel` of UI.xsd.
pub(crate) const HAS_ROUND_LAYOUT: bool = cfg!(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever"
));

pub(crate) const HAS_FONT_STRING_SCALE_ANIMATION_MODE: bool = cfg!(any(
    feature = "retail-12-0-0",
    feature = "client-wowforever"
));

/// Simulator locale policy shared by `GetLocale` and `C_Intl`.
pub const SIMULATOR_LOCALE: &str = "enUS";

/// Midnight level cap: Blizzard, "Level Up Your Talents in Midnight" (2025-10-01).
/// Classic clients use the cap of the expansion that they run
/// (`Blizzard_FrameXMLBase/{Vanilla,Wrath,Mists}/Constants.lua`).
/// PTR 12.1.7.70668: VERIFIED native constant 90 (clean-room request 104).
/// Forever 1.60.1: VERIFIED native constant 60 (clean-room request 139).
pub const DEFAULT_MAX_PLAYER_LEVEL: i32 = match ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => 90,
    ClientProfile::Wrath => 80,
    ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever => 60,
};

/// Classic and Forever players know the spells in `known_spells`, not a spellbook catalogue.
pub const LEARNS_FROM_CLASS_DATA: bool = matches!(
    ACTIVE,
    ClientProfile::Wrath
        | ClientProfile::Mists
        | ClientProfile::Era
        | ClientProfile::Anniversary
        | ClientProfile::WowForever
);

/// Character level of a seeded row, lowered to the cap of the active client.
pub(crate) const fn capped_character_level(level: i32) -> i32 {
    if level > DEFAULT_MAX_PLAYER_LEVEL {
        DEFAULT_MAX_PLAYER_LEVEL
    } else {
        level
    }
}

/// `GetClassicExpansionLevel`, and the comparisons of the Classic clients, which report
/// their own expansion (Wrath 2, Mists 4, Era and Anniversary 0: the loaded data
/// is 1.15.9 Vanilla). Forever 0: same source as `GetExpansionLevel` (clean-room
/// request 139). Retail and PTR keep 10: no source gives their value.
pub(crate) const CLASSIC_EXPANSION_LEVEL: f64 = {
    let profile = ACTIVE;
    if profile.uses_retail_model() {
        10.0
    } else {
        profile.current_expansion_level() as f64
    }
};

/// Player level cap of each expansion index. Forever has a level at index 0 only:
/// every other index has cap 0 (clean-room request 139).
pub const EXPANSION_LEVEL_CAPS: &[(i32, i32)] = match ACTIVE {
    ClientProfile::WowForever => &[(0, DEFAULT_MAX_PLAYER_LEVEL)],
    _ => PINNED_EXPANSION_LEVEL_CAPS,
};

/// Pinned Classic FrameXMLBase caps; Retail and PTR also supply the last two expansion caps.
const PINNED_EXPANSION_LEVEL_CAPS: &[(i32, i32)] = &[
    (0, 60),
    (1, 70),
    (2, 80),
    (3, 85),
    (4, 90),
    #[cfg(feature = "retail-12-1-5")]
    (10, 80),
    #[cfg(feature = "retail-12-1-5")]
    (11, DEFAULT_MAX_PLAYER_LEVEL),
];

/// Build date in `GetBuildInfo`. Wrath: the 3.3.5a (12340) release date,
/// UNVERIFIED. Other profiles: no source records a date; INFERRED R88g9.
pub(crate) const CLIENT_BUILD_DATE: &str = if cfg!(feature = "client-wrath") {
    "Jun 24 2010"
} else {
    "Jun 17 2026"
};

/// Version and build of the Blizzard UI that each profile loads. They match the
/// `version=` line of its cache provenance. Wrath provenance records only a
/// Gethe revision: its files declare `## Interface: 30300` (client 3.3.5a).
/// PTR reads its pinned build index instead.
#[cfg(not(feature = "client-ptr"))]
pub(crate) const CLIENT_VERSION: &str = if cfg!(feature = "client-wowforever") {
    "1.60.1"
} else if cfg!(feature = "client-wrath") {
    "3.3.5"
} else if cfg!(feature = "client-mists") {
    "5.5.4"
} else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    "1.15.9"
} else if cfg!(feature = "retail-12-1-5") {
    "12.1.5"
} else if cfg!(feature = "retail-12-1-0") {
    "12.1.0"
} else {
    "12.0.7"
};

#[cfg(not(feature = "client-ptr"))]
pub(crate) const CLIENT_BUILD: &str = if cfg!(feature = "client-wowforever") {
    "70707"
} else if cfg!(feature = "client-wrath") {
    "12340"
} else if cfg!(feature = "client-mists") {
    "70268"
} else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    "70003"
} else if cfg!(feature = "retail-12-1-5") {
    "70783"
} else {
    "68256"
};

/// Expansion that the client shows. VERIFIED (clean-room request 141): the client
/// reads `Locale.ClientDisplayExpansion`, which is 0 for Forever 1.60.1.70707
/// enUS and 11 for Retail 12.1.5.70783 and PTR 12.1.7.70493 enUS. INFERRED for
/// the other clients: the expansion that they run.
#[cfg(not(feature = "client-wrath"))]
pub(crate) const CLIENT_DISPLAY_EXPANSION_LEVEL: u32 = ACTIVE.current_expansion_level() as u32;

pub(crate) const CLIENT_INTERFACE: u32 =
    if matches!(ACTIVE, ClientProfile::Retail) && !cfg!(feature = "retail-12-1-0") {
        // Historical Retail epochs keep the 12.0.7 identity above.
        120007
    } else {
        ACTIVE_INTERFACE_VERSION
    };

pub(crate) fn client_identity() -> crate::Result<(String, String)> {
    #[cfg(feature = "client-ptr")]
    {
        let identity = crate::blizzard_ui_sync::ptr_client_identity()?;
        return Ok((identity.version, identity.build));
    }

    #[cfg(not(feature = "client-ptr"))]
    Ok((CLIENT_VERSION.to_owned(), CLIENT_BUILD.to_owned()))
}

pub fn is_active_retail_12_1_5() -> bool {
    ACTIVE == ClientProfile::Retail && ACTIVE_RETAIL_API_EPOCH == RetailApiEpoch::Retail12_1_5
}

/// Current Retail and PTR register the Retail 12.1 `C_*` models and share
/// their argument and return rules.
pub fn registers_retail_12_1_models() -> bool {
    is_active_retail_12_1_5() || ACTIVE == ClientProfile::Ptr
}

impl ClientProfile {
    /// Retail, PTR and Forever have these item functions only in their `C_*` namespaces.
    pub const fn has_legacy_item_globals(self) -> bool {
        !self.shares_retail_12_api()
    }

    /// Disable Midnight secrets on the four official Classic profiles.
    /// Forever retains its separate existing compatibility policy.
    pub const fn uses_secret_values(self) -> bool {
        match self {
            Self::Retail | Self::Ptr | Self::WowForever => true,
            Self::Wrath | Self::Mists | Self::Era | Self::Anniversary => false,
        }
    }

    /// The four official Classic clients: Wrath, Mists, Era and Anniversary.
    pub const fn is_classic(self) -> bool {
        !self.shares_retail_12_api()
    }

    /// Retail, PTR and Forever publish these Retail 12.x API surfaces: Forever's
    /// generated documentation declares byte-identical blocks, and the models
    /// read profile-neutral supplied state.
    pub const fn shares_retail_12_api(self) -> bool {
        matches!(self, Self::Retail | Self::Ptr | Self::WowForever)
    }

    /// These clients ship `Blizzard_APIDocumentationGenerated`. Wrath 3.3.5a has none:
    /// its API is known from its own vendor Lua.
    pub const fn ships_api_documentation(self) -> bool {
        !matches!(self, Self::Wrath)
    }

    /// PTR (12.1.7) uses the Retail 12.1 models. Compile-time counterpart:
    /// `feature = "retail-12-1-5"`, which only `client-retail` and `client-ptr` enable.
    pub const fn uses_retail_model(self) -> bool {
        matches!(self, Self::Retail | Self::Ptr)
    }

    /// `Bindings_Standard.xml` of these clients has the modified click `EXPANDTOOLTIP`, and their spell texts
    /// have `$@expandkey`.
    pub const fn has_expandable_tooltips(self) -> bool {
        matches!(self, Self::Ptr | Self::WowForever)
    }

    /// The game world of these clients is the original one: Vanilla zones, dungeons and quests.
    pub const fn has_vanilla_world(self) -> bool {
        matches!(self, Self::Era | Self::Anniversary | Self::WowForever)
    }

    /// The start character stands in Goldshire, on the client's own map of Elwynn Forest.
    pub const fn starts_in_elwynn_forest(self) -> bool {
        self.is_vanilla_client() || matches!(self, Self::Mists)
    }

    /// World quests came with a later expansion than the original world and Mists.
    /// Wrath keeps the authored example rows.
    pub const fn ships_world_quests(self) -> bool {
        !self.has_vanilla_world() && !matches!(self, Self::Mists)
    }

    /// Both run the 1.15.9 client with the same data and start character.
    pub const fn is_vanilla_client(self) -> bool {
        matches!(self, Self::Era | Self::Anniversary)
    }

    /// The global `SetBarSlotFromIntro(slot)` of the stock intro animation. PTR and Forever have
    /// `C_SpellBook.SetBarSlotFromIntro(spellID, slot)`; Wrath has no intro animation.
    pub const fn has_global_spell_intro(self) -> bool {
        matches!(
            self,
            Self::Era | Self::Anniversary | Self::Mists | Self::Retail
        )
    }

    /// The known set, the name list and the book list differ: a mount or a recipe is known and has
    /// no book item, `CastSpellByID` casts a book item only, and a spell slot in `UseAction` casts
    /// a known spell only (clean room answers 287, 300 and 303: VERIFIED on Retail and Mists,
    /// INFERRED on PTR and Forever). The other clients were not checked.
    pub const fn separates_known_and_book_spells(self) -> bool {
        self.shares_retail_12_api() || matches!(self, Self::Mists)
    }

    /// Wrath ships no Edit Mode; the other clients publish the layouts at world entry.
    pub const fn publishes_edit_mode_layouts(self) -> bool {
        !matches!(self, Self::Wrath)
    }

    /// Wowless-pass W1/W4 gates with native evidence on Retail and Forever
    /// only (cleanroom-answer-1/-2). PTR keeps its base behavior, including
    /// nil-member diagnostics, until profile evidence is supplied.
    pub const fn uses_wowless_pass_geometry(self) -> bool {
        matches!(self, Self::Retail | Self::WowForever)
    }

    /// Retail, PTR and Forever publish the Rust group-buff settings model.
    /// Mists, Wrath, Era and Anniversary declare none of it.
    #[cfg(feature = "aura-instance-enumeration")]
    pub(crate) const fn registers_group_buff_settings(self) -> bool {
        self.shares_retail_12_api()
    }

    /// Retail, PTR and Forever use the supplied C_VignetteInfo model.
    pub const fn uses_vignette_info_model(self) -> bool {
        self.shares_retail_12_api()
    }

    /// Retail and Forever dispatch native MapCanvas pin map-change handlers.
    pub(crate) const fn uses_native_map_canvas_pin_refresh(self) -> bool {
        matches!(self, Self::Retail | Self::WowForever)
    }

    /// Retail and Forever use the generated tracked Mythic+ season-map rows.
    pub const fn uses_tracked_season_maps(self) -> bool {
        matches!(self, Self::Retail | Self::WowForever)
    }

    /// Color constants come from the client's GlobalColor rows. Wrath has no such
    /// table; its `FrameXML/Constants.lua` defines them.
    pub const fn publishes_global_color_rows(self) -> bool {
        !matches!(self, Self::Wrath)
    }

    /// Mists, Era and Anniversary run the `Blizzard_GlueXML/Classic` screens.
    /// Wrath has no glue UI.
    pub(crate) const fn has_classic_glue(self) -> bool {
        matches!(self, Self::Mists | Self::Era | Self::Anniversary)
    }

    /// Clients that take the tooltip rules of Mists 5.5.4 (clean room answer 195):
    /// VERIFIED for Mists, INFERRED for Era and Anniversary. Wrath was not examined.
    pub(crate) const fn follows_mists_tooltip_rules(self) -> bool {
        matches!(self, Self::Mists | Self::Era | Self::Anniversary)
    }

    /// Expansion that the client runs: wowless `LE_EXPANSION_LEVEL_CURRENT`.
    /// Wrath has no wowless product; 2 is the 3.3.5a expansion. Anniversary
    /// follows the loaded 1.15.9 data, not the live 2.5 client.
    pub const fn current_expansion_level(self) -> i32 {
        match self {
            Self::Retail | Self::Ptr => 11,
            Self::Mists => 4,
            Self::Wrath => 2,
            Self::Era | Self::Anniversary | Self::WowForever => 0,
        }
    }

    pub fn subdir(self) -> &'static str {
        match self {
            ClientProfile::Retail => "Retail",
            ClientProfile::Ptr => "Ptr",
            ClientProfile::Wrath => "Wrath",
            ClientProfile::Mists => "Mists",
            ClientProfile::Era => "Era",
            ClientProfile::Anniversary => "Anniversary",
            ClientProfile::WowForever => "WowForever",
        }
    }

    pub fn cache_subdir(self) -> &'static str {
        match self {
            ClientProfile::Retail => "retail",
            ClientProfile::Ptr => "ptr",
            ClientProfile::Wrath => "wrath",
            ClientProfile::Mists => "mists",
            ClientProfile::Era => "era",
            ClientProfile::Anniversary => "anniversary",
            ClientProfile::WowForever => "wowforever",
        }
    }

    pub const ALL: [ClientProfile; 7] = [
        ClientProfile::Retail,
        ClientProfile::Ptr,
        ClientProfile::Wrath,
        ClientProfile::Mists,
        ClientProfile::Era,
        ClientProfile::Anniversary,
        ClientProfile::WowForever,
    ];

    pub const fn interface_version(self) -> u32 {
        match self {
            ClientProfile::Retail => RETAIL_API_INTERFACE_VERSION,
            ClientProfile::Ptr => 120107,
            ClientProfile::Wrath => 30300,
            ClientProfile::Mists => 50504,
            ClientProfile::Era | ClientProfile::Anniversary => 11509,
            ClientProfile::WowForever => 16001,
        }
    }
}

#[cfg(all(
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    not(feature = "client-ptr"),
    feature = "profile-retail",
    not(feature = "client-wowforever"),
))]
pub const ACTIVE: ClientProfile = ClientProfile::Retail;

/// True exactly when the `client-retail` feature gate is on: the
/// current Retail epoch bundle. Historical Retail builds
/// (`profile-retail` with e.g. `retail-12-0-0`, no `client-retail`)
/// keep the base (non-Retail) behavior gated on this predicate.
pub const fn is_retail_profile() -> bool {
    cfg!(feature = "client-retail")
}

#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-ptr",
    not(feature = "client-wowforever"),
))]
pub const ACTIVE: ClientProfile = ClientProfile::Ptr;

#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-wrath",
    not(feature = "client-wowforever"),
))]
pub const ACTIVE: ClientProfile = ClientProfile::Wrath;

#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-mists",
    not(feature = "client-wowforever"),
))]
pub const ACTIVE: ClientProfile = ClientProfile::Mists;

#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-anniversary"),
    feature = "client-era",
    not(feature = "client-wowforever"),
))]
pub const ACTIVE: ClientProfile = ClientProfile::Era;

#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    feature = "client-anniversary",
    not(feature = "client-wowforever"),
))]
pub const ACTIVE: ClientProfile = ClientProfile::Anniversary;

#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-wowforever",
))]
pub const ACTIVE: ClientProfile = ClientProfile::WowForever;

#[cfg(any(
    all(feature = "profile-retail", feature = "client-wrath"),
    all(feature = "profile-retail", feature = "client-mists"),
    all(feature = "profile-retail", feature = "client-era"),
    all(feature = "profile-retail", feature = "client-anniversary"),
    all(feature = "profile-retail", feature = "client-ptr"),
    all(feature = "client-ptr", feature = "client-wrath"),
    all(feature = "client-ptr", feature = "client-mists"),
    all(feature = "client-ptr", feature = "client-era"),
    all(feature = "client-ptr", feature = "client-anniversary"),
    all(feature = "client-wrath", feature = "client-mists"),
    all(feature = "client-wrath", feature = "client-era"),
    all(feature = "client-wrath", feature = "client-anniversary"),
    all(feature = "client-mists", feature = "client-era"),
    all(feature = "client-mists", feature = "client-anniversary"),
    all(feature = "client-era", feature = "client-anniversary"),
    all(
        feature = "client-wowforever",
        any(
            feature = "profile-retail",
            feature = "client-ptr",
            feature = "client-wrath",
            feature = "client-mists",
            feature = "client-era",
            feature = "client-anniversary"
        )
    ),
))]
compile_error!(
    "Exactly one profile marker must be enabled: profile-retail (normally via client-retail), client-ptr, client-wrath, client-mists, client-era, client-anniversary, or client-wowforever"
);

#[cfg(not(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever",
)))]
compile_error!(
    "Exactly one profile marker must be enabled: profile-retail (normally via client-retail), client-ptr, client-wrath, client-mists, client-era, client-anniversary, or client-wowforever"
);

#[cfg(all(feature = "client-ptr", not(feature = "retail-12-1-5")))]
compile_error!("client-ptr must enable the retail-12-1-5 API epoch");

#[cfg(all(
    any(
        feature = "retail-12-0-0",
        feature = "retail-12-0-5",
        feature = "retail-12-0-7",
        feature = "retail-12-1-0",
        feature = "retail-12-1-5"
    ),
    not(any(feature = "profile-retail", feature = "client-ptr"))
))]
compile_error!("retail API epoch features require profile-retail or client-ptr");

/// Path to the AddOns directory for the active profile.
///
/// Prefer a completed cache-managed Blizzard UI source tree for every client
/// profile, otherwise return the profile-scoped default cache path so startup
/// can sync it from the profile's configured source.
pub fn blizzard_ui_addons_dir() -> PathBuf {
    blizzard_ui_addons_dir_under_with_cache(
        &PathBuf::from(env!("WOW_UI_SIM_SOURCE_ROOT")),
        crate::blizzard_ui_sync::cached_blizzard_ui_addons_path(),
    )
}

/// Absolute path to the AddOns directory for the active profile, anchored at `root`.
///
/// Tests typically pass `Path::new(env!("WOW_UI_SIM_SOURCE_ROOT"))` so the path resolves
/// regardless of the test's current working directory.
pub fn blizzard_ui_addons_dir_under(root: &Path) -> PathBuf {
    blizzard_ui_addons_dir_under_with_cache(
        root,
        crate::blizzard_ui_sync::cached_blizzard_ui_addons_path(),
    )
}

fn blizzard_ui_addons_dir_under_with_cache(root: &Path, cache_path: Option<PathBuf>) -> PathBuf {
    if let Some(cache_path) = cache_path {
        return cache_path;
    }

    crate::blizzard_ui_sync::default_cache_addons_path().unwrap_or_else(|_| {
        root.join(".cache/wow-ui-sim/blizzard-ui")
            .join(ACTIVE.cache_subdir())
            .join("AddOns")
    })
}

/// Path to the FrameXML.toc under the active profile, if it exists on disk.
///
/// Wrath ships its UI as a flat `Interface/FrameXML/` tree alongside `Interface/AddOns/`;
/// retail and mists collapsed FrameXML into `Blizzard_*` addons and have no top-level
/// FrameXML directory. Callers use this to load a synthetic "FrameXML" addon before
/// the regular Blizzard_* discovery pass.
pub fn blizzard_ui_framexml_toc() -> Option<PathBuf> {
    let addons_dir = blizzard_ui_addons_dir();
    [
        addons_dir.join("FrameXML").join("FrameXML.toc"),
        addons_dir
            .parent()
            .unwrap_or(&addons_dir)
            .join("FrameXML")
            .join("FrameXML.toc"),
    ]
    .into_iter()
    .find(|toc| toc.exists())
}

#[cfg(test)]
#[cfg_attr(not(feature = "client-mists"), allow(unused_imports))]
mod tests {
    use super::*;

    #[test]
    fn retail_api_epoch_maps_to_interface_versions() {
        let expected = [
            (RetailApiEpoch::Retail12_0_0, 120000),
            (RetailApiEpoch::Retail12_0_5, 120005),
            (RetailApiEpoch::Retail12_0_7, 120007),
            (RetailApiEpoch::Retail12_1_0, 120100),
            (RetailApiEpoch::Retail12_1_5, 120105),
        ];

        for (epoch, interface_version) in expected {
            assert_eq!(epoch.interface_version(), interface_version);
        }
    }

    /// The bundled addons ship with the simulator, so their TOCs list every
    /// interface number it can report; the loader requires an exact match.
    /// The identity in this module must match the Blizzard UI that is loaded.
    #[test]
    fn client_identity_matches_blizzard_ui_cache_provenance() {
        let addons = crate::blizzard_ui_sync::default_cache_addons_path().unwrap();
        let provenance =
            std::fs::read_to_string(addons.join(".wow-ui-sim-blizzard-ui-provenance")).unwrap();
        let cached = provenance
            .lines()
            .find_map(|line| line.strip_prefix("version="));
        let (version, build) = client_identity().unwrap();
        if ACTIVE == ClientProfile::Wrath {
            assert_eq!(cached, None, "Wrath records only a Gethe revision");
            assert_eq!((version.as_str(), build.as_str()), ("3.3.5", "12340"));
        } else {
            assert_eq!(cached, Some(format!("{version}.{build}").as_str()));
        }
    }

    #[cfg(not(modern_retail_api))]
    #[test]
    fn classic_player_cap_is_the_cap_of_the_running_expansion() {
        let running = (ACTIVE.current_expansion_level(), DEFAULT_MAX_PLAYER_LEVEL);
        assert!(EXPANSION_LEVEL_CAPS.contains(&running), "{running:?}");
    }

    #[test]
    fn each_client_runs_its_own_expansion() {
        let levels = ClientProfile::ALL.map(ClientProfile::current_expansion_level);
        assert_eq!(levels, [11, 11, 2, 4, 0, 0, 0]);
    }

    #[test]
    fn bundled_addon_tocs_list_every_client_interface_version() {
        let addons = Path::new(env!("WOW_UI_SIM_SOURCE_ROOT")).join("Interface/AddOns");
        let profiles = ClientProfile::ALL.map(ClientProfile::interface_version);
        let epochs = RetailApiEpoch::ALL.map(RetailApiEpoch::interface_version);
        for name in ["Admin", "SimCommands", "TestFramework"] {
            let path = addons.join(name).join(format!("{name}.toc"));
            let toc = crate::toc::TocFile::from_file(&path).expect("read bundled TOC");
            let listed = toc.interface_versions();
            let missing: Vec<_> = profiles
                .iter()
                .chain(&epochs)
                .chain([&ACTIVE_INTERFACE_VERSION])
                .filter(|version| !listed.contains(version))
                .collect();
            assert!(missing.is_empty(), "{name}.toc lacks {missing:?}");
        }
    }

    #[test]
    #[cfg(all(
        feature = "profile-retail",
        feature = "retail-12-0-0",
        not(feature = "retail-12-0-5"),
        not(feature = "retail-12-0-7"),
        not(feature = "retail-12-1-0"),
    ))]
    fn historical_retail_profile_uses_12_0_0_epoch() {
        assert_eq!(ACTIVE, ClientProfile::Retail);
        assert_eq!(ACTIVE.cache_subdir(), "retail");
        assert_eq!(ACTIVE.interface_version(), 120000);
    }

    #[test]
    #[cfg(feature = "client-retail")]
    fn retail_client_points_at_current_retail_api_epoch() {
        assert_eq!(ACTIVE, ClientProfile::Retail);
        assert_eq!(ACTIVE_INTERFACE_VERSION, 120105);
        assert!(cfg!(feature = "retail-12-1-5"));
    }

    #[test]
    #[cfg(all(
        feature = "profile-retail",
        feature = "retail-12-1-0",
        not(feature = "retail-12-1-5")
    ))]
    fn retail_client_can_point_at_patch_12_1_0_api_epoch() {
        assert_eq!(ACTIVE, ClientProfile::Retail);
        assert_eq!(ACTIVE_INTERFACE_VERSION, 120100);
        assert_eq!(RETAIL_API_INTERFACE_VERSION, 120100);
    }

    #[test]
    #[cfg(feature = "client-ptr")]
    fn ptr_client_points_at_patch_12_1_5_api_epoch() {
        assert!(cfg!(feature = "retail-12-0-7"));
        assert!(cfg!(feature = "retail-12-1-0"));
        assert!(cfg!(feature = "retail-12-1-5"));
        assert_eq!(RETAIL_API_INTERFACE_VERSION, 120105);
        assert_eq!(ACTIVE_INTERFACE_VERSION, 120107);
    }

    #[test]
    #[cfg(feature = "client-mists")]
    fn mists_prefers_completed_cache_over_default_cache_path() {
        let root = tempfile::tempdir().expect("tempdir");
        let cache_path = root.path().join("cache/blizzard-ui/mists/AddOns");
        let resolved =
            blizzard_ui_addons_dir_under_with_cache(root.path(), Some(cache_path.clone()));

        assert_eq!(resolved, cache_path);
    }

    #[test]
    fn missing_cache_resolves_to_profile_scoped_cache_path() {
        let root = tempfile::tempdir().expect("tempdir");
        let resolved = blizzard_ui_addons_dir_under_with_cache(root.path(), None);

        assert!(
            resolved.ends_with(Path::new(ACTIVE.cache_subdir()).join("AddOns")),
            "Blizzard UI fallback path should be profile-scoped cache AddOns root, got {}",
            resolved.display()
        );
    }

    #[test]
    #[cfg(feature = "client-retail")]
    fn retail_interface_matches_current_live_build() {
        assert_eq!(ClientProfile::Retail.interface_version(), 120105);
    }

    #[test]
    #[cfg(feature = "client-ptr")]
    fn ptr_uses_12_1_interface_and_cache_scope() {
        assert_eq!(ACTIVE, ClientProfile::Ptr);
        assert_eq!(ACTIVE.interface_version(), 120107);
        assert_eq!(ACTIVE.cache_subdir(), "ptr");
    }

    #[cfg(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-mists"
    ))]
    mod classic_tables {
        use super::*;

        /// Each Classic table records the build of its client's UI files, in its
        /// path or in its text (header or provenance file).
        #[test]
        fn classic_tables_record_the_client_build() {
            let root = Path::new(env!("WOW_UI_SIM_SOURCE_ROOT"));
            // Anniversary reads the Era tables.
            let client = if cfg!(feature = "client-mists") {
                "mists"
            } else {
                "era"
            };
            let mut recorded = Vec::new();
            for dir in ["data", "crates/sim-data-profile/data"] {
                collect_recorded_builds(root, &root.join(dir), client, &mut recorded);
            }
            assert!(!recorded.is_empty(), "no {client} table records a build");
            recorded.retain(|(_, build)| build != CLIENT_BUILD);
            assert!(
                recorded.is_empty(),
                "not build {CLIENT_BUILD}: {recorded:?}"
            );
        }

        fn collect_recorded_builds(
            root: &Path,
            dir: &Path,
            client: &str,
            recorded: &mut Vec<(PathBuf, String)>,
        ) {
            for entry in std::fs::read_dir(dir).expect("data directory") {
                let path = entry.expect("data directory entry").path();
                if path.is_dir() {
                    collect_recorded_builds(root, &path, client, recorded);
                    continue;
                }
                let file = path.strip_prefix(root).expect("path under the source root");
                let name = file.to_string_lossy();
                if name.split(['/', '_', '.', '-']).any(|part| part == client) {
                    let builds = recorded_builds(root, file);
                    recorded.extend(builds.into_iter().map(|build| (file.into(), build)));
                }
            }
        }

        /// Builds of `CLIENT_VERSION` in the path and text of one file.
        fn recorded_builds(root: &Path, file: &Path) -> Vec<String> {
            let mut record = file.to_string_lossy().into_owned();
            // CSV and binary tables record their build in the path and provenance file.
            if !file.extension().is_some_and(|e| e == "csv" || e == "bin") {
                record += &std::fs::read_to_string(root.join(file)).expect("text table");
            }
            record
                .split(&format!("{CLIENT_VERSION}."))
                .skip(1)
                .map(|rest| {
                    rest.chars()
                        .take_while(char::is_ascii_digit)
                        .collect::<String>()
                })
                .filter(|build| !build.is_empty())
                .collect()
        }
    }
}
