//! TOC file parser for WoW addons.
//!
//! Parses `.toc` files to extract addon metadata and file load order.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

mod metadata;
pub use metadata::TocMetadata;

/// The locale suffixes of metadata keys.
const TEXT_LOCALES: &[&str] = &[
    "deDE", "enGB", "enUS", "esES", "esMX", "frFR", "itIT", "koKR", "ptBR", "ptPT", "ruRU", "zhCN",
    "zhTW",
];

/// Configured text locale and region for TOC file selection.
#[derive(Clone, Debug)]
pub struct TocLocale {
    text_locale: String,
    region: String,
}

impl TocLocale {
    pub fn new(text_locale: &str, region: &str) -> Self {
        Self {
            text_locale: text_locale.to_owned(),
            region: region.to_owned(),
        }
    }

    /// File placeholder value for `[RegionalTextLocale]`.
    ///
    /// Only English and Portuguese have a regional variant: English selects
    /// `enUS` in US and `enGB` in EU, Portuguese selects `ptBR` in US and
    /// `ptPT` in EU. Every other locale (and region) retains its configured
    /// spelling. No locale aliases are invented.
    pub fn regional_text_locale(&self) -> &str {
        match (self.text_locale.as_str(), self.region.as_str()) {
            ("enUS", "EU") => "enGB",
            ("ptBR", "EU") => "ptPT",
            _ => &self.text_locale,
        }
    }

    /// The key of a metadata line: `Title-deDE` is `Title` in that text locale and no key in another one.
    fn metadata_key<'a>(&self, key: &'a str) -> Option<&'a str> {
        match key.rsplit_once('-') {
            Some((base, suffix)) if TEXT_LOCALES.contains(&suffix) => {
                (suffix == self.text_locale).then_some(base)
            }
            _ => Some(key),
        }
    }

    /// Apply the configured text-locale gate, then remove trailing file annotations.
    pub fn selected_file_path<'a>(&self, line: &'a str) -> Option<&'a str> {
        if line.contains("[AllowLoadTextLocale")
            && !annotation_value(line, "[AllowLoadTextLocale")
                .is_some_and(|value| matches_text_locale(value, &self.text_locale))
        {
            return None;
        }
        Some(strip_annotations(line))
    }
}

impl Default for TocLocale {
    fn default() -> Self {
        Self::new("enUS", "US")
    }
}

/// Composition-owned inputs and services; no client selection is compiled here.
pub trait Selection: Clone + std::fmt::Debug {
    type Screen: Copy;
    fn game_types() -> &'static [&'static str];
    fn recognizes_camelot() -> bool;
    fn family_subdir() -> &'static str;
    fn game_subdir() -> &'static str;
    fn is_variable_metadata(line: &str) -> bool;
    fn is_mists_game_menu_shared_file(addon_dir: &Path, line: &str) -> bool;
    fn expands_regional_text_locale() -> bool;
    fn permits_ptr_only() -> bool;
    fn is_mists() -> bool;
    fn is_game(screen: Self::Screen) -> bool;
    fn is_glue(screen: Self::Screen) -> bool;
    fn find_case_insensitive(dir: &Path, name: &str) -> Option<PathBuf>;
    fn is_builtin_addon_folder(name: &str) -> bool;
}

#[derive(Clone)]
struct DependencyLine {
    names: Vec<String>,
    allow_load: Option<String>,
}

/// Parsed TOC file contents.
#[derive(Clone)]
pub struct TocFile<P: Selection> {
    selection: std::marker::PhantomData<P>,
    /// Addon directory path
    pub addon_dir: PathBuf,
    /// Addon name (from directory or Title metadata)
    pub name: String,
    /// Metadata key-value pairs (## Key: Value)
    pub metadata: TocMetadata,
    /// Files to load in order during normal addon loading (relative paths).
    pub files: Vec<PathBuf>,
    /// Files annotated with `[Bootstrap]`, aligned with `files`.
    /// The annotation does not reorder files or create a separate load pass.
    pub file_is_bootstrap: Vec<bool>,
    /// Source line number for each entry in `files`.
    pub file_lines: Vec<usize>,
    /// Per-file environment override from `[LoadIntoEnvironment ...]`.
    /// `None` means inherit the addon's default environment.
    pub file_env_overrides: Vec<Option<bool>>,
    /// Per-file load-pass filter from `[AllowLoadEnvironment ...]`.
    /// `None` means the file can load in any environment pass.
    pub file_env_allows: Vec<Option<bool>>,
    /// Per-file screen phase from `[AllowLoad Game]` or `[AllowLoad Glue]`.
    pub file_screen_allows: Vec<Option<String>>,
    required_dependency_lines: Vec<DependencyLine>,
    optional_dependency_lines: Vec<DependencyLine>,
    allow_load_header_condition: Option<String>,
    locale: TocLocale,
}

impl<P: Selection> std::fmt::Debug for TocFile<P> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TocFile")
            .field("addon_dir", &self.addon_dir)
            .field("name", &self.name)
            .field("metadata", &self.metadata)
            .field("files", &self.files)
            .field("file_is_bootstrap", &self.file_is_bootstrap)
            .field("file_lines", &self.file_lines)
            .field("file_env_overrides", &self.file_env_overrides)
            .field("file_env_allows", &self.file_env_allows)
            .field("file_screen_allows", &self.file_screen_allows)
            .field(
                "required_dependency_lines",
                &self.required_dependency_lines.len(),
            )
            .field(
                "optional_dependency_lines",
                &self.optional_dependency_lines.len(),
            )
            .field("locale", &self.locale)
            .finish()
    }
}

fn allows_screen_value<P: Selection>(value: Option<&str>, screen: P::Screen) -> bool {
    match value {
        None => P::is_game(screen),
        Some(value) if value.eq_ignore_ascii_case("both") => true,
        Some(value) if value.eq_ignore_ascii_case("game") => P::is_game(screen),
        Some(value) if value.eq_ignore_ascii_case("glue") => P::is_glue(screen),
        Some(_) => false,
    }
}

fn matches_text_locale(locales: &str, text_locale: &str) -> bool {
    locales
        .split(|character: char| character == ',' || character.is_whitespace())
        .any(|locale| locale == text_locale)
}

/// Apply the default enUS text-locale gate, then remove trailing file annotations.
pub fn selected_file_path(line: &str) -> Option<&str> {
    TocLocale::default().selected_file_path(line)
}

/// Strip trailing annotations separated by whitespace, preserving path placeholders.
fn strip_annotations(line: &str) -> &str {
    let mut path = line.trim();
    while path.ends_with(']') {
        let Some((prefix, _annotation)) = path.rsplit_once('[') else {
            break;
        };
        if !prefix.ends_with(char::is_whitespace) && !prefix.ends_with(']') {
            break;
        }
        path = prefix.trim_end();
    }
    path
}

fn game_type_mask<P: Selection>(types: &str) -> u16 {
    types.split([' ', ',']).fold(0, |mask, token| {
        let bit = match token.to_ascii_lowercase().as_str() {
            "mainline" => 0x001,
            "standard" => 0x002,
            "plunderstorm" => 0x004,
            "classic" => 0x008,
            "vanilla" => 0x010,
            "tbc" => 0x020,
            "wrath" => 0x040,
            "cata" => 0x080,
            "mists" => 0x100,
            "wowhack" => 0x200,
            "camelot" | "forever" if P::recognizes_camelot() => 0x400,
            _ => 0,
        };
        mask | bit
    })
}

pub fn matches_active_game_type<P: Selection>(types: &str) -> bool {
    let active = P::game_types()
        .iter()
        .fold(0, |mask, token| mask | game_type_mask::<P>(token));
    game_type_mask::<P>(types) & active != 0
}

fn annotation_value<'a>(line: &'a str, annotation: &str) -> Option<&'a str> {
    let start = line.find(annotation)? + annotation.len();
    let rest = &line[start..];
    Some(&rest[..rest.find(']')?])
}

/// Apply both inline game-type filters used by the profile's TOC files.
pub fn is_allowed_game_type<P: Selection>(line: &str) -> bool {
    let allowed = annotation_value(line, "[AllowLoadGameType").is_none_or(|value| {
        game_type_mask::<P>(value) == 0 || matches_active_game_type::<P>(value)
    });
    let excluded =
        annotation_value(line, "[ExcludeLoadGameType").is_some_and(matches_active_game_type::<P>);
    allowed && !excluded
}

/// Resolve addon name from Title metadata or directory name.
fn resolve_addon_name(metadata: &HashMap<String, String>, addon_dir: &Path) -> String {
    metadata.get("Title").cloned().unwrap_or_else(|| {
        addon_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string()
    })
}

/// Check if a metadata value consists entirely of unresolved packager template tokens.
///
/// Returns true when every comma-separated token looks like `@something@`.
/// Example: `@toc-version-retail@, @toc-version-cata@` → true.
/// Mixed: `@toc-version-retail@, 110000` → false.
pub fn is_all_template_versions(value: &str) -> bool {
    if !value.contains("@toc-version-") {
        return false;
    }
    value
        .split(',')
        .map(|v| v.trim())
        .all(|v| v.starts_with('@') && v.ends_with('@'))
}

/// Replace packager template variables in a metadata value.
/// - `@project-version@` → `dev`
fn replace_template_vars(value: &str) -> String {
    value.replace("@project-version@", "dev")
}

fn is_dependency_metadata_key(key: &str) -> bool {
    matches!(
        key,
        "Dep" | "Dependencies" | "RequiredDep" | "RequiredDeps" | "OptionalDep" | "OptionalDeps"
    )
}

fn dependency_screen_phase(value: &str) -> Option<String> {
    let lower = value.to_ascii_lowercase();
    annotation_value(&lower, "[allowload ").map(|phase| phase.trim().to_owned())
}

fn split_dependency_names(value: &str) -> Vec<String> {
    value
        .split([' ', ','])
        .filter(|name| !name.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn is_game_type_metadata_header(key: &str) -> bool {
    matches!(key, "AllowLoadGameType" | "ExcludeLoadGameType")
}

fn should_skip_metadata<P: Selection>(key: &str, rest: &str) -> bool {
    let is_game_type_header = is_game_type_metadata_header(key);
    if is_game_type_header {
        let has_game_type_condition = annotation_value(rest, "[AllowLoadGameType").is_some()
            || annotation_value(rest, "[ExcludeLoadGameType").is_some();
        return has_game_type_condition && !is_allowed_game_type::<P>(rest);
    }
    P::is_variable_metadata(rest) || !is_allowed_game_type::<P>(rest)
}

fn insert_metadata_value(
    metadata: &mut TocMetadata,
    key: &str,
    value: &str,
    required_dependency_lines: &mut Vec<DependencyLine>,
    optional_dependency_lines: &mut Vec<DependencyLine>,
) {
    let is_dependency_header = is_dependency_metadata_key(key);
    if is_dependency_header {
        let line = DependencyLine {
            names: split_dependency_names(strip_annotations(value)),
            allow_load: dependency_screen_phase(value),
        };
        if matches!(key, "OptionalDep" | "OptionalDeps") {
            optional_dependency_lines.push(line);
        } else {
            required_dependency_lines.push(line);
        }
    }

    let value = replace_template_vars(strip_annotations(value));
    if is_dependency_header {
        metadata.append_list_value(key, value);
    } else {
        metadata.insert(key, value);
    }
}

/// Process a `## Key: Value` metadata line into the map.
///
/// Skips `Interface` lines whose value consists entirely of unresolved
/// `@toc-version-*@` packager tokens — the `#@debug@` block in the TOC
/// provides the real fallback version for source-form TOC files.
fn insert_metadata<P: Selection>(
    metadata: &mut TocMetadata,
    required_dependency_lines: &mut Vec<DependencyLine>,
    optional_dependency_lines: &mut Vec<DependencyLine>,
    allow_load_header_condition: &mut Option<String>,
    rest: &str,
    locale: &TocLocale,
) {
    let Some((key, _)) = rest.split_once(':') else {
        return;
    };
    if should_skip_metadata::<P>(key.trim(), rest) {
        return;
    }
    // PTR does not replace variables in metadata; a game type header with one stays as it is.
    let rest = if P::is_variable_metadata(rest) {
        rest.to_owned()
    } else {
        expand_variables::<P>(rest, locale)
    };
    let Some((key, value)) = rest.split_once(':') else {
        return;
    };
    let Some(key) = locale.metadata_key(key.trim()) else {
        return;
    };
    let value = if is_game_type_metadata_header(key) {
        value.trim_start_matches(' ')
    } else {
        value.trim()
    };
    if key == "Interface" && is_all_template_versions(value) {
        return;
    }
    if key == "AllowLoad" {
        *allow_load_header_condition = dependency_screen_phase(value);
    }
    insert_metadata_value(
        metadata,
        key,
        value,
        required_dependency_lines,
        optional_dependency_lines,
    );
}

fn parse_load_into_environment(line: &str) -> Option<bool> {
    let lower = line.to_ascii_lowercase();
    if lower.contains("[loadintoenvironment secure]") {
        Some(true)
    } else if lower.contains("[loadintoenvironment global]") {
        Some(false)
    } else {
        None
    }
}

fn parse_allow_load_environment(line: &str) -> Option<bool> {
    let lower = line.to_ascii_lowercase();
    if lower.contains("[allowloadenvironment secure]") {
        Some(true)
    } else if lower.contains("[allowloadenvironment global]") {
        Some(false)
    } else {
        None
    }
}

fn has_bootstrap_annotation(line: &str) -> bool {
    line.to_ascii_lowercase().contains("[bootstrap]")
}

fn split_metadata_list(value: &str) -> Vec<String> {
    if value.contains(',') {
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(ToString::to_string)
            .collect()
    } else {
        value.split_whitespace().map(ToString::to_string).collect()
    }
}

pub fn collect_metadata_lists(metadata: &HashMap<String, String>, keys: &[&str]) -> Vec<String> {
    keys.iter()
        .filter_map(|key| metadata.get(*key))
        .flat_map(|value| split_metadata_list(value))
        .collect()
}

fn dependency_names(lines: &[DependencyLine]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.names.iter().cloned())
        .collect()
}

fn dependency_names_for_screen<P: Selection>(
    lines: &[DependencyLine],
    screen: P::Screen,
) -> Vec<String> {
    lines
        .iter()
        .filter(|line| {
            line.allow_load
                .as_deref()
                .is_none_or(|condition| allows_screen_value::<P>(Some(condition), screen))
        })
        .flat_map(|line| line.names.iter().cloned())
        .collect()
}

#[derive(Default)]
struct ParsedToc {
    metadata: TocMetadata,
    file_entries: ParsedFileEntries,
    required_dependency_lines: Vec<DependencyLine>,
    optional_dependency_lines: Vec<DependencyLine>,
    allow_load_header_condition: Option<String>,
}

impl ParsedToc {
    fn push_line<P: Selection>(
        &mut self,
        addon_dir: &Path,
        line: &str,
        locale: &TocLocale,
        line_number: usize,
    ) {
        if let Some(rest) = line.strip_prefix("##") {
            insert_metadata::<P>(
                &mut self.metadata,
                &mut self.required_dependency_lines,
                &mut self.optional_dependency_lines,
                &mut self.allow_load_header_condition,
                rest.trim_start(),
                locale,
            );
        } else if !line.is_empty() && !line.starts_with('#') {
            self.file_entries
                .push_file_entry::<P>(addon_dir, line.trim_end(), locale, line_number);
        }
    }
}

#[derive(Default)]
struct ParsedFileEntries {
    files: Vec<PathBuf>,
    file_is_bootstrap: Vec<bool>,
    file_lines: Vec<usize>,
    file_env_overrides: Vec<Option<bool>>,
    file_env_allows: Vec<Option<bool>>,
    file_screen_allows: Vec<Option<String>>,
}

impl ParsedFileEntries {
    /// Process a non-metadata, non-comment TOC line as a file path entry.
    fn push_file_entry<P: Selection>(
        &mut self,
        addon_dir: &Path,
        line: &str,
        locale: &TocLocale,
        line_number: usize,
    ) {
        let Some(line) = normalize_file_entry_line::<P>(addon_dir, line, locale) else {
            return;
        };
        let Some(file_path) = resolve_selected_file_path(&line, locale) else {
            return;
        };
        self.record_file_entry(&line, file_path, line_number);
    }

    fn record_file_entry(&mut self, line: &str, file_path: String, line_number: usize) {
        self.file_is_bootstrap.push(has_bootstrap_annotation(line));
        self.file_lines.push(line_number);
        self.files.push(PathBuf::from(file_path));
        self.file_env_overrides
            .push(parse_load_into_environment(line));
        self.file_env_allows
            .push(parse_allow_load_environment(line));
        let lower = line.to_ascii_lowercase();
        self.file_screen_allows
            .push(annotation_value(&lower, "[allowload ").map(|value| value.trim().to_owned()));
    }
}

fn normalize_file_entry_line<P: Selection>(
    addon_dir: &Path,
    line: &str,
    locale: &TocLocale,
) -> Option<String> {
    if !is_allowed_game_type::<P>(line) && !P::is_mists_game_menu_shared_file(addon_dir, line) {
        return None;
    }
    Some(expand_variables::<P>(line, locale))
}

/// The client replaces the variables of a whole TOC line before it reads the key
/// (clean-room answer 413, part 4: VERIFIED for Retail, INFERRED for the others).
fn expand_variables<P: Selection>(line: &str, locale: &TocLocale) -> String {
    if !line.contains('[') {
        return line.to_owned();
    }
    let line = if P::expands_regional_text_locale() {
        line.replace("[RegionalTextLocale]", locale.regional_text_locale())
    } else {
        line.to_owned()
    };
    let line = line.replace("[TextLocale]", &locale.text_locale);
    let line = line.replace("[Family]", P::family_subdir());
    line.replace("[Game]", P::game_subdir())
}

fn resolve_selected_file_path(line: &str, locale: &TocLocale) -> Option<String> {
    let file_path = locale.selected_file_path(line)?.replace('\\', "/");
    (!file_path.is_empty()).then_some(file_path)
}

impl<P: Selection> TocFile<P> {
    /// Parse a TOC file from its contents.
    ///
    /// Handles CurseForge/BigWigs packager template tags in source form:
    /// - `#@debug@` / `#@end-debug@` block markers: skipped as `#` comments;
    ///   inner lines like `## Interface: 120000` are active.
    /// - `## Interface: @toc-version-*@, ...` with only template tokens: skipped
    ///   so the `#@debug@` block entry takes precedence.
    /// - `@project-version@` in any value: replaced with `dev`.
    pub fn parse(addon_dir: &Path, contents: &str) -> Self {
        Self::parse_with_locale(addon_dir, contents, &TocLocale::default())
    }

    /// Parse a TOC file from its contents using an explicit configured locale.
    pub fn parse_with_locale(addon_dir: &Path, contents: &str, locale: &TocLocale) -> Self {
        let mut parsed = ParsedToc::default();
        let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
        for (index, line) in contents.lines().enumerate() {
            parsed.push_line::<P>(addon_dir, line.trim_start(), locale, index + 1);
        }
        let ParsedToc {
            metadata,
            file_entries,
            required_dependency_lines,
            optional_dependency_lines,
            allow_load_header_condition,
        } = parsed;
        TocFile {
            selection: std::marker::PhantomData,
            addon_dir: addon_dir.to_path_buf(),
            name: resolve_addon_name(&metadata, addon_dir),
            metadata,
            files: file_entries.files,
            file_is_bootstrap: file_entries.file_is_bootstrap,
            file_lines: file_entries.file_lines,
            file_env_overrides: file_entries.file_env_overrides,
            file_env_allows: file_entries.file_env_allows,
            file_screen_allows: file_entries.file_screen_allows,
            required_dependency_lines,
            optional_dependency_lines,
            allow_load_header_condition,
            locale: locale.clone(),
        }
    }

    /// Parse a TOC file from disk.
    pub fn from_file(toc_path: &Path) -> std::io::Result<Self> {
        Self::from_file_with_locale(toc_path, &TocLocale::default())
    }

    /// Parse a TOC file from disk using an explicit configured locale.
    pub fn from_file_with_locale(toc_path: &Path, locale: &TocLocale) -> std::io::Result<Self> {
        let contents = std::fs::read_to_string(toc_path)?;
        let addon_dir = toc_path.parent().unwrap_or(Path::new("."));
        Ok(Self::parse_with_locale(addon_dir, &contents, locale))
    }

    /// Get interface version(s) from metadata.
    pub fn interface_versions(&self) -> Vec<u32> {
        self.metadata
            .get("Interface")
            .map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect())
            .unwrap_or_default()
    }

    /// Whether this TOC is compatible with the requested interface version.
    ///
    /// Addons without a parseable Interface line are allowed so source-form
    /// test fixtures and simulator helper addons can still load.
    pub fn supports_interface_version(&self, interface_version: u32) -> bool {
        let versions = self.interface_versions();
        versions.is_empty() || versions.contains(&interface_version)
    }

    /// Get required dependencies.
    ///
    /// WoW TOC files use variant keys including Blizzard's repeated `Dep`.
    pub fn dependencies(&self) -> Vec<String> {
        dependency_names(&self.required_dependency_lines)
    }

    /// Get the names stored in the `LoadWith` metadata field.
    pub fn load_with(&self) -> Vec<String> {
        self.metadata
            .get("LoadWith")
            .map(|s| split_metadata_list(s))
            .unwrap_or_default()
    }

    /// Get addon names that the startup loader tries before this addon.
    pub fn load_managers(&self) -> Vec<String> {
        collect_metadata_lists(&self.metadata, &["LoadManagers"])
    }

    /// Get optional dependencies.
    pub fn optional_deps(&self) -> Vec<String> {
        dependency_names(&self.optional_dependency_lines)
    }

    /// Required dependencies from whole header lines that pass the active screen condition.
    pub fn dependencies_for_screen(&self, screen: P::Screen) -> Vec<String> {
        dependency_names_for_screen::<P>(&self.required_dependency_lines, screen)
    }

    /// Optional dependencies from whole header lines that pass the active screen condition.
    pub fn optional_deps_for_screen(&self, screen: P::Screen) -> Vec<String> {
        dependency_names_for_screen::<P>(&self.optional_dependency_lines, screen)
    }

    /// Check if addon uses the secure Lua environment (UseSecureEnvironment: 1).
    pub fn is_secure_env(&self) -> bool {
        self.metadata
            .get("UseSecureEnvironment")
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    /// Whether a TOC file entry is annotated with `[Bootstrap]`.
    pub fn file_is_bootstrap(&self, index: usize) -> bool {
        self.file_is_bootstrap.get(index).copied().unwrap_or(false)
    }

    /// Whether this TOC has any entries annotated with `[Bootstrap]`.
    pub fn has_bootstrap_files(&self) -> bool {
        self.file_is_bootstrap
            .iter()
            .any(|is_bootstrap| *is_bootstrap)
    }

    /// Get files annotated with `[Bootstrap]` in normal TOC order.
    pub fn bootstrap_files(&self) -> Vec<&PathBuf> {
        self.files
            .iter()
            .enumerate()
            .filter_map(|(index, file)| self.file_is_bootstrap(index).then_some(file))
            .collect()
    }

    /// Get the per-file environment override for a TOC entry.
    pub fn file_use_secure_env(&self, index: usize) -> Option<bool> {
        self.file_env_overrides.get(index).copied().flatten()
    }

    /// Get the environment pass filter for a TOC entry.
    pub fn file_allow_load_environment(&self, index: usize) -> Option<bool> {
        self.file_env_allows.get(index).copied().flatten()
    }

    /// Whether a file should load in the requested environment pass.
    pub fn file_allows_environment(&self, index: usize, use_secure_env: bool) -> bool {
        self.file_allow_load_environment(index)
            .map(|allowed_secure_env| allowed_secure_env == use_secure_env)
            .unwrap_or(true)
    }

    /// Whether a TOC file is eligible for this screen.
    pub fn file_allows_screen(&self, index: usize, screen: P::Screen) -> bool {
        match self
            .file_screen_allows
            .get(index)
            .and_then(Option::as_deref)
        {
            Some(value) => allows_screen_value::<P>(Some(value), screen),
            None => true,
        }
    }

    /// Default enabled state — `## DefaultState: disabled` ships the addon
    /// disabled out of the box; any other value (or absence) ships it enabled.
    pub fn default_enabled(&self) -> bool {
        self.metadata
            .get("DefaultState")
            .map(|v| !v.eq_ignore_ascii_case("disabled"))
            .unwrap_or(true)
    }

    /// Check if addon is load-on-demand.
    pub fn is_load_on_demand(&self) -> bool {
        self.metadata
            .get("LoadOnDemand")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    }

    /// Check if addon requests early loading via `## LoadFirst: 1`.
    pub fn is_load_first(&self) -> bool {
        self.metadata
            .get("LoadFirst")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    }

    /// Check if addon is glue-only (login/character-select screen).
    /// These addons have `AllowLoad: Glue` and should not load in game mode.
    pub fn is_glue_only(&self) -> bool {
        self.folder_name().is_some_and(P::is_builtin_addon_folder)
            && self
                .metadata
                .get("AllowLoad")
                .is_some_and(|value| value.eq_ignore_ascii_case("glue"))
    }

    /// Check if addon is PTR/Beta-only and should not load on this profile.
    /// These addons have `OnlyBetaAndPTR: 1` and should not load on live clients.
    pub fn is_ptr_only(&self) -> bool {
        self.metadata
            .get("OnlyBetaAndPTR")
            .map(|v| v == "1")
            .unwrap_or(false)
            && !P::permits_ptr_only()
    }

    /// Check if addon is restricted to a game type incompatible with the active client profile.
    /// Tocs with `AllowLoadGameType: <type>` only load when that type matches the active profile.
    pub fn is_game_type_restricted(&self) -> bool {
        if self.is_mists_legacy_craft_ui_toc() {
            return false;
        }

        let excluded_by_allow = self.metadata.get("AllowLoadGameType").is_some_and(|value| {
            game_type_mask::<P>(value) != 0 && !matches_active_game_type::<P>(value)
        });
        let explicitly_excluded = self
            .metadata
            .get("ExcludeLoadGameType")
            .is_some_and(|value| matches_active_game_type::<P>(value));
        excluded_by_allow || explicitly_excluded
    }

    fn is_mists_legacy_craft_ui_toc(&self) -> bool {
        P::is_mists()
            && self.folder_name() == Some("Blizzard_CraftUI")
            && self
                .metadata
                .get("AllowLoadGameType")
                .is_some_and(|value| value.split(',').any(|token| token.trim() == "wrath"))
    }

    /// Whether this addon permits the configured text locale.
    pub fn allows_text_locale(&self) -> bool {
        self.metadata
            .get("AllowLoadTextLocale")
            .is_none_or(|locales| matches_text_locale(locales, &self.locale.text_locale))
    }

    /// Whether this addon should load for the requested screen kind.
    pub fn allows_screen(&self, screen: P::Screen) -> bool {
        if !self.folder_name().is_some_and(P::is_builtin_addon_folder) {
            return P::is_game(screen);
        }

        let line_is_selected = self
            .allow_load_header_condition
            .as_deref()
            .is_none_or(|condition| allows_screen_value::<P>(Some(condition), screen));
        let allow_load = line_is_selected
            .then(|| self.metadata.get("AllowLoad"))
            .flatten()
            .map(String::as_str);
        allows_screen_value::<P>(allow_load, screen)
    }

    /// Get saved variables names (account-wide + machine-specific).
    pub fn saved_variables(&self) -> Vec<String> {
        let mut vars: Vec<String> = Vec::new();
        for key in ["SavedVariables", "SavedVariablesMachine"] {
            if let Some(s) = self.metadata.get(key) {
                vars.extend(split_metadata_list(s));
            }
        }
        vars
    }

    /// Get saved variables per character names.
    pub fn saved_variables_per_character(&self) -> Vec<String> {
        self.metadata
            .get("SavedVariablesPerCharacter")
            .map(|s| split_metadata_list(s))
            .unwrap_or_default()
    }

    /// Get absolute paths for all files to load.
    /// Uses case-insensitive matching for compatibility with WoW (Windows/macOS).
    pub fn file_paths(&self) -> Vec<PathBuf> {
        self.files
            .iter()
            .map(|f| resolve_path_case_insensitive::<P>(&self.addon_dir, f))
            .collect()
    }
}

/// Resolve a path with case-insensitive matching (WoW is case-insensitive on Windows/macOS).
fn resolve_path_case_insensitive<P: Selection>(base: &Path, path: &Path) -> PathBuf {
    let path_str = path.to_string_lossy().replace('\\', "/");
    let components: Vec<&str> = path_str.split('/').collect();
    let mut current = base.to_path_buf();

    for component in &components {
        if component.is_empty() {
            continue;
        }
        // Try exact match first
        let exact = current.join(component);
        if exact.exists() {
            current = exact;
        } else if let Some(entry) = P::find_case_insensitive(&current, component) {
            current = entry;
        } else {
            // Fall back to exact path (will fail later with proper error)
            current = exact;
        }
    }
    current
}

impl<P: Selection> TocFile<P> {
    /// Check if this is a Blizzard addon (AllowLoad metadata present).
    pub fn is_blizzard_addon(&self) -> bool {
        self.metadata.contains_key("AllowLoad")
    }

    /// Check if this TOC should execute without addon taint.
    ///
    /// Most Blizzard UI TOCs advertise `AllowLoad`; a few secure helper TOCs
    /// only advertise `UseSecureEnvironment`; other built-in addons are
    /// identified by folder (`blizzard_ui_sync::is_builtin_addon_folder`), the
    /// same rule that drives `C_AddOns.GetAddOnSecurity`.
    pub fn loads_as_blizzard_code(&self) -> bool {
        addon_loads_as_blizzard_code::<P>(
            self.folder_name(),
            self.is_blizzard_addon(),
            self.is_secure_env(),
        )
    }

    fn folder_name(&self) -> Option<&str> {
        self.addon_dir.file_name().and_then(|name| name.to_str())
    }
}

/// Shared loader policy for source declarations and compiled addon chunks.
pub fn addon_loads_as_blizzard_code<P: Selection>(
    folder_name: Option<&str>,
    allow_load: bool,
    use_secure_env: bool,
) -> bool {
    allow_load || use_secure_env || folder_name.is_some_and(P::is_builtin_addon_folder)
}
