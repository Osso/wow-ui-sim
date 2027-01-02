//! `C_BarberShop` sim-state types.
//!
//! Backs the surface read by `Blizzard_BarbershopUI`. The addon's
//! `BarberShopMixin:OnShow` reads `current_character` and dispatches a
//! body-type button per `Enum.UnitSex` value; `UpdateCharCustomizationFrame`
//! short-circuits when `available_customizations` is `None` so tests
//! that don't seed customizations still exercise the open/close flow.

use std::collections::{HashMap, HashSet};

/// Bits of `Enum.ChrModelFeatureFlags`.
pub const FEATURE_SUMMONS: i32 = 1;
pub const FEATURE_FORMS: i32 = 2;
pub const FEATURE_PLAYERS: i32 = 64;

/// Mirrors `PlayerInfoCharacterData` from
/// `vendor/wow-ui-source/.../PlayerInfoSharedDocumentation.lua` —
/// `Blizzard_BarbershopUI:UpdateSex` reads `.sex` and forwards the whole
/// table to `CharCustomizeFrame:SetSelectedData`.
#[derive(Clone, Debug, Default)]
pub struct BarberShopCharacterData {
    pub name: String,
    pub file_name: String,
    pub alternate_form_race: Option<BarberShopAlternateFormRace>,
    pub create_screen_icon_atlas: String,
    /// `Enum.UnitSex` value. The addon iterates `{Male, Female}` body-type
    /// buttons and compares each against this field to mark the active one.
    pub sex: i32,
}

/// `CharacterAlternateFormData` — shape `currentCharacterData.alternateFormRaceData`.
/// Driven by races with druid/worgen-style alt forms (Mechagnome, Worgen, etc.).
#[derive(Clone, Debug, Default)]
pub struct BarberShopAlternateFormRace {
    pub race_id: i32,
    pub name: String,
    pub file_name: String,
    pub create_screen_icon_atlas: String,
}

/// One customization category row (Hair, Face, Skin, etc.) returned by
/// `GetAvailableCustomizations`. The addon hands the list straight to
/// `CharCustomizeFrame:SetCustomizations`, so tests only need a name +
/// option list to exercise the round-trip.
#[derive(Clone, Debug, Default)]
pub struct BarberShopCategory {
    pub name: String,
    pub options: Vec<BarberShopOption>,
}

/// One customization option (Hair Style, Skin Color, etc.) inside a
/// category. Tests assert on `option_id` to verify the table builder
/// preserves identity across the Lua boundary.
#[derive(Clone, Debug, Default)]
pub struct BarberShopOption {
    pub option_id: i32,
    pub name: String,
    pub current_choice_id: Option<i32>,
}

/// `C_BarberShop` backing state. Defaults reflect a freshly-opened
/// barber shop with no customization data loaded — `GetAvailableCustomizations`
/// returns nil so the addon's "no character component set up" branch
/// (Blizzard_BarberShopUI.lua:130) takes over until tests seed data.
#[derive(Clone, Debug, Default)]
pub struct BarberShopState {
    /// `Enum.ChrModelFeatureFlags` bitmask. `HasCustomizationFeature`
    /// returns `(feature_flags & arg) != 0`. VERIFIED (answer 696): the server
    /// message that opens the barber gives this mask. The UI starts with `ordinary_chair`.
    pub feature_flags: i32,
    /// Currently-edited character snapshot. `None` makes
    /// `GetCurrentCharacterData` return nil and the body-type row stays
    /// empty (the addon only iterates `Enum.UnitSex` when this is set).
    pub current_character: Option<BarberShopCharacterData>,
    /// Whether `IsViewingAlteredForm` reports true. Druid/worgen alt-form
    /// branch in `CharCustomizeFrame:SetSelectedData`.
    pub viewing_altered_form: bool,
    /// `GetViewingChrModel` return — the addon hides `BodyTypes` when
    /// non-nil because mount/dynaflight customization owns the camera.
    /// A shapeshift form sets its model here.
    pub viewing_chr_model: Option<i32>,
    /// Customization category rows from the host. `None` selects the client
    /// catalog for `current_character` on Retail, PTR and Forever, and returns
    /// no values without a character or on another client.
    pub available_customizations: Option<Vec<BarberShopCategory>>,
    /// Shown choices keyed by `optionID`, the applied ones included. Mutated by
    /// `SetCustomizationChoice`.
    pub choices: HashMap<i32, i32>,
    /// `choices` at the last `ApplyCustomizationChoices`. Cancel, Reset and the end of
    /// the visit go back to them.
    pub applied_choices: HashMap<i32, i32>,
    /// The previewed option and choice, with `choices` before the preview.
    /// A preview writes `choices`; `ClearPreviewChoices` restores them.
    pub preview: Option<((i32, i32), HashMap<i32, i32>)>,
    /// Whether `HasAnyChanges` reports true. `SetCustomizationChoice`
    /// flips it on; `ApplyCustomizationChoices` / `ResetCustomizationChoices`
    /// flip it off. Drives the Accept/Reset button enable state.
    pub has_changes: bool,
    /// Current camera zoom level returned by `GetCurrentCameraZoom`.
    pub camera_zoom: f32,
    /// Camera distance offset, written by `SetCameraDistanceOffset`.
    /// Test-observable; the addon doesn't read it back.
    pub camera_distance_offset: f32,
    /// Whether the previewed character model is shown dressed. Mirrors
    /// `SetModelDressState`'s argument. Test-observable only.
    pub model_dressed: bool,
    /// Choices that are not new: `SaveSeenChoices` moves `marked_choices` here. `seen_choices.rs` keeps them
    /// after a restart.
    pub seen_choices: HashSet<i32>,
    /// Choices that the Mark functions of the barber and of character creation marked.
    pub marked_choices: HashSet<i32>,
    /// Classic and Wrath chair attributes: hair style, hair color, facial hair.
    pub classic_styles: [BarberStyleRing; 3],
    /// `Enum.UnitSex` previewed in the Classic chair; `None` is the worn body.
    pub selected_sex: Option<i32>,
}

/// One Classic barber-chair attribute: the worn style and the previewed one.
#[derive(Clone, Copy, Debug)]
pub struct BarberStyleRing {
    /// INFERRED: the real count comes from client data that is not modeled.
    pub count: u32,
    pub worn: u32,
    pub selected: u32,
}

impl Default for BarberStyleRing {
    fn default() -> Self {
        Self {
            count: 4,
            worn: 0,
            selected: 0,
        }
    }
}

impl BarberShopState {
    /// INFERRED: the mask of an ordinary chair is Summons, Forms and Players. Such a chair shows
    /// forms, and only the button of Players clears a viewed form in the stock UI.
    pub(crate) fn ordinary_chair() -> Self {
        Self {
            feature_flags: FEATURE_SUMMONS | FEATURE_FORMS | FEATURE_PLAYERS,
            ..Self::default()
        }
    }

    pub(crate) fn save_marked_choices(&mut self) {
        let marked = std::mem::take(&mut self.marked_choices);
        self.seen_choices.extend(marked);
    }

    pub fn restore_preview(&mut self) {
        if let Some((_, choices)) = self.preview.take() {
            self.choices = choices;
        }
    }

    /// Move one attribute to its neighbouring style, wrapping at both ends.
    pub fn cycle_style(&mut self, ring: usize, backward: bool) {
        let Some(style) = self.classic_styles.get_mut(ring) else {
            return;
        };
        let count = style.count.max(1);
        let step = if backward { count - 1 } else { 1 };
        style.selected = (style.selected + step) % count;
    }

    pub fn changed_styles(&self) -> u32 {
        let changed = self.classic_styles.iter();
        changed.filter(|style| style.selected != style.worn).count() as u32
    }

    /// Drop everything that was not applied.
    pub fn discard(&mut self) {
        self.choices = self.applied_choices.clone();
        self.preview = None;
        self.has_changes = false;
        self.discard_styles();
    }

    /// Keep what is shown, for Apply.
    pub fn keep(&mut self) {
        self.applied_choices = self.choices.clone();
        self.preview = None;
        self.has_changes = false;
        self.keep_styles();
    }

    fn discard_styles(&mut self) {
        for style in &mut self.classic_styles {
            style.selected = style.worn;
        }
        self.selected_sex = None;
    }

    fn keep_styles(&mut self) {
        for style in &mut self.classic_styles {
            style.worn = style.selected;
        }
    }
}
