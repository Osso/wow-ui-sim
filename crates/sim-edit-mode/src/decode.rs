//! The Edit Mode files of the client: account settings, layout slots and layouts.

use crate::EditModeProfile;
use crate::spec_bytes::LayoutRow;
use crate::state::{ACCOUNT_LAYOUT_TYPE, CHARACTER_LAYOUT_TYPE, UNSET_SLOT};
use crate::value::{EditModeValue, setting_record};

#[cfg(test)]
mod tests;

/// Client differences in the files. Everything else depends on the version in the file.
struct FileFormat {
    /// A file with a higher version is skipped.
    newest_version: i64,
    /// `version s0..s4 [g0..g4] [layout]...`, otherwise exactly five slots.
    versioned_character_file: bool,
    /// A slot from 2 on did not count the third preset before version 3.
    third_preset_since_version_3: bool,
    max_name_length: usize,
    repeated_setting: RepeatedSetting,
}

/// Setting byte 34 after the offset.
const ADD_TO_PREVIOUS: u8 = u8::MAX;

/// How a setting that directly repeats extends its value.
#[derive(Clone, Copy)]
enum RepeatedSetting {
    /// Most significant chunk first.
    Radix93,
    /// The n-th repetition adds its chunk times 90^n.
    Powers90,
}

impl EditModeProfile {
    const fn file_format(self) -> FileFormat {
        match self {
            // VERIFIED (item 67b, c). INFERRED: the Forever account file equals
            // the PTR one.
            Self::Ptr | Self::WowForever => FileFormat {
                newest_version: 5,
                versioned_character_file: true,
                third_preset_since_version_3: true,
                max_name_length: 49,
                repeated_setting: RepeatedSetting::Powers90,
            },
            // VERIFIED (item 68a, b; lane 100 Q2 for the repeated setting).
            Self::Retail => FileFormat {
                newest_version: 2,
                versioned_character_file: true,
                third_preset_since_version_3: false,
                max_name_length: 49,
                repeated_setting: RepeatedSetting::Radix93,
            },
            // UNKNOWN: no evidence for the Classic files yet.
            Self::Classic => FileFormat {
                newest_version: 2,
                versioned_character_file: false,
                third_preset_since_version_3: false,
                max_name_length: 50,
                repeated_setting: RepeatedSetting::Radix93,
            },
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct ParsedAccount {
    pub(crate) settings: Vec<EditModeValue>,
    pub(crate) layouts: Vec<LayoutRow>,
    /// Why the file was skipped or read in part.
    pub(crate) problem: Option<String>,
}

#[derive(Debug)]
pub(crate) struct ParsedCharacter {
    pub(crate) slots: [i32; 5],
    pub(crate) gamepad_slots: [i32; 5],
    pub(crate) layouts: Vec<LayoutRow>,
    /// Why the file was skipped or read in part.
    pub(crate) problem: Option<String>,
}

impl ParsedAccount {
    pub(crate) fn skipped(problem: String) -> Self {
        Self {
            problem: Some(problem),
            ..Self::default()
        }
    }
}

impl Default for ParsedCharacter {
    fn default() -> Self {
        Self {
            slots: [UNSET_SLOT; 5],
            gamepad_slots: [UNSET_SLOT; 5],
            layouts: Vec::new(),
            problem: None,
        }
    }
}

impl ParsedCharacter {
    pub(crate) fn skipped(problem: String) -> Self {
        Self {
            problem: Some(problem),
            ..Self::default()
        }
    }
}

/// `version settingCount v0.. [layout]...`; the setting id is the position.
pub(crate) fn decode_account_file(text: Option<&str>, profile: EditModeProfile) -> ParsedAccount {
    let format = profile.file_format();
    let mut reader = FileReader::new(text);
    if reader.is_at_end() {
        return ParsedAccount::default();
    }
    let version = match reader.read_version(&format) {
        Ok(version) => version,
        Err(problem) => return ParsedAccount::skipped(problem),
    };
    let Some(count) = reader.read_count() else {
        return ParsedAccount::skipped("no account setting count".to_owned());
    };
    let (settings, complete) = read_account_settings(&mut reader, count);
    if !complete {
        return ParsedAccount {
            settings,
            layouts: Vec::new(),
            problem: Some("account settings are missing or damaged".to_owned()),
        };
    }
    let (layouts, problem) = read_layouts(&mut reader, version, &format, ACCOUNT_LAYOUT_TYPE);
    ParsedAccount {
        settings,
        layouts,
        problem,
    }
}

fn read_account_settings(reader: &mut FileReader<'_>, count: usize) -> (Vec<EditModeValue>, bool) {
    let mut settings = Vec::new();
    for setting in 0..count {
        let Some(value) = reader.read_number() else {
            return (settings, false);
        };
        settings.push(setting_record(setting as f64, value));
    }
    (settings, true)
}

/// Slots are 0-based layout indices, -1 when unset (VERIFIED items 55, 67b).
pub(crate) fn decode_character_file(
    text: Option<&str>,
    profile: EditModeProfile,
) -> ParsedCharacter {
    let format = profile.file_format();
    let mut reader = FileReader::new(text);
    if reader.is_at_end() {
        return ParsedCharacter::default();
    }
    if format.versioned_character_file {
        return match reader.read_version(&format) {
            Ok(version) => read_versioned_character(&mut reader, version, &format),
            Err(problem) => ParsedCharacter::skipped(problem),
        };
    }
    let (slots, complete) = read_slots(&mut reader);
    ParsedCharacter {
        slots,
        problem: slot_problem(complete && reader.is_at_end()),
        ..ParsedCharacter::default()
    }
}

/// VERIFIED (item 67b): version 5 added the slots of the gamepad interface.
fn read_versioned_character(
    reader: &mut FileReader<'_>,
    version: i64,
    format: &FileFormat,
) -> ParsedCharacter {
    let mut parsed = ParsedCharacter::default();
    let mut complete;
    (parsed.slots, complete) = read_slots(reader);
    if format.third_preset_since_version_3 && version < 3 {
        for slot in parsed.slots.iter_mut().filter(|slot| **slot >= 2) {
            *slot = slot.saturating_add(1);
        }
    }
    if complete && version >= 5 {
        (parsed.gamepad_slots, complete) = read_slots(reader);
    }
    parsed.problem = slot_problem(complete);
    if complete {
        (parsed.layouts, parsed.problem) =
            read_layouts(reader, version, format, CHARACTER_LAYOUT_TYPE);
    }
    parsed
}

/// A missing slot stays unset and a slot that is not an integer reads 0; both make
/// the bank incomplete.
fn read_slots(reader: &mut FileReader<'_>) -> ([i32; 5], bool) {
    let mut slots = [UNSET_SLOT; 5];
    let mut complete = true;
    for slot in &mut slots {
        let Some(token) = reader.read_token() else {
            return (slots, false);
        };
        let value = token.parse::<i32>();
        complete &= value.is_ok();
        *slot = value.unwrap_or(0);
    }
    (slots, complete)
}

fn slot_problem(complete: bool) -> Option<String> {
    (!complete).then(|| "layout slots are missing, damaged or in an unknown format".to_owned())
}

/// Read to the end of the content. The layouts before the damage stay (VERIFIED on
/// Retail, item 68e). Retail then reads on without a new start point, which gives
/// wrong layouts; here the reader stops.
fn read_layouts(
    reader: &mut FileReader<'_>,
    version: i64,
    format: &FileFormat,
    layout_type: f64,
) -> (Vec<LayoutRow>, Option<String>) {
    let mut layouts = Vec::new();
    while !reader.is_at_end() {
        let Some(layout) = read_layout(reader, version, format, layout_type) else {
            let problem = format!("layout {} is damaged", layouts.len() + 1);
            return (layouts, Some(problem));
        };
        layouts.push(layout);
    }
    let problem = reader.damaged.then(|| "a system is damaged".to_owned());
    (layouts, problem)
}

/// `nameLength name [interfaceStyle] systemCount [system]...`. The file, not the
/// header, gives the layout type.
fn read_layout(
    reader: &mut FileReader<'_>,
    version: i64,
    format: &FileFormat,
    layout_type: f64,
) -> Option<LayoutRow> {
    let length = reader.read_count()?;
    if !(1..=format.max_name_length).contains(&length) {
        return None;
    }
    let name = reader.read_name(length)?.to_owned();
    let style = read_interface_style(reader, version)?;
    let count = reader.read_count()?;
    let mut systems = (0..count)
        .map(|_| read_system(reader, version, format))
        .collect::<Option<Vec<_>>>()?;
    // VERIFIED on Retail (item 68e): only the system without a valid id is dropped.
    systems.retain(|system| system.field("system") != Some(&EditModeValue::Nil));
    reader.damaged |= systems.len() < count;
    let spec_byte = style.number().unwrap_or(0.0);
    let value = EditModeValue::object([
        ("layoutName", EditModeValue::String(name)),
        ("layoutType", EditModeValue::Number(layout_type)),
        ("interfaceStyle", style),
        ("systems", EditModeValue::array(systems)),
    ]);
    Some(LayoutRow { value, spec_byte })
}

/// VERIFIED (item 67c): the token exists from version 4 on, and every value except 1
/// reads 0.
fn read_interface_style(reader: &mut FileReader<'_>, version: i64) -> Option<EditModeValue> {
    if version < 4 {
        return Some(EditModeValue::Nil);
    }
    let gamepad = reader.read_int()? == 1;
    Some(EditModeValue::Number(f64::from(u8::from(gamepad))))
}

/// `system systemIndex isInDefaultPosition anchor (-1 | anchor) settings`.
/// A token that is not a number reads 0 (VERIFIED on Retail, item 68e).
fn read_system(
    reader: &mut FileReader<'_>,
    version: i64,
    format: &FileFormat,
) -> Option<EditModeValue> {
    let system = reader.read_int_or_zero()?;
    let index = system_index(reader.read_int_or_zero()?);
    let in_default_position = reader.read_int_or_zero()? != 0;
    let point = reader.read_int_or_zero()?;
    let anchor = read_anchor(reader, point, version)?;
    let second_anchor = read_second_anchor(reader, version)?;
    let mut settings = decode_settings(reader.read_token()?, format.repeated_setting);
    if version == 0 && system == 13 {
        update_oldest_micro_menu(&mut settings);
    }
    // INFERRED: the status tracking bar (15) is hidden away from its default position.
    let hidden = system == 15 && !in_default_position;
    Some(EditModeValue::object([
        ("system", system_id(system)),
        ("systemIndex", index),
        ("hidden", EditModeValue::Boolean(hidden)),
        (
            "isInDefaultPosition",
            EditModeValue::Boolean(in_default_position),
        ),
        ("anchorInfo", anchor),
        ("anchorInfo2", second_anchor),
        ("settings", setting_records(settings)),
    ]))
}

fn system_id(id: i64) -> EditModeValue {
    if id < 0 {
        return EditModeValue::Nil;
    }
    EditModeValue::Number(id as f64)
}

/// The file index is 0-based and -1 is no index.
fn system_index(index: i64) -> EditModeValue {
    match index {
        -1 => EditModeValue::Nil,
        index => EditModeValue::Number(index as f64 + 1.0),
    }
}

/// -1 is no second anchor. VERIFIED on Retail: every version has this token.
fn read_second_anchor(reader: &mut FileReader<'_>, version: i64) -> Option<EditModeValue> {
    match reader.read_int_or_zero()? {
        -1 => Some(EditModeValue::Nil),
        point => read_anchor(reader, point, version),
    }
}

/// The rest of `point relativePoint relativeTo offsetX offsetY`.
fn read_anchor(reader: &mut FileReader<'_>, point: i64, version: i64) -> Option<EditModeValue> {
    let relative_point = reader.read_int_or_zero()?;
    let relative_to = match reader.read_token()? {
        // VERIFIED (items 67c, 68b): the frame has a new name since version 2.
        "MainMenuBar" if version < 2 => "MainActionBar",
        name => name,
    };
    let offset_x = reader.read_number_or_zero()?;
    let offset_y = reader.read_number_or_zero()?;
    Some(EditModeValue::object([
        ("point", frame_point(point)),
        ("relativePoint", frame_point(relative_point)),
        ("relativeTo", EditModeValue::String(relative_to.to_owned())),
        ("offsetX", EditModeValue::Number(offset_x)),
        ("offsetY", EditModeValue::Number(offset_y)),
    ]))
}

fn frame_point(value: i64) -> EditModeValue {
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
    let name = usize::try_from(value)
        .ok()
        .and_then(|index| POINTS.get(index));
    EditModeValue::String((*name.unwrap_or(&"CENTER")).to_owned())
}

/// Setting byte 34 adds 90 times its value to the previous setting (VERIFIED on
/// Retail, lane 100 Q2).
fn decode_settings(encoded: &str, repeated: RepeatedSetting) -> Vec<(u8, f64)> {
    let mut settings: Vec<(u8, f64)> = Vec::new();
    let mut weight = 1.0;
    let pairs = encoded.as_bytes().chunks_exact(2).filter_map(setting_pair);
    for (setting, chunk) in pairs {
        match (settings.last_mut(), repeated) {
            (Some((_, value)), _) if setting == ADD_TO_PREVIOUS => *value += 90.0 * chunk,
            (None, _) if setting == ADD_TO_PREVIOUS => {}
            (Some((last, value)), RepeatedSetting::Radix93) if *last == setting => {
                *value = *value * 93.0 + chunk;
            }
            (Some((last, value)), RepeatedSetting::Powers90) if *last == setting => {
                weight *= 90.0;
                *value += chunk * weight;
            }
            _ => {
                weight = 1.0;
                settings.push((setting, chunk));
            }
        }
    }
    settings
}

/// Two bytes, both counted from `#` (35). UNKNOWN: what the client does with a byte
/// outside the range; here the pair is dropped.
fn setting_pair(pair: &[u8]) -> Option<(u8, f64)> {
    let in_range = (34..=127).contains(&pair[0]) && (35..=127).contains(&pair[1]);
    in_range.then(|| (pair[0].wrapping_sub(35), f64::from(pair[1] - 35)))
}

/// VERIFIED (items 67c, 68b): version 0 stored setting 2 of system 13 without an offset of 6.
fn update_oldest_micro_menu(settings: &mut [(u8, f64)]) {
    for (_, value) in settings.iter_mut().filter(|(setting, _)| *setting == 2) {
        *value += 6.0;
    }
}

fn setting_records(settings: Vec<(u8, f64)>) -> EditModeValue {
    let records = settings
        .into_iter()
        .map(|(setting, value)| setting_record(f64::from(setting), value))
        .collect();
    EditModeValue::array(records)
}

/// Tokens between whitespace, up to the NUL terminator.
struct FileReader<'a> {
    rest: &'a str,
    /// A token was replaced by 0 or a system was dropped.
    damaged: bool,
}

fn is_separator(character: char) -> bool {
    character.is_ascii_whitespace()
}

impl<'a> FileReader<'a> {
    fn new(text: Option<&'a str>) -> Self {
        let content = text.and_then(|text| text.split('\0').next());
        Self {
            rest: content.unwrap_or_default(),
            damaged: false,
        }
    }

    fn is_at_end(&self) -> bool {
        self.rest.trim_ascii_start().is_empty()
    }

    fn read_token(&mut self) -> Option<&'a str> {
        let text = self.rest.trim_ascii_start();
        let end = text.find(is_separator).unwrap_or(text.len());
        let (token, rest) = text.split_at(end);
        self.rest = rest;
        (!token.is_empty()).then_some(token)
    }

    fn read_number(&mut self) -> Option<f64> {
        self.read_token()?.parse().ok()
    }

    fn read_int(&mut self) -> Option<i64> {
        self.read_token()?.parse().ok()
    }

    fn read_int_or_zero(&mut self) -> Option<i64> {
        let value = self.read_token()?.parse::<i64>();
        self.damaged |= value.is_err();
        Some(value.unwrap_or(0))
    }

    fn read_number_or_zero(&mut self) -> Option<f64> {
        let value = self.read_token()?.parse::<f64>();
        self.damaged |= value.is_err();
        Some(value.unwrap_or(0.0))
    }

    fn read_count(&mut self) -> Option<usize> {
        self.read_token()?.parse().ok()
    }

    /// The version, or why the file is skipped. VERIFIED: no lower limit.
    fn read_version(&mut self, format: &FileFormat) -> Result<i64, String> {
        match self.read_int() {
            Some(version) if version <= format.newest_version => Ok(version),
            Some(version) => Err(format!("format version {version} is not supported")),
            None => Err("no format version".to_owned()),
        }
    }

    /// A name of `length` bytes, which can contain spaces, between two separators.
    fn read_name(&mut self, length: usize) -> Option<&'a str> {
        let text = self.rest.strip_prefix(is_separator)?;
        let (name, rest) = text.split_at_checked(length)?;
        self.rest = rest;
        rest.starts_with(is_separator).then_some(name)
    }
}
