//! Font management using cosmic-text.
//!
//! Loads WoW TTF fonts into a cosmic-text FontSystem for text shaping,
//! measurement, and glyph rasterization. Provides mapping from WoW font
//! paths (e.g. `Fonts\\FRIZQT__.TTF`) to fontdb family names.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use cosmic_text::fontdb;
use cosmic_text::skrifa::{MetadataProvider, raw::FontRef};

use crate::render::indented_wrap::{Wrap, drawn_line_count, placed_runs, shape_tail, wrap_limit};
use crate::render::inline_layout::{InlineBlock, InlineLayoutSpec, InlineTextRun, lay_out_block};
use crate::render::known_faces::KnownFaces;
use crate::render::known_shapes::KnownShapes;
use crate::render::letter_steps::{LetterSteps, ShapeLimits, line_width};

/// WoW font path constants (as they appear in Lua/XML).
const WOW_FONT_FRIZ: &str = "Fonts\\FRIZQT__.TTF";
const WOW_FONT_ARIAL_NARROW: &str = "Fonts\\ARIALN.TTF";

/// Default WoW font (Friz Quadrata).
pub const DEFAULT_WOW_FONT: &str = WOW_FONT_FRIZ;

pub use crate::render::letter_steps::{TextFace, shadow_room};
pub(crate) use sim_render::font::spaced_text_height;
pub use sim_render::font::{
    FontPixels, LineMetrics, LineRule, baseline_offset, ceil_to_pixel, font_pixels, line_height,
    line_metrics, message_slot_pitch,
};

/// Font entry mapping a WoW path to a fontdb family name.
#[derive(Debug, Clone)]
struct FontEntry {
    family: String,
    /// Weight, style and stretch of the face a path names when it differs
    /// from a regular face (addon fonts ship bold or condensed files under
    /// the family of the regular one).
    face: Option<FaceStyle>,
}

/// Weight, style and stretch of a font face.
type FaceStyle = (fontdb::Weight, fontdb::Style, fontdb::Stretch);

struct WowFontFile {
    filename: &'static str,
    wow_paths: &'static [&'static str],
    #[cfg(feature = "casc")]
    encoding_key_hex: Option<&'static str>,
}

const WOW_FONT_FILES: &[WowFontFile] = &[
    WowFontFile {
        filename: "FRIZQT__.TTF",
        wow_paths: &[WOW_FONT_FRIZ, "Fonts\\frizqt__.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("DB472FF5CA74465BAA066021CD837645"),
    },
    WowFontFile {
        filename: "ARIALN.TTF",
        wow_paths: &[WOW_FONT_ARIAL_NARROW, "Fonts\\arialn.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("B118D76FD2E2BDA9AAB0118B508D0FB1"),
    },
    WowFontFile {
        filename: "FRIZQT___CYR.TTF",
        wow_paths: &["Fonts\\FRIZQT___CYR.TTF", "Fonts\\frizqt___cyr.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("78AEBA943ABCFF292438DA989CC1E728"),
    },
    WowFontFile {
        filename: "MORPHEUS.TTF",
        wow_paths: &["Fonts\\MORPHEUS.TTF", "Fonts\\MORPHEUS.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("81DFB1A8D2E8E5F88CC52B87184D1888"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "MORPHEUS_CYR.TTF",
        wow_paths: &["Fonts\\MORPHEUS_CYR.TTF", "Fonts\\MORPHEUS_CYR.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("6F7F97CE27CC21B3CE3FB7DEC042EF6F"),
    },
    WowFontFile {
        filename: "SKURRI.TTF",
        wow_paths: &["Fonts\\SKURRI.TTF", "Fonts\\skurri.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("71642D3EFE9972983D3B4C5265402E93"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "SKURRI_CYR.TTF",
        wow_paths: &["Fonts\\SKURRI_CYR.TTF"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("39512C75D1D6190C4318EB73365190E4"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "K_Pagetext.TTF",
        wow_paths: &["Fonts\\K_Pagetext.TTF", "Fonts\\K_Pagetext.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("68B4590641A67D22C60A9C764AA8F639"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "K_Damage.TTF",
        wow_paths: &["Fonts\\K_Damage.TTF", "Fonts\\K_Damage.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("267124985FE8E273FE9954DD59C57E2E"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "2002.TTF",
        wow_paths: &["Fonts\\2002.TTF", "Fonts\\2002.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("D578A1888E2E5A893FBC6E28439233C6"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "ARHei.ttf",
        wow_paths: &["Fonts\\ARHei.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("F622A11C55EE13A97DCEDD7D1E4CDBAD"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "ARKai_C.ttf",
        wow_paths: &["Fonts\\ARKai_C.ttf", "Fonts\\ARKai_C.TTF"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("B06A317EAF8BD5166331CA2796015B73"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "ARKai_T.ttf",
        wow_paths: &["Fonts\\ARKai_T.ttf", "Fonts\\ARKai_T.TTF"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("E2DFFF92C883E2A321CED396767E79DA"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "bHEI00M.TTF",
        wow_paths: &["Fonts\\bHEI00M.TTF"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("6AD9B2C4A54D15683700CEB6263DFE05"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "bHEI01B.TTF",
        wow_paths: &["Fonts\\bHEI01B.TTF"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("AEF77F819D6C1AB29C34B104BAFEC3AA"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "bKAI00M.TTF",
        wow_paths: &["Fonts\\bKAI00M.TTF", "Fonts\\bKAI00M.ttf"],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("1056AFA8FA4B3589FC2FD6869057D3AC"),
    },
    #[cfg(feature = "client-mists")]
    WowFontFile {
        filename: "blei00d.ttf",
        wow_paths: &[
            "Fonts\\blei00d.ttf",
            "Fonts\\blei00d.TTF",
            "Fonts\\BLEI00D.TTF",
        ],
        #[cfg(feature = "casc")]
        encoding_key_hex: Some("C0558AB41E6E62016686CF61AE0EC207"),
    },
];

/// Manages WoW fonts via cosmic-text.
///
/// Holds a `FontSystem` with only the WoW TTF fonts loaded (no system fonts),
/// a `SwashCache` for glyph rasterization, and a mapping from WoW font paths
/// to fontdb family names.
pub struct WowFontSystem {
    pub font_system: cosmic_text::FontSystem,
    pub swash_cache: cosmic_text::SwashCache,
    /// Map from normalized WoW font path (uppercase) to family name.
    font_map: HashMap<String, FontEntry>,
    /// Addon font paths that resolved to no readable font file.
    missing_addon_fonts: HashSet<String>,
    /// [`face_ascender_share`] of each face, read once.
    ascender_shares: HashMap<fontdb::ID, Option<f32>>,
    known_faces: KnownFaces,
    pub(crate) known_shapes: KnownShapes,
    pub(crate) letter_steps: LetterSteps,
}

impl std::fmt::Debug for WowFontSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WowFontSystem")
            .field("fonts", &self.font_map.keys().collect::<Vec<_>>())
            .finish()
    }
}

#[cfg(feature = "casc")]
use std::sync::OnceLock;

#[cfg(feature = "casc")]
static FONT_CASC_INITIALIZED: OnceLock<bool> = OnceLock::new();
#[cfg(feature = "casc")]
static FONT_CASC_RESOLUTION_CACHE: OnceLock<
    Option<asset_resolver::casc_cache::CascResolutionCache>,
> = OnceLock::new();
#[cfg(feature = "casc")]
static FONT_CASC_READER: OnceLock<Option<CascFontReader>> = OnceLock::new();

#[cfg(feature = "casc")]
struct CascFontReader {
    install: cascette_client_storage::Installation,
    resolver: cascette_client_storage::resolver::ContentResolver,
}

#[cfg(feature = "casc")]
fn casc_enabled() -> bool {
    *FONT_CASC_INITIALIZED.get_or_init(|| {
        // Opt-out: WOW_SIM_CASC=0 disables. Anything else (or unset) enables.
        if std::env::var("WOW_SIM_CASC").ok().as_deref() == Some("0") {
            return false;
        }
        // Require a discoverable WoW install, otherwise no point trying.
        asset_resolver::wow_install_path().is_some()
    })
}

#[cfg(feature = "casc")]
fn try_casc_font_bytes(font_file: &WowFontFile) -> Option<Vec<u8>> {
    if !casc_enabled() {
        return None;
    }
    if let Some(bytes) = read_cached_font_bytes(font_file.filename) {
        return Some(bytes);
    }
    if let Some(encoding_key_hex) = font_file.encoding_key_hex {
        if let Some(bytes) = try_casc_font_bytes_by_encoding_key(encoding_key_hex) {
            write_cached_font_bytes(font_file.filename, &bytes);
            return Some(bytes);
        }
    }

    let path = format!("Fonts/{}", font_file.filename);
    if let Some(bytes) = try_casc_font_bytes_by_path(&path) {
        write_cached_font_bytes(font_file.filename, &bytes);
        return Some(bytes);
    }

    let resolver = crate::asset_resolver_config::resolver();
    let fdid =
        crate::limited_listfile::lookup_path(&path).or_else(|| resolver.lookup_path(&path))?;
    if !casc_resolution_contains_fdid(fdid) {
        return None;
    }
    let bytes = resolver.resolve_bytes(fdid)?;
    write_cached_font_bytes(font_file.filename, &bytes);
    Some(bytes)
}

#[cfg(feature = "casc")]
fn read_cached_font_bytes(filename: &str) -> Option<Vec<u8>> {
    std::fs::read(font_cache_path(filename)?).ok()
}

#[cfg(feature = "casc")]
fn write_cached_font_bytes(filename: &str, bytes: &[u8]) {
    let Some(path) = font_cache_path(filename) else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_ok() {
        let _ = std::fs::write(path, bytes);
    }
}

#[cfg(feature = "casc")]
fn font_cache_path(filename: &str) -> Option<std::path::PathBuf> {
    Some(dirs::cache_dir()?.join("wow-ui-sim/fonts").join(filename))
}

#[cfg(feature = "casc")]
fn try_casc_font_bytes_by_encoding_key(encoding_key_hex: &str) -> Option<Vec<u8>> {
    let reader = FONT_CASC_READER
        .get_or_init(init_casc_font_reader)
        .as_ref()?;
    let encoding_key = encoding_key_from_hex(encoding_key_hex)?;
    run_font_casc_async(reader.install.read_file_by_encoding_key(&encoding_key)).ok()
}

#[cfg(feature = "casc")]
fn try_casc_font_bytes_by_path(path: &str) -> Option<Vec<u8>> {
    let reader = FONT_CASC_READER
        .get_or_init(init_casc_font_reader)
        .as_ref()?;
    reader.read_path(path)
}

#[cfg(feature = "casc")]
fn init_casc_font_reader() -> Option<CascFontReader> {
    crate::logging::eprintln_elapsed("[Startup] font CASC reader init begin");
    let total_start = std::time::Instant::now();
    let install_root = asset_resolver::wow_install_path()?;
    let data_path = asset_resolver::wow_data_path()?;
    let casc_dir = asset_resolver::casc_resolver::casc_cache_dir_for_install(install_root).ok()?;

    let root_data = timed_font_phase("font CASC root.bin read", || {
        std::fs::read(casc_dir.join("root.bin"))
    })
    .ok()?;
    let encoding_data = timed_font_phase("font CASC encoding.bin read", || {
        std::fs::read(casc_dir.join("encoding.bin"))
    })
    .ok()?;

    let resolver = timed_font_phase("font CASC resolver built", || {
        build_font_casc_resolver(&root_data, &encoding_data)
    })?;

    let install = timed_font_phase("font CASC installation opened", || {
        cascette_client_storage::Installation::open(data_path)
    })
    .ok()?;
    timed_font_phase("font CASC installation initialized", || {
        run_font_casc_async(install.initialize())
    })
    .ok()?;

    crate::logging::eprintln_elapsed(&format!(
        "[Startup] font CASC reader init complete in {:.2?}",
        total_start.elapsed()
    ));
    Some(CascFontReader { install, resolver })
}

#[cfg(feature = "casc")]
fn build_font_casc_resolver(
    root_data: &[u8],
    encoding_data: &[u8],
) -> Option<cascette_client_storage::resolver::ContentResolver> {
    let resolver = cascette_client_storage::resolver::ContentResolver::new();
    resolver.load_root_file(root_data).ok()?;
    resolver.load_encoding_file(encoding_data).ok()?;
    Some(resolver)
}

#[cfg(feature = "casc")]
impl CascFontReader {
    fn read_path(&self, path: &str) -> Option<Vec<u8>> {
        font_path_candidates(path).find_map(|candidate| self.read_exact_path(&candidate))
    }

    fn read_exact_path(&self, path: &str) -> Option<Vec<u8>> {
        let encoding_key = self.resolver.resolve_path_to_encoding(path)?;
        run_font_casc_async(self.install.read_file_by_encoding_key(&encoding_key)).ok()
    }
}

#[cfg(feature = "casc")]
fn font_path_candidates(path: &str) -> impl Iterator<Item = String> + '_ {
    let slash_path = path.replace('\\', "/");
    let backslash_path = slash_path.replace('/', "\\");
    [slash_path, backslash_path].into_iter()
}

#[cfg(feature = "casc")]
fn run_font_casc_async<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("font CASC runtime")
        .block_on(future)
}

#[cfg(feature = "casc")]
fn encoding_key_from_hex(hex: &str) -> Option<cascette_crypto::EncodingKey> {
    let bytes = parse_hex_16(hex)?;
    Some(cascette_crypto::EncodingKey::from_bytes(bytes))
}

#[cfg(feature = "casc")]
fn parse_hex_16(hex: &str) -> Option<[u8; 16]> {
    if hex.len() != 32 {
        return None;
    }

    let mut bytes = [0u8; 16];
    for (index, byte) in bytes.iter_mut().enumerate() {
        let start = index * 2;
        *byte = u8::from_str_radix(&hex[start..start + 2], 16).ok()?;
    }
    Some(bytes)
}

#[cfg(feature = "casc")]
fn casc_resolution_contains_fdid(fdid: u32) -> bool {
    FONT_CASC_RESOLUTION_CACHE
        .get_or_init(|| {
            let install = asset_resolver::wow_install_path()?;
            asset_resolver::casc_resolver::open_resolution_cache_for_install(install).ok()
        })
        .as_ref()
        .is_some_and(|cache| cache.resolve_fdid(fdid).is_some())
}

#[cfg(not(feature = "casc"))]
fn try_casc_font_bytes(_font_file: &WowFontFile) -> Option<Vec<u8>> {
    None
}

fn extent_wrap(wrap_width: Option<f32>, glyph_wrap: bool) -> cosmic_text::Wrap {
    match wrap_width {
        Some(_) if glyph_wrap => cosmic_text::Wrap::WordOrGlyph,
        Some(_) => cosmic_text::Wrap::Word,
        None => cosmic_text::Wrap::None,
    }
}

impl WowFontSystem {
    /// Create a new font system with WoW fonts loaded from CASC (or system fallback).
    pub fn new() -> Self {
        Self::new_with_options(true)
    }

    /// Create a font system without opening CASC.
    ///
    /// Non-rendering commands use this to avoid paying CASC startup cost when
    /// they only need text metrics good enough for Lua-side layout.
    pub fn new_without_casc() -> Self {
        Self::new_with_options(false)
    }

    fn new_with_options(load_casc_fonts: bool) -> Self {
        crate::logging::eprintln_elapsed(&format!(
            "[Startup] WowFontSystem::new begin casc={load_casc_fonts}"
        ));
        let total_start = std::time::Instant::now();
        let mut db = fontdb::Database::new();
        let mut font_map = HashMap::new();

        if load_casc_fonts {
            load_wow_fonts(&mut db, &mut font_map);
        }
        if font_map.is_empty() {
            timed_font_phase("font system fallback loaded", || {
                let pinned = std::env::var_os("WOW_SIM_FALLBACK_FONT").map(PathBuf::from);
                load_system_font_fallback(&mut db, &mut font_map, pinned.as_deref())
            });
        }

        if font_map.is_empty() {
            timed_font_phase("system fonts loaded", || db.load_system_fonts());
        }

        let font_system = timed_font_phase("cosmic font system built", || {
            cosmic_text::FontSystem::new_with_locale_and_db("en-US".to_string(), db)
        });
        let swash_cache = timed_font_phase("swash cache created", cosmic_text::SwashCache::new);

        let result = Self {
            font_system,
            swash_cache,
            font_map,
            missing_addon_fonts: HashSet::new(),
            ascender_shares: HashMap::new(),
            known_faces: KnownFaces::default(),
            known_shapes: KnownShapes::default(),
            letter_steps: LetterSteps::default(),
        };
        crate::logging::eprintln_elapsed(&format!(
            "[Startup] WowFontSystem::new complete in {:.2?}",
            total_start.elapsed()
        ));
        result
    }

    /// Get the fontdb family name for a WoW font path.
    ///
    /// Falls back to the default WoW font (Friz Quadrata) if the path is
    /// unknown. Returns None only if no fonts were loaded at all.
    pub fn family_name(&self, wow_path: Option<&str>) -> Option<&str> {
        let key = normalize_wow_path(wow_path.unwrap_or(DEFAULT_WOW_FONT));
        if let Some(entry) = self.font_map.get(&key) {
            return Some(&entry.family);
        }
        // Fall back to default WoW font
        let default_key = normalize_wow_path(DEFAULT_WOW_FONT);
        self.font_map.get(&default_key).map(|e| e.family.as_str())
    }

    /// Create cosmic-text `Attrs` for a WoW font path.
    ///
    /// The returned `Attrs` borrows the family name from `self`, so it cannot
    /// be held across a `&mut self` call. For use with `Buffer::set_text`,
    /// prefer `attrs_owned()` which returns an `AttrsOwned`.
    pub fn attrs(&self, wow_path: Option<&str>) -> cosmic_text::Attrs<'_> {
        let face = wow_path
            .and_then(|path| self.font_map.get(&normalize_wow_path(path)))
            .and_then(|entry| entry.face);
        match (self.family_name(wow_path), face) {
            (Some(name), Some((weight, style, stretch))) => cosmic_text::Attrs::new()
                .family(cosmic_text::Family::Name(name))
                .weight(weight)
                .style(style)
                .stretch(stretch),
            (Some(name), None) => cosmic_text::Attrs::new().family(cosmic_text::Family::Name(name)),
            (None, _) => cosmic_text::Attrs::new(),
        }
    }

    /// Create an owned `AttrsOwned` for a WoW font path.
    ///
    /// Use this when you need to pass attrs to functions that also take
    /// `&mut font_system`, since `AttrsOwned` doesn't borrow from self.
    ///
    /// A font file shipped by an addon (`Interface\\AddOns\\...`) is loaded on
    /// first use, as the client does for `FontString:SetFont`.
    pub fn attrs_owned(&mut self, wow_path: Option<&str>) -> cosmic_text::AttrsOwned {
        if let Some(path) = wow_path {
            self.ensure_addon_font(path);
        }
        cosmic_text::AttrsOwned::new(&self.attrs(wow_path))
    }

    /// [`baseline_offset`] of the lines of `buffer` in the face of its font.
    pub fn line_baseline(&mut self, buffer: &cosmic_text::Buffer, rule: LineRule) -> Option<f32> {
        let face = self.face_id(&buffer.lines.first()?.attrs_list().defaults())?;
        let db = self.font_system.db();
        let share = *self
            .ascender_shares
            .entry(face)
            .or_insert_with(|| db.with_face_data(face, face_ascender_share).flatten());
        let share = share?;
        Some(baseline_offset(buffer.metrics().line_height, share, rule))
    }

    pub(crate) fn face_id(&mut self, attrs: &cosmic_text::Attrs<'_>) -> Option<fontdb::ID> {
        self.known_faces.face(self.font_system.db(), attrs)
    }

    /// Load the font file an addon path names into the font database.
    fn ensure_addon_font(&mut self, wow_path: &str) {
        self.ensure_addon_font_in(addon_font_roots(), wow_path);
    }

    /// `ensure_addon_font` with the AddOns directories to search.
    fn ensure_addon_font_in(&mut self, roots: &[PathBuf], wow_path: &str) {
        let key = normalize_wow_path(wow_path);
        if self.font_map.contains_key(&key) || self.missing_addon_fonts.contains(&key) {
            return;
        }
        let Some(relative) = addon_relative_font_path(wow_path) else {
            return;
        };
        let data = roots
            .iter()
            .find_map(|root| resolve_case_insensitive(root, &relative))
            .and_then(|file| std::fs::read(file).ok());
        if !data.is_some_and(|data| self.register_font(wow_path, data)) {
            tracing::warn!("Addon font {wow_path} not found, using the default font");
            self.missing_addon_fonts.insert(key);
        }
    }

    /// Use font file bytes for a WoW font path. Returns false for unreadable data.
    pub fn register_font(&mut self, wow_path: &str, data: Vec<u8>) -> bool {
        let Some((family, face)) = font_face_identity(&data) else {
            return false;
        };
        self.font_system.db_mut().load_font_data(data);
        self.known_faces.clear();
        self.known_shapes.clear();
        self.font_map
            .insert(normalize_wow_path(wow_path), FontEntry { family, face });
        true
    }

    /// Width of the widest explicit line, as `GetStringWidth` reports it: the steps
    /// of its letters and the width of the last one. The room of the outline
    /// and the shadow is only before the first line, the step from the line before in
    /// each later one (answers 214, 304 and 444).
    pub fn measure_text_width(&mut self, text: &str, face: &TextFace<'_>) -> f32 {
        use crate::render::inline_markup::measured_lines;
        if text.is_empty() {
            return 0.0;
        }
        let start = face.line_start();
        let widths = measured_lines(text).enumerate().map(|(index, line)| {
            let start = if index == 0 { start } else { 0.0 };
            start + self.measured_line_width(line, face)
        });
        widths.fold(0.0, f32::max)
    }

    /// The width of a line that follows the letter `before` its line break.
    fn measured_line_width(
        &mut self,
        (before, line): (Option<char>, &str),
        face: &TextFace<'_>,
    ) -> f32 {
        let step = before
            .zip(line.chars().next())
            .map_or(0.0, |(before, first)| {
                self.measure_text_advance((&before.to_string(), Some(first)), face)
            });
        step + self.measure_text_advance((line, None), face)
    }

    /// Width from the first letter of `text`, a part of one line, to `after`, the letter
    /// that follows on the same line. Without one the last letter has its end
    /// width, as before an icon.
    pub fn measure_text_advance(
        &mut self,
        (text, after): (&str, Option<char>),
        face: &TextFace<'_>,
    ) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let limits = ShapeLimits::wrapped(None);
        self.shape_text((text, after), face, limits)
            .and_then(|buffer| buffer.layout_runs().next().map(|run| run.line_w))
            .unwrap_or(0.0)
    }

    /// Width of the widest explicit line of text that may hold WoW escapes: colors and
    /// hyperlinks take no room, inline `|T`/`|A` icons take their width, as
    /// the client's `GetStringWidth` reports it.
    pub fn measure_markup_width(&mut self, text: &str, face: &TextFace<'_>) -> f32 {
        use crate::render::inline_markup::{has_inline_icons, widest_line_width};
        if !has_inline_icons(text) {
            let stripped = crate::render::strip_wow_markup(text);
            return self.measure_text_width(&stripped, face);
        }
        let measure = |before, piece: &str| self.measured_line_width((before, piece), face);
        widest_line_width(text, (face.icon_metrics(), face.line_start()), measure)
    }

    /// Height of text that may hold WoW escapes. Text with inline `|T`/`|A`
    /// icons has the height of the lines it is drawn in.
    pub fn measure_markup_height(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        wrap: impl Into<Wrap>,
        spacing: f32,
    ) -> f32 {
        if crate::render::inline_markup::has_inline_icons(text) {
            let breaks = cosmic_text::Wrap::WordOrGlyph;
            let lines = self.lay_out_markup(text, face, (wrap.into(), breaks));
            let spacing =
                line_metrics(face.size, spacing, face.rule).map_or(0.0, |line| line.spacing);
            return lines.map_or(0.0, |block| block.total_height(spacing));
        }
        let stripped = crate::render::strip_wow_markup(text);
        self.measure_text_height(&stripped, face, wrap, spacing)
    }

    /// The lines of text with inline icons. With a width they end where `breaks` permits;
    /// drawing uses `WordOrGlyph`.
    pub(crate) fn lay_out_markup(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        (wrap, breaks): (Wrap, cosmic_text::Wrap),
    ) -> Option<InlineBlock> {
        let width = wrap.width.filter(|width| *width > 0.0);
        let runs = [InlineTextRun {
            text,
            color: [1.0; 4],
        }];
        let spec = InlineLayoutSpec {
            runs: &runs,
            face: *face,
            wrap_width: width.unwrap_or(0.0),
            breaks: width.map_or(cosmic_text::Wrap::None, |_| breaks),
            max_lines: wrap.max_lines,
            indent: wrap.indent,
        };
        lay_out_block(self, &Default::default(), &spec)
    }

    /// Measure the pixel height of text, accounting for word wrapping.
    ///
    /// If the wrap width is Some and > 0, text wraps at that width.
    /// Returns the total height of all layout lines.
    pub fn measure_text_height(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        wrap: impl Into<Wrap>,
        spacing: f32,
    ) -> f32 {
        self.measure_text_layout(text, face, wrap, spacing).0
    }

    /// Width of the widest line when `text` breaks only between words at
    /// `wrap_width`, or only at its newlines without one. A word wider than
    /// `wrap_width` stays whole.
    pub(crate) fn widest_line_width(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        wrap_width: Option<f32>,
    ) -> f32 {
        self.line_extent(text, face, (wrap_width, false)).0
    }

    /// The widest line and the line count of `text` wrapped at `wrap_width`.
    /// With `glyph_wrap` a word wider than a line continues on the next one.
    pub(crate) fn line_extent(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        (wrap_width, glyph_wrap): (Option<f32>, bool),
    ) -> (f32, usize) {
        let limits = ShapeLimits {
            wrap: extent_wrap(wrap_width, glyph_wrap),
            ..ShapeLimits::wrapped(wrap_width.map(|width| wrap_limit(width, face)))
        };
        let Some(buffer) = self.shape_text((text, None), face, limits) else {
            return (0.0, 0);
        };
        let (widest, count) = buffer
            .layout_runs()
            .fold((0.0, 0), |(widest, count): (f32, usize), run| {
                (line_width(&run, &buffer).max(widest), count + 1)
            });
        (widest + face.line_start(), count)
    }

    /// The widest line of `text` wrapped at `width`, and the line count, as
    /// `GetWrappedWidth` measures it: a line has its spaces at the break, which drawing
    /// leaves out, and its last letter the step to the next line (answer 471).
    pub(crate) fn measured_extent(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        width: f32,
    ) -> (f32, usize) {
        let starts = self.measure_wrap_starts(text, face, width);
        let ends = starts.iter().skip(1).copied().chain([text.len()]);
        let widths = starts.iter().zip(ends).map(|(&start, end)| {
            let line = &text[start..end];
            match line.strip_suffix('\n') {
                Some(paragraph) => self.measure_text_advance((paragraph, None), face),
                None => self.measure_text_advance((line, text[end..].chars().next()), face),
            }
        });
        (widths.fold(0.0, f32::max) + face.line_start(), starts.len())
    }

    /// The widest line and the line count of `text` broken by letters at `width`, as
    /// the client measures text without word wrap: a line ends before the first letter
    /// that does not fit and keeps the spaces there (answer 471). INFERRED there: a
    /// region narrower than the first letter breaks nothing.
    pub(crate) fn letter_extent(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        width: f32,
    ) -> (f32, usize) {
        let Some(buffer) = self.shape_text((text, None), face, ShapeLimits::wrapped(None)) else {
            return (0.0, 0);
        };
        let limit = wrap_limit(width, face);
        let first = buffer.layout_runs().find_map(|run| run.glyphs.first());
        let breaks = first.is_some_and(|letter| letter.w <= limit);
        let (mut widest, mut count) = (0.0_f32, 0);
        for run in buffer.layout_runs() {
            count += 1;
            let mut line = 0.0;
            for glyph in run.glyphs {
                let is_space = &run.text[glyph.start..glyph.end] == " ";
                if breaks && line > 0.0 && !is_space && line + glyph.w > limit {
                    count += 1;
                    line = 0.0;
                }
                line += glyph.w;
                widest = widest.max(line);
            }
        }
        (widest + face.line_start(), count)
    }

    /// Byte starts of wrapped runs, for consumers that measure the resulting ranges.
    pub(crate) fn measure_wrap_starts(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        width: f32,
    ) -> Vec<usize> {
        let limits = ShapeLimits::wrapped(Some(wrap_limit(width, face)));
        let Some(buffer) = self.shape_text((text, None), face, limits) else {
            return Vec::new();
        };
        let paragraph_starts: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect();
        buffer
            .layout_runs()
            .map(|run| {
                let start = run.glyphs.iter().map(|glyph| glyph.start).min();
                paragraph_starts[run.line_i] + start.unwrap_or(0)
            })
            .collect()
    }

    /// The height of the lines `wrap` permits, and the number of wrapped lines.
    pub(crate) fn measure_text_layout(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        wrap: impl Into<Wrap>,
        spacing: f32,
    ) -> (f32, usize) {
        let Some(line) = line_metrics(face.size, spacing, face.rule) else {
            return (0.0, 0);
        };
        if text.is_empty() {
            return (0.0, 0);
        }
        let wrap = wrap.into();
        let mut line_ys = self.shaped_line_ys(text, face, wrap);
        let num_lines = line_ys.len();
        line_ys.truncate(drawn_line_count(num_lines, wrap.max_lines));
        // The same baseline span as glyph layout.
        let base_height = match (line_ys.first(), line_ys.last()) {
            (Some(first_y), Some(last_y)) => last_y - first_y + line.height,
            _ => line.height,
        };
        (
            spaced_text_height(base_height, line_ys.len(), line.spacing),
            num_lines,
        )
    }

    /// Baselines of the lines `text` draws with this wrap.
    fn shaped_line_ys(&mut self, text: &str, face: &TextFace<'_>, wrap: Wrap) -> Vec<f32> {
        let width = wrap.width.filter(|width| *width > 0.0);
        let limits = ShapeLimits::wrapped(width.map(|width| wrap_limit(width, face)));
        let Some(buffer) = self.shape_text((text, None), face, limits) else {
            return Vec::new();
        };
        let tail = shape_tail(self, &buffer, text, face, wrap.indent);
        let runs = placed_runs(&buffer, tail.as_ref());
        runs.iter().map(|&(_, line_y, _)| line_y).collect()
    }
}

impl Default for WowFontSystem {
    fn default() -> Self {
        Self::new()
    }
}

fn load_wow_font(
    font_file: &WowFontFile,
    db: &mut fontdb::Database,
    font_map: &mut HashMap<String, FontEntry>,
) {
    let Some(data) = try_casc_font_bytes(font_file) else {
        tracing::warn!("Font {} not found in CASC, skipping", font_file.filename);
        return;
    };

    let family_name = fontdb_family_name(&data).unwrap_or_else(|| font_file.filename.to_string());
    db.load_font_data(data);
    register_font_aliases(font_file.wow_paths, &family_name, font_map);

    tracing::debug!(
        "Registered font {} from CASC -> family '{}'",
        font_file.filename,
        family_name
    );
}

fn load_wow_fonts(db: &mut fontdb::Database, font_map: &mut HashMap<String, FontEntry>) {
    for font_file in WOW_FONT_FILES {
        timed_font_phase(&format!("font {} loaded", font_file.filename), || {
            load_wow_font(font_file, db, font_map)
        });
    }
}

fn timed_font_phase<T>(label: &str, action: impl FnOnce() -> T) -> T {
    let phase_start = std::time::Instant::now();
    let result = action();
    crate::logging::eprintln_elapsed(&format!(
        "[Startup] {label} in {:.2?}",
        phase_start.elapsed()
    ));
    result
}

/// Register one family for every WoW font path. `pinned` (from
/// WOW_SIM_FALLBACK_FONT) names a font file to use, so text measures and
/// renders the same on every machine; otherwise the first system face with
/// the basic Latin letters is used, which differs between operating systems.
fn load_system_font_fallback(
    db: &mut fontdb::Database,
    font_map: &mut HashMap<String, FontEntry>,
    pinned: Option<&Path>,
) {
    let pinned = pinned.and_then(|path| load_pinned_fallback_font(db, path));
    if pinned.is_none() {
        db.load_system_fonts();
    }
    let Some(family_name) = pinned.clone().or_else(|| first_latin_family_name(db)) else {
        tracing::warn!(
            "No CASC font and no system font with Latin letters available for text shaping"
        );
        return;
    };

    for font_file in WOW_FONT_FILES {
        register_font_aliases(font_file.wow_paths, &family_name, font_map);
    }

    let source = if pinned.is_some() { "pinned" } else { "system" };
    tracing::warn!("Using {source} font '{family_name}' as WoW font fallback");
}

/// Load the font file WOW_SIM_FALLBACK_FONT names and return its family.
fn load_pinned_fallback_font(db: &mut fontdb::Database, path: &Path) -> Option<String> {
    let identity = std::fs::read(path)
        .ok()
        .and_then(|data| fontdb_family_name(&data).map(|family| (family, data)));
    let Some((family, data)) = identity else {
        tracing::warn!(
            "WOW_SIM_FALLBACK_FONT {} is not a readable font, using system fonts",
            path.display()
        );
        return None;
    };
    db.load_font_data(data);
    Some(family)
}

/// The family of the first face that can draw text in WoW's letters. A symbol font cannot:
/// other fonts would then draw the letters, without the letter steps of the client.
fn first_latin_family_name(db: &fontdb::Database) -> Option<String> {
    db.faces()
        .find(|face| has_latin_letters(db, face.id))
        .and_then(|face| face.families.first())
        .map(|family| family.0.clone())
}

fn has_latin_letters(db: &fontdb::Database, face: fontdb::ID) -> bool {
    db.with_face_data(face, |data, index| {
        FontRef::from_index(data, index).is_ok_and(|font| {
            let letters = font.charmap();
            ('A'..='Z')
                .chain('a'..='z')
                .all(|letter| letters.map(letter).is_some())
        })
    })
    .unwrap_or(false)
}

fn register_font_aliases(
    wow_paths: &[&str],
    family_name: &str,
    font_map: &mut HashMap<String, FontEntry>,
) {
    let entry = FontEntry {
        family: family_name.to_string(),
        face: None,
    };

    for wow_path in wow_paths {
        let key = normalize_wow_path(wow_path);
        font_map.insert(key, entry.clone());
    }
}

/// Whether two WoW font paths name one file: case and slashes do not count.
pub(crate) fn same_font_file(a: &str, b: &str) -> bool {
    normalize_wow_path(a) == normalize_wow_path(b)
}

/// Normalize a WoW font path to uppercase with backslashes for map lookup.
fn normalize_wow_path(path: &str) -> String {
    path.replace('/', "\\").to_uppercase()
}

/// `Interface\\AddOns\\<Addon>\\...` as a path below the AddOns directory.
fn addon_relative_font_path(wow_path: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = wow_path
        .split(['\\', '/'])
        .filter(|part| !part.is_empty())
        .collect();
    let [interface, addons, rest @ ..] = parts.as_slice() else {
        return None;
    };
    if !interface.eq_ignore_ascii_case("interface")
        || !addons.eq_ignore_ascii_case("addons")
        || rest.is_empty()
        || rest.contains(&"..")
    {
        return None;
    }
    Some(rest.iter().collect())
}

/// Whether `wow_path` names a font file below `Interface\\AddOns` that no
/// AddOns directory holds. The client's `SetFont` rejects such a path with a
/// Lua error; Blizzard's own font paths are never checked here, as they come
/// from a WoW install the simulator may lack.
pub fn addon_font_file_missing(wow_path: &str) -> bool {
    addon_font_file_missing_in(addon_font_roots(), wow_path)
}

fn addon_font_file_missing_in(roots: &[PathBuf], wow_path: &str) -> bool {
    addon_relative_font_path(wow_path).is_some_and(|relative| {
        !roots
            .iter()
            .any(|root| resolve_case_insensitive(root, &relative).is_some())
    })
}

fn addon_font_roots() -> &'static [PathBuf] {
    static ROOTS: std::sync::OnceLock<Vec<PathBuf>> = std::sync::OnceLock::new();
    ROOTS.get_or_init(crate::paths::default_addons_paths)
}

/// Resolve each component of `relative` below `root` ignoring case, as on the
/// file systems the client runs on.
fn resolve_case_insensitive(root: &Path, relative: &Path) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    for part in relative.iter() {
        let candidate = path.join(part);
        path = if candidate.exists() {
            candidate
        } else {
            crate::paths::find_case_insensitive(&path, &part.to_string_lossy())?
        };
    }
    let root = root.canonicalize().ok()?;
    let path = path.canonicalize().ok()?;
    (path.starts_with(root) && path.is_file()).then_some(path)
}

/// ascender / (ascender + |descender|) of the values of the face, as FreeType
/// reads them from `hhea`.
fn face_ascender_share(data: &[u8], index: u32) -> Option<f32> {
    use cosmic_text::skrifa::raw::{FontRef, TableProvider};
    let hhea = FontRef::from_index(data, index).ok()?.hhea().ok()?;
    let ascender = f32::from(hhea.ascender().to_i16());
    let height = ascender + f32::from(hhea.descender().to_i16()).abs();
    (height > 0.0).then(|| ascender / height)
}

/// Family name plus weight, style and stretch of the first face in a font file.
fn font_face_identity(data: &[u8]) -> Option<(String, Option<FaceStyle>)> {
    let mut tmp_db = fontdb::Database::new();
    tmp_db.load_font_data(data.to_vec());
    let face = tmp_db.faces().next()?;
    let family = face.families.first()?.0.clone();
    Some((family, Some((face.weight, face.style, face.stretch))))
}

/// Extract the font family name from raw TTF data using fontdb.
fn fontdb_family_name(data: &[u8]) -> Option<String> {
    // Parse the font to get its family name
    let mut tmp_db = fontdb::Database::new();
    tmp_db.load_font_data(data.to_vec());
    tmp_db.faces().next().map(|face| face.families[0].0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_wow_fonts() {
        let fs = WowFontSystem::new();
        // WoW UI font files come from CASC; without CASC the font_map is empty
        // and downstream shaping uses cosmic-text's default fonts.
        if asset_resolver_available() {
            assert!(
                !fs.font_map.is_empty(),
                "font_map should have CASC fonts: {:?}",
                fs.font_map.keys().collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn no_casc_constructor_registers_font_aliases() {
        let fs = WowFontSystem::new_without_casc();

        assert!(
            fs.family_name(Some(WOW_FONT_FRIZ)).is_some(),
            "non-rendering commands should get font aliases without opening CASC"
        );
    }

    fn asset_resolver_available() -> bool {
        #[cfg(feature = "casc")]
        {
            asset_resolver::wow_install_path().is_some()
        }
        #[cfg(not(feature = "casc"))]
        {
            false
        }
    }

    #[cfg(feature = "casc")]
    #[test]
    fn loads_real_wow_fonts_from_casc() {
        if !asset_resolver_available() {
            return;
        }

        for font_file in WOW_FONT_FILES {
            let data = try_casc_font_bytes(font_file)
                .unwrap_or_else(|| panic!("{} CASC bytes", font_file.filename));
            let family = fontdb_family_name(&data)
                .unwrap_or_else(|| panic!("{} family name", font_file.filename));

            assert!(
                !family.is_empty(),
                "expected {} to load a real family name",
                font_file.filename
            );
        }

        let friz_data = try_casc_font_bytes(&WOW_FONT_FILES[0]).expect("FRIZQT__.TTF CASC bytes");
        let friz_family = fontdb_family_name(&friz_data).expect("FRIZQT__.TTF family name");
        assert!(
            friz_family.to_ascii_lowercase().contains("friz"),
            "expected Friz Quadrata family, got {friz_family}"
        );
    }

    #[test]
    fn resolves_friz_quadrata() {
        let fs = WowFontSystem::new();
        let name = fs.family_name(Some("Fonts\\FRIZQT__.TTF")).unwrap();
        assert!(!name.is_empty(), "Expected a font family fallback");
    }

    #[test]
    fn resolves_case_insensitive() {
        let fs = WowFontSystem::new();
        let upper = fs.family_name(Some("Fonts\\FRIZQT__.TTF"));
        let lower = fs.family_name(Some("Fonts\\frizqt__.ttf"));
        let mixed = fs.family_name(Some("fonts\\FrizQT__.TTF"));
        assert_eq!(upper, lower);
        assert_eq!(upper, mixed);
    }

    #[test]
    fn unknown_font_falls_back_to_default() {
        let fs = WowFontSystem::new();
        let name = fs.family_name(Some("Fonts\\NONEXISTENT.TTF")).unwrap();
        let default_name = fs.family_name(Some(DEFAULT_WOW_FONT)).unwrap();
        assert_eq!(name, default_name);
    }

    #[test]
    fn script_fonts_have_their_own_family_on_every_client() {
        if !asset_resolver_available() {
            return;
        }

        let fs = WowFontSystem::new();
        for (path, family) in [
            ("Fonts\\MORPHEUS.ttf", "Morpheus"),
            ("Fonts\\skurri.ttf", "Skurri"),
        ] {
            assert_eq!(fs.family_name(Some(path)), Some(family), "{path}");
        }
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_specialty_fonts_resolve_without_default_fallback() {
        if !asset_resolver_available() {
            return;
        }

        let fs = WowFontSystem::new();
        let default_name = fs.family_name(Some(DEFAULT_WOW_FONT)).unwrap();

        for path in ["Fonts\\K_Pagetext.ttf", "Fonts\\K_Damage.ttf"] {
            let family = fs.family_name(Some(path)).unwrap();
            assert_ne!(
                family, default_name,
                "{path} should resolve to its own loaded WoW font family, not the default font"
            );
        }
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_font_paths_are_registered() {
        if !asset_resolver_available() {
            return;
        }

        let fs = WowFontSystem::new();

        for path in [
            "Fonts\\2002.TTF",
            "Fonts\\ARHei.ttf",
            "Fonts\\ARIALN.TTF",
            "Fonts\\ARKai_C.ttf",
            "Fonts\\ARKai_T.ttf",
            "Fonts\\bHEI00M.TTF",
            "Fonts\\bHEI01B.TTF",
            "Fonts\\bKAI00M.TTF",
            "Fonts\\blei00d.ttf",
            "Fonts\\FRIZQT___CYR.TTF",
            "Fonts\\FRIZQT__.TTF",
            "Fonts\\K_Damage.ttf",
            "Fonts\\K_Pagetext.ttf",
            "Fonts\\MORPHEUS_CYR.TTF",
            "Fonts\\MORPHEUS.ttf",
            "Fonts\\SKURRI_CYR.TTF",
            "Fonts\\skurri.ttf",
        ] {
            let key = normalize_wow_path(path);
            assert!(
                fs.font_map.contains_key(&key),
                "{path} should be registered for Mists font XML"
            );
        }
    }

    #[test]
    fn friz_font_bytes_resolve_when_font_fdid_cache_entry_is_missing() {
        if !asset_resolver_available() {
            return;
        }

        let bytes = try_casc_font_bytes(&WOW_FONT_FILES[0])
            .expect("FRIZQT__.TTF should resolve through path or known encoding key");

        assert!(
            fontdb_family_name(&bytes).is_some(),
            "FRIZQT__.TTF bytes should parse as a real font"
        );
    }

    #[test]
    fn none_font_uses_default() {
        let fs = WowFontSystem::new();
        let name = fs.family_name(None).unwrap();
        let default_name = fs.family_name(Some(DEFAULT_WOW_FONT)).unwrap();
        assert_eq!(name, default_name);
    }

    /// A font file of the system to pin; the repository holds no font
    /// file of its own.
    fn pinned_system_font_file() -> Option<PathBuf> {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        db.faces().find_map(|face| match &face.source {
            fontdb::Source::File(path) if face.index == 0 => Some(path.clone()),
            _ => None,
        })
    }

    #[test]
    fn a_pinned_fallback_font_stands_in_for_every_wow_font() {
        let font =
            pinned_system_font_file().expect("font tests require an installed system font file");
        let pinned_data = std::fs::read(&font).unwrap();
        let family = fontdb_family_name(&pinned_data).unwrap();
        let mut db = fontdb::Database::new();
        let mut font_map = HashMap::new();

        load_system_font_fallback(&mut db, &mut font_map, Some(&font));

        for font_file in WOW_FONT_FILES {
            for wow_path in font_file.wow_paths {
                assert_eq!(font_map[&normalize_wow_path(wow_path)].family, family);
            }
        }
        assert!(
            db.faces().all(|face| matches!(&face.source,
                fontdb::Source::Binary(data) if data.as_ref().as_ref() == pinned_data.as_slice())),
            "only the pinned font is loaded, no system font"
        );
    }

    #[test]
    fn the_first_font_with_latin_letters_stands_in_for_the_wow_fonts() {
        // This font has the letters A and V only.
        let few_letters = include_bytes!("../../tests/fixtures/overhang_font/kern.ttf");
        let latin = include_bytes!("../../tests/fixtures/overhang_font/ascii.ttf");
        let mut db = fontdb::Database::new();
        db.load_font_data(few_letters.to_vec());
        assert_eq!(first_latin_family_name(&db), None);

        db.load_font_data(latin.to_vec());
        db.load_font_data(few_letters.to_vec());

        assert_eq!(first_latin_family_name(&db).as_deref(), Some("Test Ascii"));
    }

    #[test]
    fn an_unreadable_pinned_fallback_font_leaves_the_system_fonts() {
        let dir = tempfile::tempdir().unwrap();
        let not_a_font = dir.path().join("font.ttf");
        std::fs::write(&not_a_font, b"x").unwrap();
        let mut db = fontdb::Database::new();

        assert_eq!(load_pinned_fallback_font(&mut db, &not_a_font), None);
        assert_eq!(
            load_pinned_fallback_font(&mut db, &dir.path().join("none.ttf")),
            None
        );
        assert_eq!(db.faces().count(), 0);
    }

    #[test]
    fn addon_font_paths_resolve_below_the_addons_directory() {
        assert_eq!(
            addon_relative_font_path(
                "Interface\\AddOns\\EllesmereUI\\media\\fonts\\Expressway.TTF"
            ),
            Some(PathBuf::from("EllesmereUI/media/fonts/Expressway.TTF"))
        );
        assert_eq!(
            addon_relative_font_path("interface/addons/MyAddon/font.ttf"),
            Some(PathBuf::from("MyAddon/font.ttf"))
        );
        assert_eq!(addon_relative_font_path("Fonts\\FRIZQT__.TTF"), None);
        assert_eq!(
            addon_relative_font_path("Interface\\AddOns\\..\\x.ttf"),
            None
        );
    }

    #[test]
    fn addon_font_files_resolve_ignoring_case() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("MyAddon/Media")).unwrap();
        std::fs::write(root.path().join("MyAddon/Media/Font.TTF"), b"x").unwrap();
        // Compared by content: on a case-insensitive file system the path
        // keeps the spelling it was asked for.
        let found = resolve_case_insensitive(root.path(), Path::new("myaddon/media/font.ttf"));
        assert_eq!(
            found.map(|path| std::fs::read(path).unwrap()),
            Some(b"x".to_vec())
        );
        assert_eq!(
            resolve_case_insensitive(root.path(), Path::new("MyAddon/none.ttf")),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn addon_font_symlinks_stay_inside_the_addons_root() {
        use std::os::unix::fs::symlink;

        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("MyAddon")).unwrap();
        std::fs::write(outside.path().join("Font.ttf"), b"outside").unwrap();
        std::fs::write(root.path().join("MyAddon/Inside.ttf"), b"inside").unwrap();
        symlink(outside.path(), root.path().join("MyAddon/Escape")).unwrap();
        symlink(
            outside.path().join("Font.ttf"),
            root.path().join("MyAddon/File.ttf"),
        )
        .unwrap();
        symlink("Inside.ttf", root.path().join("MyAddon/Link.ttf")).unwrap();

        for relative in ["MyAddon/Escape/Font.ttf", "MyAddon/File.ttf"] {
            assert_eq!(
                resolve_case_insensitive(root.path(), Path::new(relative)),
                None
            );
        }
        let inside = resolve_case_insensitive(root.path(), Path::new("myaddon/link.ttf"))
            .expect("links within the root remain usable");
        assert_eq!(std::fs::read(inside).unwrap(), b"inside");
    }

    /// A font file of the system, standing in for one an addon
    /// ships (the repository holds no font file of its own): path, family and
    /// weight. Skips `avoid_family` and prefers a face that is not regular
    /// weight, so a test can tell the file's face from the default font.
    fn system_font_file(avoid_family: Option<&str>) -> Option<(PathBuf, String, fontdb::Weight)> {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        let mut files: Vec<_> = db
            .faces()
            .filter_map(|face| match &face.source {
                fontdb::Source::File(path) if face.index == 0 => {
                    let family = face.families.first()?.0.clone();
                    (Some(family.as_str()) != avoid_family)
                        .then(|| (path.clone(), family, face.weight))
                }
                _ => None,
            })
            .collect();
        files.sort_by_key(|(path, _, weight)| (*weight == fontdb::Weight::NORMAL, path.clone()));
        files.into_iter().next()
    }

    #[test]
    fn set_font_with_an_addon_font_file_uses_its_face() {
        let mut fs = WowFontSystem::new_without_casc();
        let default_family = fs.family_name(None).map(str::to_string);
        let (font, family, weight) = system_font_file(default_family.as_deref())
            .expect("addon font tests require an installed font from a second family");
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("MyAddon/Media")).unwrap();
        std::fs::copy(&font, root.path().join("MyAddon/Media/Font.ttf")).unwrap();
        let roots = [root.path().to_path_buf()];
        let path = "Interface\\AddOns\\MyAddon\\media\\FONT.TTF";

        fs.ensure_addon_font_in(&roots, path);

        assert_eq!(fs.family_name(Some(path)), Some(family.as_str()));
        assert_eq!(fs.attrs(Some(path)).weight, weight);
    }

    #[test]
    fn only_a_missing_addon_font_file_counts_as_missing() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("MyAddon/Media")).unwrap();
        std::fs::write(root.path().join("MyAddon/Media/Font.TTF"), b"x").unwrap();
        let roots = [root.path().to_path_buf()];
        assert!(!addon_font_file_missing_in(
            &roots,
            "Interface\\AddOns\\MyAddon\\media\\font.ttf"
        ));
        assert!(addon_font_file_missing_in(
            &roots,
            "Interface\\AddOns\\MyAddon\\none.ttf"
        ));
        assert!(!addon_font_file_missing_in(&roots, "Fonts\\FRIZQT__.TTF"));
    }

    #[test]
    fn a_missing_addon_font_is_drawn_in_the_default_font() {
        let root = tempfile::tempdir().unwrap();
        let roots = [root.path().to_path_buf()];
        let path = "Interface\\AddOns\\MyAddon\\none.ttf";

        let mut fs = WowFontSystem::new_without_casc();
        fs.ensure_addon_font_in(&roots, path);

        assert_eq!(
            fs.family_name(Some(path)),
            fs.family_name(Some(DEFAULT_WOW_FONT))
        );
    }

    #[test]
    fn can_shape_text_with_loaded_font() {
        let mut fs = WowFontSystem::new();
        let attrs = fs.attrs_owned(Some("Fonts\\FRIZQT__.TTF"));
        let metrics = cosmic_text::Metrics::new(14.0, 18.0);
        let mut buffer = cosmic_text::Buffer::new(&mut fs.font_system, metrics);
        buffer.set_text(
            &mut fs.font_system,
            "Hello WoW",
            &attrs.as_attrs(),
            cosmic_text::Shaping::Advanced,
            None,
        );
        buffer.shape_until_scroll(&mut fs.font_system, true);

        // Should produce at least one layout run with glyphs
        let runs: Vec<_> = buffer.layout_runs().collect();
        assert!(!runs.is_empty(), "No layout runs produced");
        assert!(!runs[0].glyphs.is_empty(), "No glyphs in first run");
    }

    fn friz(size: f32) -> TextFace<'static> {
        TextFace {
            path: Some(WOW_FONT_FRIZ),
            size,
            outline: crate::widget::TextOutline::None,
            shadow_room: 0,
            rule: LineRule::Pixel { px_per_unit: 1.0 },
            window: crate::render::inline_markup::WindowShape::STANDARD,
        }
    }

    #[test]
    fn measure_text_width_returns_positive() {
        let mut fs = WowFontSystem::new();
        let w = fs.measure_text_width("Hello", &friz(14.0));
        assert!(w > 0.0, "Expected positive width, got {w}");
    }

    #[test]
    fn measure_text_width_empty_is_zero() {
        let mut fs = WowFontSystem::new();
        let w = fs.measure_text_width("", &friz(14.0));
        assert_eq!(w, 0.0);
    }

    #[test]
    fn zero_font_size_measures_as_empty_text() {
        let mut fs = WowFontSystem::new();

        assert_eq!(fs.measure_text_width("Collections", &friz(0.0)), 0.0);
        assert_eq!(
            fs.measure_text_height("Collections", &friz(0.0), Some(100.0), 0.0),
            0.0
        );
    }

    #[test]
    fn measure_text_width_scales_with_length() {
        let mut fs = WowFontSystem::new();
        let short = fs.measure_text_width("Hi", &friz(14.0));
        let long = fs.measure_text_width("Hello World", &friz(14.0));
        assert!(
            long > short,
            "Longer text should be wider: {long} > {short}"
        );
    }

    #[test]
    fn measure_text_height_single_line() {
        let mut fs = WowFontSystem::new();
        let h = fs.measure_text_height("Hello", &friz(14.0), None, 0.0);
        assert_eq!(h, 14.0, "A single line is as high as the font");
    }

    #[test]
    fn measure_text_height_wraps_with_narrow_width() {
        let mut fs = WowFontSystem::new();
        let long_text =
            "This is a fairly long sentence that should wrap when given a narrow width constraint";
        let single = fs.measure_text_height(long_text, &friz(14.0), None, 0.0);
        let wrapped = fs.measure_text_height(long_text, &friz(14.0), Some(100.0), 0.0);
        assert!(
            wrapped > single,
            "Wrapped text should be taller: {wrapped} > {single}"
        );
    }

    #[test]
    fn measure_text_height_empty_is_zero() {
        let mut fs = WowFontSystem::new();
        let h = fs.measure_text_height("", &friz(14.0), Some(200.0), 0.0);
        assert_eq!(h, 0.0);
    }
}
