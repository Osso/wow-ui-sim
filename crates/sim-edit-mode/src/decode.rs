//! Account and character cache grammars.

use std::collections::HashMap;

use crate::EditModeProfile;
use crate::spec_bytes::LayoutRow;
use crate::value::{EditModeKey, EditModeValue, setting_record};
#[cfg(test)]
use crate::work::{record_setting_work, record_system_read};
use graph::read_all_layouts;

mod graph;
#[cfg(test)]
mod tests;

// VERIFIED: Retail and Forever generated docs declare Account=1 in EditModeLayoutType.
const ACCOUNT_LAYOUT_TYPE: f64 = 1.0;

/// Row grammar of one account cache.
#[derive(Clone, Copy)]
struct Grammar {
    v2: bool,
    forever: bool,
    /// Token 1 of a PTR header is not a known interface style, and PTR reads the
    /// row byte as one. INFERRED: such a row has no style, like a nil
    /// `interfaceStyle` in the shipped PTR manager. The PTR header is UNKNOWN.
    drops_header_byte: bool,
}

impl Grammar {
    fn new(version: f64, profile: EditModeProfile) -> Self {
        Self {
            v2: version >= 2.0,
            forever: profile == EditModeProfile::WowForever,
            drops_header_byte: profile == EditModeProfile::Ptr,
        }
    }
}

/// Exactly five 0-based integer slots, no count token (VERIFIED Q3). Stops at
/// the NUL terminator; a missing slot stays unset (-1, VERIFIED item 55) and a
/// non-integer slot reads 0. The text names what was not read as written.
pub(crate) fn parse_character_slots(text: Option<&str>) -> ([i32; 5], Option<String>) {
    let mut slots = [-1; 5];
    let text = file_content(text);
    let tokens: Vec<&str> = text.split_whitespace().collect();
    for (slot, token) in slots.iter_mut().zip(&tokens) {
        *slot = token.parse().unwrap_or(0);
    }
    let problem = if tokens.is_empty() {
        None
    } else if tokens.len() != slots.len() {
        Some(format!("{} values instead of 5 layout slots", tokens.len()))
    } else if tokens.iter().any(|token| token.parse::<i32>().is_err()) {
        Some("a layout slot is not a number".to_owned())
    } else {
        None
    };
    (slots, problem)
}

/// The content before the NUL terminator, empty without a file.
fn file_content(text: Option<&str>) -> &str {
    text.and_then(|text| text.split('\0').next())
        .unwrap_or_default()
}

pub(crate) struct ParsedCache {
    pub(crate) layouts: Vec<LayoutRow>,
    pub(crate) settings: Vec<EditModeValue>,
    /// Why the file was skipped or read in part.
    pub(crate) problem: Option<String>,
}

impl ParsedCache {
    pub(crate) fn without_layouts(settings: Vec<EditModeValue>, problem: Option<String>) -> Self {
        Self {
            layouts: Vec::new(),
            settings,
            problem,
        }
    }

    fn skipped(problem: &str) -> Self {
        Self::without_layouts(Vec::new(), Some(problem.to_owned()))
    }
}

/// Token0 is the version: abort (> 2) BEFORE committing settings, so a
/// `3 ...` prefix applies nothing (VERIFIED Q2). Layouts run until the
/// NUL terminator, never past it (VERIFIED Q2).
pub(crate) fn decode_account_cache(text: Option<&str>, profile: EditModeProfile) -> ParsedCache {
    let text = file_content(text);
    if text.trim().is_empty() {
        return ParsedCache::without_layouts(Vec::new(), None);
    }
    let mut reader = CacheReader::new(text);
    let Some(version) = reader.read_version() else {
        return ParsedCache::skipped("no format version");
    };
    if version > 2.0 {
        return ParsedCache::skipped(&format!("format version {version} is not supported"));
    }
    let Some(count) = reader.read_count() else {
        return ParsedCache::skipped("no account setting count");
    };
    let (settings, complete) = read_cached_account_settings(&mut reader, count);
    if !complete {
        let problem = Some("account settings are missing".to_owned());
        return ParsedCache::without_layouts(settings, problem);
    }
    let (layouts, truncated) = read_all_layouts(&mut reader, Grammar::new(version, profile));
    ParsedCache {
        problem: truncated.then(|| "layouts are missing or damaged".to_owned()),
        layouts,
        settings,
    }
}

fn read_cached_account_settings(
    reader: &mut CacheReader<'_>,
    count: usize,
) -> (Vec<EditModeValue>, bool) {
    let mut settings = Vec::new();
    for setting in 0..count {
        let Some(value) = reader.read_number() else {
            return (settings, false);
        };
        settings.push(setting_record(setting as f64, value));
    }
    (settings, true)
}

struct CacheReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> CacheReader<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            cursor: 0,
        }
    }
    fn skip_space(&mut self) {
        while self
            .bytes
            .get(self.cursor)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.cursor += 1;
        }
    }
    fn read_token(&mut self) -> Option<&'a str> {
        self.skip_space();
        let start = self.cursor;
        while self
            .bytes
            .get(self.cursor)
            .is_some_and(|b| !b.is_ascii_whitespace())
        {
            self.cursor += 1;
        }
        if start == self.cursor {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.cursor]).ok()
    }
    fn peek_token(&mut self) -> Option<&'a str> {
        let saved = self.cursor;
        let token = self.read_token();
        self.cursor = saved;
        token
    }
    fn read_number(&mut self) -> Option<f64> {
        self.read_token()?.parse().ok()
    }
    fn read_int(&mut self) -> Option<i64> {
        self.read_token()?.parse::<i64>().ok()
    }
    fn read_version(&mut self) -> Option<f64> {
        let value = self.read_number()?;
        (value >= 0.0 && value.fract() == 0.0).then_some(value)
    }
    fn read_count(&mut self) -> Option<usize> {
        let value = self.read_number()?;
        (value >= 0.0 && value.fract() == 0.0 && value <= usize::MAX as f64)
            .then_some(value as usize)
    }
    /// Legacy (version < 2): byte-counted name, length 1..=50 (VERIFIED Q2).
    fn read_counted_name(&mut self, byte_count: usize) -> Option<String> {
        read_counted_name(&self.bytes, &mut self.cursor, byte_count)
    }
}

fn read_counted_name(bytes: &[u8], cursor: &mut usize, byte_count: usize) -> Option<String> {
    let (start, end) = counted_name_span(bytes, cursor, byte_count)?;
    std::str::from_utf8(bytes.get(start..end)?)
        .ok()
        .map(str::to_owned)
}

fn counted_name_span(
    bytes: &[u8],
    cursor: &mut usize,
    byte_count: usize,
) -> Option<(usize, usize)> {
    if byte_count == 0 || byte_count > 50 {
        return None;
    }
    if !bytes.get(*cursor).is_some_and(u8::is_ascii_whitespace) {
        return None;
    }
    let start = *cursor + 1;
    let end = start.checked_add(byte_count)?;
    if !bytes.get(end).is_some_and(u8::is_ascii_whitespace) {
        return None;
    }
    *cursor = end;
    Some((start, end))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SystemKind {
    RetailV1,
    RetailV2,
    ForeverV1,
    ForeverV2Low,
    ForeverV2High,
}

impl SystemKind {
    fn from_layout(grammar: Grammar, effective_type: i64) -> Self {
        match (grammar.forever, grammar.v2) {
            (true, true) if effective_type == 5 => Self::ForeverV2High,
            (true, true) => Self::ForeverV2Low,
            (true, false) => Self::ForeverV1,
            (false, true) => Self::RetailV2,
            (false, false) => Self::RetailV1,
        }
    }

    fn v2(self) -> bool {
        !matches!(self, Self::RetailV1 | Self::ForeverV1)
    }

    fn forever(self) -> bool {
        matches!(
            self,
            Self::ForeverV1 | Self::ForeverV2Low | Self::ForeverV2High
        )
    }
}

fn candidate_reading(
    bytes: &[u8],
    cursor: usize,
    token1: i64,
    grammar: Grammar,
    optional: bool,
) -> Option<LayoutRow> {
    let mut scan = CacheReader { bytes, cursor };
    let (value, spec_byte) = if !grammar.v2 {
        read_legacy_layout(&mut scan, token1, grammar)?
    } else {
        read_v2_layout(&mut scan, token1, grammar, optional)?
    };
    Some(LayoutRow { value, spec_byte })
}

fn optional_header_present(reader: &mut CacheReader<'_>, token1: i64, grammar: Grammar) -> bool {
    let profile_allows = !grammar.forever || (4..=5).contains(&token1);
    profile_allows && peek_int(reader).is_some_and(|second| second != -1)
}

/// Header EM2: token1 is kept internal (low byte). Forever: token1 is
/// the type (types > 5 are rejected); only when type >= 4 is an optional
/// second int consumed (!= -1), whose low byte (<= 1 else 0) is the row
/// spec byte. Retail: an optional second int (!= -1) is consumed.
/// Q1: the order of this optional int versus a numeric name is UNKNOWN;
/// each row tries the optional reading first and backtracks without it.
fn header_spec_byte(
    reader: &mut CacheReader<'_>,
    token1: i64,
    grammar: Grammar,
    allow_optional: bool,
) -> Option<(f64, i64)> {
    if grammar.forever {
        return forever_header(reader, token1, allow_optional);
    }
    let low = if grammar.drops_header_byte {
        0.0
    } else {
        (token1 & 0xff) as f64
    };
    if allow_optional && let Some(second) = peek_int(reader) {
        if second != -1 {
            reader.read_int()?;
        }
    }
    Some((low, token1))
}

fn forever_header(
    reader: &mut CacheReader<'_>,
    token1: i64,
    allow_optional: bool,
) -> Option<(f64, i64)> {
    if token1 > 5 {
        return None;
    }
    if token1 < 4 {
        return Some((0.0, token1));
    }
    let mut spec_byte = 0.0;
    if allow_optional && let Some(second) = peek_int(reader) {
        if second != -1 {
            reader.read_int()?;
            spec_byte = header_low_byte(second);
        }
    }
    Some((spec_byte, token1))
}

fn header_low_byte(value: i64) -> f64 {
    let low = value & 0xff;
    if low <= 1 { low as f64 } else { 0.0 }
}

fn peek_int(reader: &mut CacheReader<'_>) -> Option<i64> {
    reader
        .peek_token()
        .and_then(|token| token.parse::<i64>().ok())
}

fn read_v2_layout(
    reader: &mut CacheReader<'_>,
    token1: i64,
    grammar: Grammar,
    allow_optional: bool,
) -> Option<(EditModeValue, f64)> {
    let (spec_byte, effective) = header_spec_byte(reader, token1, grammar, allow_optional)?;
    let name = reader.read_token()?.to_owned();
    let systems = read_systems(reader, effective, grammar)?;
    Some((build_layout(name, systems), spec_byte))
}

fn read_legacy_layout(
    reader: &mut CacheReader<'_>,
    len: i64,
    grammar: Grammar,
) -> Option<(EditModeValue, f64)> {
    if len < 0 {
        return None;
    }
    let name = reader.read_counted_name(len as usize)?;
    // INFERRED (base shim metadata form): a numeric field sits between
    // the byte-counted name and the system count; it is not exposed.
    reader.read_int()?;
    let systems = read_systems(reader, 0, grammar)?;
    Some((build_layout(name, systems), 0.0))
}

fn read_systems(
    reader: &mut CacheReader<'_>,
    effective_type: i64,
    grammar: Grammar,
) -> Option<Vec<EditModeValue>> {
    let count = reader.read_count()?;
    let mut systems: Vec<CachedSystem> = Vec::new();
    for _ in 0..count {
        match read_system(reader, effective_type, grammar)? {
            ParsedSystem::Row(cached) => systems.push(cached),
            ParsedSystem::Continuation(encoded) => {
                systems.last_mut()?.settings.merge_encoded(&encoded);
            }
        }
    }
    Some(systems.into_iter().map(build_system_info).collect())
}

enum ParsedSystem {
    Row(CachedSystem),
    Continuation(String),
}

struct CachedSystem {
    system: f64,
    index: Option<f64>,
    default_position: f64,
    point: String,
    relative_point: Option<String>,
    relative_to: String,
    offset_x: f64,
    offset_y: f64,
    settings: PendingSettings,
}

struct PendingSettings {
    rows: Vec<(f64, f64)>,
    first: HashMap<u64, usize>,
}

impl PendingSettings {
    fn from_encoded(encoded: &str) -> Self {
        let rows = decode_setting_pairs(encoded);
        let mut first = HashMap::new();
        for (index, &(setting, _)) in rows.iter().enumerate() {
            first.entry(setting_key(setting)).or_insert(index);
        }
        #[cfg(test)]
        record_setting_work(rows.len());
        Self { rows, first }
    }

    fn merge_encoded(&mut self, encoded: &str) {
        for (setting, value) in decode_setting_pairs(encoded) {
            self.merge_pair(setting, value);
        }
    }

    fn merge_pair(&mut self, setting: f64, value: f64) {
        #[cfg(test)]
        record_setting_work(1);
        let key = setting_key(setting);
        if let Some(&index) = self.first.get(&key) {
            self.rows[index] = (setting, value);
        } else {
            self.first.insert(key, self.rows.len());
            self.rows.push((setting, value));
        }
    }

    fn into_records(self) -> Vec<EditModeValue> {
        setting_records(self.rows)
    }
}

fn setting_key(setting: f64) -> u64 {
    if setting == 0.0 { 0 } else { setting.to_bits() }
}

/// VERIFIED EM1/EM3. Retail: t1 system, t2 systemIndex, t3 bool, t4 point,
/// t5 relativePoint, t6 relativeTo, t7/t8 offsets, secondary (v2 only),
/// one settings string. Forever: t1 system, t2 systemIndex, t3 bool,
/// t4 point, t5 string relativeTo, t6/t7 offsets; type>=5 consumes a
/// secondary block whose anchorInfo2 mapping is UNKNOWN (Q2); final
/// token is settings.
/// `systemIndex` -1 publishes nil on both builds (EM3). A `-1`
/// continuation merges its settings into the previous entry (Q2).
fn read_system(
    reader: &mut CacheReader<'_>,
    effective_type: i64,
    grammar: Grammar,
) -> Option<ParsedSystem> {
    #[cfg(test)]
    record_system_read();
    let kind = SystemKind::from_layout(grammar, effective_type);
    let system = reader.read_int()? as f64;
    let raw_index = reader.read_int()? as f64;
    let default_position = reader.read_int()? as f64;
    if system == -1.0 {
        return read_continuation(reader, grammar).map(ParsedSystem::Continuation);
    }
    let anchor = scan_anchor(reader, kind)?;
    scan_secondary(reader, kind)?;
    let settings = PendingSettings::from_encoded(reader.read_token()?);
    let cached = cached_system(system, raw_index, default_position, anchor, settings);
    Some(ParsedSystem::Row(cached))
}

fn cached_system(
    system: f64,
    raw_index: f64,
    default_position: f64,
    anchor: RawAnchor<'_>,
    settings: PendingSettings,
) -> CachedSystem {
    CachedSystem {
        system,
        index: adjust_system_index(raw_index),
        default_position,
        point: frame_point(anchor.point),
        relative_point: anchor.relative_point.map(frame_point),
        relative_to: anchor.relative_to.to_owned(),
        offset_x: anchor.offset_x,
        offset_y: anchor.offset_y,
        settings,
    }
}

struct RawAnchor<'a> {
    point: f64,
    relative_point: Option<f64>,
    relative_to: &'a str,
    offset_x: f64,
    offset_y: f64,
}

fn scan_anchor<'a>(reader: &mut CacheReader<'a>, kind: SystemKind) -> Option<RawAnchor<'a>> {
    if kind.v2() && kind.forever() {
        return scan_forever_anchor(reader);
    }
    scan_retail_anchor(reader)
}

fn scan_retail_anchor<'a>(reader: &mut CacheReader<'a>) -> Option<RawAnchor<'a>> {
    let point = reader.read_int()? as f64;
    let relative_point = reader.read_int()? as f64;
    let relative_to = reader.read_token()?;
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    Some(RawAnchor {
        point,
        relative_point: Some(relative_point),
        relative_to,
        offset_x,
        offset_y,
    })
}

/// Forever (VERIFIED EM3): t4 int -> point, t5 string -> relativeTo,
/// t6/t7 floats -> offsets. The relativePoint default is UNKNOWN (Q2);
/// do not fabricate a value.
fn scan_forever_anchor<'a>(reader: &mut CacheReader<'a>) -> Option<RawAnchor<'a>> {
    let point = reader.read_int()? as f64;
    let relative_to = reader.read_token()?;
    if relative_to.parse::<f64>().is_ok() {
        return None;
    }
    let offset_x = reader.read_number()?;
    let offset_y = reader.read_number()?;
    Some(RawAnchor {
        point,
        relative_point: None,
        relative_to,
        offset_x,
        offset_y,
    })
}

/// Secondary token handling (Q2): the destination mapping into
/// anchorInfo2 is UNKNOWN, so consume the verified token count without
/// publishing an invented field or overwriting the primary anchor.
/// Retail v2 reads it always; Forever only when type >= 5.
fn scan_secondary(reader: &mut CacheReader<'_>, kind: SystemKind) -> Option<()> {
    if matches!(kind, SystemKind::RetailV2 | SystemKind::ForeverV2High) {
        return scan_secondary_block(reader);
    }
    Some(())
}

fn scan_secondary_block(reader: &mut CacheReader<'_>) -> Option<()> {
    let secondary = reader.read_int()?;
    if secondary == -1 {
        return Some(());
    }
    reader.read_int()?;
    reader.read_token()?;
    reader.read_number()?;
    reader.read_number()?;
    Some(())
}

fn scan_system(reader: &mut CacheReader<'_>, kind: SystemKind) -> Option<bool> {
    let system = reader.read_int()?;
    reader.read_int()?;
    reader.read_int()?;
    if system == -1 {
        scan_continuation(reader, kind.v2())?;
        return Some(true);
    }
    scan_anchor(reader, kind)?;
    scan_secondary(reader, kind)?;
    reader.read_token()?;
    Some(false)
}

/// `-1` continuation (INFERRED Q2): skip anchor reads and fold its
/// settings into the previous entry. The remaining tokens are the
/// optional secondary int (v2) and the settings string. Which prefix
/// tokens the native `-1` row carries beyond system/index/default is
/// INFERRED.
fn scan_continuation<'a>(reader: &mut CacheReader<'a>, v2: bool) -> Option<&'a str> {
    if v2 && peek_int(reader).is_some() {
        reader.read_int()?;
    }
    reader.read_token()
}

fn read_continuation(reader: &mut CacheReader<'_>, grammar: Grammar) -> Option<String> {
    scan_continuation(reader, grammar.v2).map(str::to_owned)
}

/// VERIFIED EM3: `-1` publishes nil; other indices publish stored + 1.
fn adjust_system_index(raw: f64) -> Option<f64> {
    (raw != -1.0).then_some(raw + 1.0)
}

fn is_status_tracking_hidden(system: f64, default_position: f64) -> bool {
    // INFERRED (former shim): StatusTrackingBar hidden when not in default
    // position. 15 is its index in shipped Enum.EditModeSystem order.
    system == 15.0 && default_position == 0.0
}

fn build_system_info(cached: CachedSystem) -> EditModeValue {
    let hidden = is_status_tracking_hidden(cached.system, cached.default_position);
    let anchor = build_anchor_info(&cached);
    let settings = cached.settings.into_records();
    EditModeValue::object([
        ("system", EditModeValue::Number(cached.system)),
        (
            "systemIndex",
            cached
                .index
                .map_or(EditModeValue::Nil, EditModeValue::Number),
        ),
        ("hidden", EditModeValue::Boolean(hidden)),
        (
            "isInDefaultPosition",
            EditModeValue::Boolean(cached.default_position != 0.0),
        ),
        ("anchorInfo", anchor),
        ("settings", EditModeValue::array(settings)),
    ])
}

fn build_anchor_info(cached: &CachedSystem) -> EditModeValue {
    let mut fields = vec![(
        "point".to_owned(),
        EditModeValue::String(cached.point.clone()),
    )];
    if let Some(relative_point) = &cached.relative_point {
        fields.push((
            "relativePoint".to_owned(),
            EditModeValue::String(relative_point.clone()),
        ));
    }
    fields.push((
        "relativeTo".to_owned(),
        EditModeValue::String(cached.relative_to.clone()),
    ));
    fields.push(("offsetX".to_owned(), EditModeValue::Number(cached.offset_x)));
    fields.push(("offsetY".to_owned(), EditModeValue::Number(cached.offset_y)));
    EditModeValue::Table(
        fields
            .into_iter()
            .map(|(key, value)| (EditModeKey::String(key), value))
            .collect(),
    )
}

fn build_layout(name: String, systems: Vec<EditModeValue>) -> EditModeValue {
    EditModeValue::object([
        ("layoutName", EditModeValue::String(name)),
        ("layoutType", EditModeValue::Number(ACCOUNT_LAYOUT_TYPE)),
        ("systems", EditModeValue::array(systems)),
    ])
}

/// VERIFIED (Q2): digit = byte - 35, valid value bytes 35..=127;
/// radix-93 most-significant-first on a repeated setting; setting byte
/// 34 is the -1 escape that folds into the previous value
/// (+= 90 * chunk). Out-of-range bytes drop the pair (native rejection
/// is UNKNOWN).
fn decode_setting_pairs(encoded: &str) -> Vec<(f64, f64)> {
    let mut settings: Vec<(f64, f64)> = Vec::new();
    for pair in encoded.as_bytes().chunks_exact(2) {
        let Some((setting, chunk)) = setting_pair(pair) else {
            continue;
        };
        apply_setting_chunk(&mut settings, setting, chunk);
    }
    #[cfg(test)]
    record_setting_work(settings.len());
    settings
}

fn setting_records(settings: Vec<(f64, f64)>) -> Vec<EditModeValue> {
    #[cfg(test)]
    record_setting_work(settings.len());
    settings
        .into_iter()
        .map(|(setting, value)| setting_record(setting, value))
        .collect()
}

fn setting_pair(pair: &[u8]) -> Option<(f64, f64)> {
    let setting = match pair[0] {
        34 => -1.0,
        byte @ 35..=127 => f64::from(byte) - 35.0,
        _ => return None,
    };
    let chunk = (35..=127)
        .contains(&pair[1])
        .then(|| f64::from(pair[1]) - 35.0)?;
    Some((setting, chunk))
}

fn apply_setting_chunk(settings: &mut Vec<(f64, f64)>, setting: f64, chunk: f64) {
    if setting == -1.0 {
        if let Some((_, value)) = settings.last_mut() {
            *value += 90.0 * chunk;
        }
        return;
    }
    match settings.last_mut() {
        Some((last, value)) if *last == setting => *value = *value * 93.0 + chunk,
        _ => settings.push((setting, chunk)),
    }
}

fn frame_point(value: f64) -> String {
    const POINTS: [&str; 9] = [
        "TOPLEFT",
        "TOP",
        "TOPRIGHT",
        "LEFT",
        "CENTER",
        "RIGHT",
        "BOTTOMLEFT",
        "BOTTOM",
        "BOTTOMRIGHT",
    ];
    if value.fract() == 0.0 && (0.0..POINTS.len() as f64).contains(&value) {
        POINTS[value as usize].to_owned()
    } else {
        "CENTER".to_owned()
    }
}
