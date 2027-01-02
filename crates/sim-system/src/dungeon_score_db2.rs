//! Reader of the pinned WDC5 layout of `UIDungeonScoreRarity`.
use std::collections::BTreeMap;
use std::ops::Range;

use serde_json::{Value, json};

const NAME: &str = "UIDungeonScoreRarity";
const LAYOUT: u32 = 0x6242_874e;
/// Each column is a signed number of 32 bits.
const COLUMNS: [&str; 12] = [
    "ID",
    "ScoreColor",
    "DungeonScoreMin",
    "DungeonScoreMax",
    "OrderIndex",
    "KeystoneLevelMin",
    "KeystoneLevelMax",
    "Field_9_2_5_43630_007",
    "Field_9_2_5_43630_008",
    "Field_9_2_5_43630_009",
    "Field_9_2_5_43630_010",
    "Field_9_2_5_43630_011",
];

/// A decoded DB2 table.
pub struct SourceTable {
    pub layout_hash: u32,
    pub unreadable_records: usize,
    pub rows: Vec<BTreeMap<String, Value>>,
}

fn bytes(data: &[u8], offset: usize, size: usize) -> Result<&[u8], String> {
    data.get(offset..offset.checked_add(size).ok_or("DB2 offset overflow")?)
        .ok_or_else(|| format!("truncated DB2 at {offset}+{size}"))
}
fn u16_at(data: &[u8], p: usize) -> Result<usize, String> {
    Ok(u16::from_le_bytes(bytes(data, p, 2)?.try_into().unwrap()) as usize)
}
fn u32_at(data: &[u8], p: usize) -> Result<usize, String> {
    Ok(u32::from_le_bytes(bytes(data, p, 4)?.try_into().unwrap()) as usize)
}
fn u64_at(data: &[u8], p: usize) -> Result<u64, String> {
    Ok(u64::from_le_bytes(bytes(data, p, 8)?.try_into().unwrap()))
}
fn bits(data: &[u8], bit: usize, width: usize) -> Result<u64, String> {
    if width > 32 {
        return Err(format!("unsupported field bit width {width}"));
    }
    let mut value = 0u64;
    for i in 0..width {
        value |= (((*data.get((bit + i) / 8).ok_or("truncated record bits")? >> ((bit + i) % 8))
            & 1) as u64)
            << i;
    }
    Ok(value)
}
#[derive(Clone)]
struct Info {
    bit: usize,
    width: usize,
    size: usize,
    compression: usize,
    default: u32,
    array: usize,
    storage: usize,
}
#[derive(Clone)]
struct Section {
    key: u64,
    start: usize,
    count: usize,
    strings: usize,
    ids: usize,
    copies: usize,
}
fn section(data: &[u8], n: usize) -> Result<Section, String> {
    let p = 204 + 40 * n;
    Ok(Section {
        key: u64_at(data, p)?,
        start: u32_at(data, p + 8)?,
        count: u32_at(data, p + 12)?,
        strings: u32_at(data, p + 16)?,
        ids: u32_at(data, p + 24)?,
        copies: u32_at(data, p + 36)?,
    })
}
fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}
fn guard(range: Range<usize>, zero: &[Range<usize>]) -> Result<(), String> {
    if zero.iter().any(|z| overlaps(&range, z)) {
        Err(format!(
            "DB2 source range {range:?} overlaps zero-filled bytes"
        ))
    } else {
        Ok(())
    }
}
fn infos(data: &[u8], count: usize, sections: usize) -> Result<(Vec<Info>, usize), String> {
    let start = 204 + sections * 40 + count * 4;
    let info_size = u32_at(data, 188)?;
    if info_size != count * 24 {
        return Err("DB2 field descriptor count mismatch".into());
    }
    let palette_size = u32_at(data, 196)?;
    let mut v = Vec::new();
    for i in 0..count {
        let p = start + i * 24;
        v.push(Info {
            bit: u16_at(data, p)?,
            width: u16_at(data, p + 2)?,
            size: u32_at(data, p + 4)?,
            compression: u32_at(data, p + 8)?,
            default: u32_at(data, p + 12)? as u32,
            array: u32_at(data, p + 20)?,
            storage: 0,
        });
    }
    let mut cursor = start + info_size;
    for ty in [3, 4] {
        for info in &mut v {
            if info.compression == ty {
                info.storage = cursor;
                cursor += info.size;
            }
        }
    }
    if cursor != start + info_size + palette_size {
        return Err("DB2 palette size mismatch".into());
    }
    for info in &mut v {
        if info.compression == 2 {
            info.storage = cursor;
            cursor += info.size;
        }
    }
    if cursor != start + info_size + palette_size + u32_at(data, 192)? {
        return Err("DB2 common-data size mismatch".into());
    }
    bytes(data, 0, cursor)?;
    Ok((v, cursor))
}
fn raw_value(data: &[u8], record: &[u8], record_id: u32, info: &Info) -> Result<u32, String> {
    let raw = bits(record, info.bit, info.width)?;
    match info.compression {
        0 | 1 => Ok(raw as u32),
        5 => {
            let negative = info.width > 0 && raw & (1u64 << (info.width - 1)) != 0;
            Ok((raw as i64 - if negative { 1i64 << info.width } else { 0 }) as u32)
        }
        2 => common_value(data, info, record_id),
        3 | 4 if info.compression == 3 || info.array == 1 => {
            Ok(u32_at(data, info.storage + raw as usize * 4)? as u32)
        }
        4 => Err("DB2 array size mismatch".into()),
        other => Err(format!("unsupported DB2 field compression {other}")),
    }
}

fn common_value(data: &[u8], info: &Info, record_id: u32) -> Result<u32, String> {
    for p in (info.storage..info.storage + info.size).step_by(8) {
        if u32_at(data, p)? as u32 == record_id {
            return Ok(u32_at(data, p + 4)? as u32);
        }
    }
    Ok(info.default)
}

/// `{record ID: (place in the section, ID of the record that has the values)}`
fn record_places(
    data: &[u8],
    sec: &Section,
    record_size: usize,
    info: &[Info],
) -> Result<BTreeMap<u32, (usize, u32)>, String> {
    let id_at = sec.start + sec.count * record_size + sec.strings;
    if sec.ids != 0 && sec.ids != sec.count * 4 {
        return Err("invalid DB2 ID list size".into());
    }
    let mut records = BTreeMap::new();
    for index in 0..sec.count {
        let id = if sec.ids > 0 {
            u32_at(data, id_at + index * 4)? as u32
        } else {
            let record = bytes(data, sec.start + index * record_size, record_size)?;
            raw_value(data, record, 0, &info[0])?
        };
        records.insert(id, (index, id));
    }
    let copy_at = id_at + sec.ids;
    for i in 0..sec.copies {
        let id = u32_at(data, copy_at + i * 8)? as u32;
        let source = u32_at(data, copy_at + i * 8 + 4)? as u32;
        let (index, _) = *records
            .get(&source)
            .ok_or_else(|| format!("missing DB2 copy source {source}"))?;
        records.insert(id, (index, source));
    }
    Ok(records)
}

fn decode_rows(
    data: &[u8],
    sec: &Section,
    info: &[Info],
) -> Result<Vec<BTreeMap<String, Value>>, String> {
    let record_size = u32_at(data, 144)?;
    let mut rows = Vec::new();
    for (id, (index, source)) in record_places(data, sec, record_size, info)? {
        let record = bytes(data, sec.start + index * record_size, record_size)?;
        let mut columns = BTreeMap::from([("ID".to_owned(), json!(id))]);
        for (name, info) in COLUMNS.iter().zip(info) {
            let value = raw_value(data, record, source, info)? as i32;
            columns.insert((*name).to_owned(), json!(value));
        }
        rows.push(columns);
    }
    Ok(rows)
}

/// Decode every record. All records must be in the readable first section.
pub fn decode(data: &[u8], zero: &[Range<usize>]) -> Result<SourceTable, String> {
    if bytes(data, 0, 4)? != b"WDC5" {
        return Err(format!("{NAME}: expected WDC5"));
    }
    let layout_hash = u32_at(data, 156)? as u32;
    if layout_hash != LAYOUT {
        return Err(format!(
            "{NAME}: DB2 layout {layout_hash:08X}, expected {LAYOUT:08X}"
        ));
    }
    let count = u32_at(data, 140)?;
    let section_count = u32_at(data, 200)?;
    if count != COLUMNS.len() || section_count == 0 {
        return Err(format!("{NAME}: DB2 field/section count mismatch"));
    }
    let sections = (0..section_count)
        .map(|i| section(data, i))
        .collect::<Result<Vec<_>, _>>()?;
    if sections[0].key != 0 {
        return Err(format!("{NAME}: first DB2 section is encrypted"));
    }
    let (info, metadata_end) = infos(data, count, section_count)?;
    let first_end = sections.get(1).map_or(data.len(), |s| s.start);
    if metadata_end > sections[0].start || first_end > data.len() || first_end < sections[0].start {
        return Err(format!("{NAME}: invalid first DB2 section bounds"));
    }
    guard(0..first_end, zero)?;
    let flags = u16_at(data, 172)?;
    if flags != 0 && flags != 4 {
        return Err(format!("{NAME}: unsupported DB2 flags {flags}"));
    }
    let rows = decode_rows(data, &sections[0], &info)?;
    if rows.len() != u32_at(data, 136)? {
        return Err(format!(
            "{NAME}: decoded record count does not match table header"
        ));
    }
    let unreadable_records = sections
        .iter()
        .skip(1)
        .filter(|s| zero.iter().any(|z| z.start <= s.start && s.start < z.end))
        .map(|s| s.count)
        .sum();
    Ok(SourceTable {
        layout_hash,
        unreadable_records,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One record whose columns are 7, -1, 2, 3 and so on.
    fn table() -> Vec<u8> {
        const START: usize = 204 + 40 + 12 * 4 + 12 * 24;
        let mut db2 = vec![0u8; START + 48];
        db2[..4].copy_from_slice(b"WDC5");
        for (at, value) in [
            (136, 1),
            (140, 12),
            (144, 48),
            (156, LAYOUT),
            (188, 12 * 24),
            (200, 1),
            (212, START as u32),
            (216, 1),
        ] {
            db2[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        for column in 0..12usize {
            let info = 204 + 40 + 12 * 4 + column * 24;
            db2[info..info + 2].copy_from_slice(&(column as u16 * 32).to_le_bytes());
            db2[info + 2..info + 4].copy_from_slice(&32u16.to_le_bytes());
            let value = [7, -1].get(column).copied().unwrap_or(column as i32);
            let at = START + column * 4;
            db2[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        db2
    }

    #[test]
    fn a_record_has_its_signed_columns() {
        let decoded = decode(&table(), &[]).unwrap();
        assert_eq!(decoded.rows.len(), 1);
        assert_eq!(decoded.rows[0]["ID"], 7);
        assert_eq!(decoded.rows[0]["ScoreColor"], -1);
        assert_eq!(decoded.rows[0]["Field_9_2_5_43630_011"], 11);
    }

    #[test]
    fn a_zero_filled_record_is_an_error() {
        let db2 = table();
        let last = db2.len() - 1;
        let error = decode(&db2, &[last..last + 1]).err().unwrap();
        assert!(error.contains("zero-filled"), "{error}");
    }
}
