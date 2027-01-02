//! Generator for atlas_data.rs from WoW CSV exports.
//!
//! Reads from the folder in `WOW_SIM_CSV_DIR`:
//!   - UiTextureAtlas.csv
//!   - UiTextureAtlasElement.csv
//!   - UiTextureAtlasMember.csv
//!   - UiTextureAtlasElementSliceData.csv
//!   - UiCanvas.csv
//!   - UiTextureAtlasSet.csv (not with `--no-atlas-sets`)
//!   - listfile.csv
//!
//! Generates: crates/sim-data-profile/data/blizzard/atlas.rs
//!
//! The table has one entry for each element name, with the member the client
//! uses, and one `hires:` entry where it has other art for high resolution.

#[path = "gen_atlas_selection.rs"]
mod selection;
#[cfg(test)]
#[path = "gen_atlas_tests.rs"]
mod tests;

use super::csv_util::read_csv_records;
use super::csv_util::{parse_csv_line, wow_data_dir};
use selection::{Candidate, HIGH_RESOLUTION_CANVAS, PREFERRED_CANVAS};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Options {
    /// Explicit CSV directory; never uses the retail slice override.
    #[arg(long)]
    csv_dir: Option<PathBuf>,
    /// Skip atlas-set filtering for exports without atlas sets.
    #[arg(long)]
    no_atlas_sets: bool,
    #[arg(long)]
    listfile: Option<PathBuf>,
    #[arg(long, default_value = "crates/sim-data-profile/data/blizzard/atlas.rs")]
    output: PathBuf,
    #[arg(
        long,
        default_value = "crates/sim-data-profile/data/blizzard/atlas_elements.rs"
    )]
    elements_output: PathBuf,
}

pub fn run(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let wow_data = options.csv_dir.clone().map_or_else(wow_data_dir, Ok)?;
    let listfile = options
        .listfile
        .clone()
        .unwrap_or_else(|| wow_data.join("listfile.csv"));
    let slices = if options.csv_dir.is_some() {
        wow_data.join("UiTextureAtlasElementSliceData.csv")
    } else {
        slice_data_path(&wow_data)
    };
    let atlas_data = load_atlas_data(&wow_data, &listfile, &slices, options.no_atlas_sets)?;
    let output = generate_output_files(&atlas_data, &options.output, &options.elements_output)?;
    println!(
        "Generated {} atlas entries ({} elements with members skipped), {} element mappings",
        output.count, output.skipped, output.elem_count
    );
    println!("Output: {}", output.output_path.display());
    Ok(())
}

struct AtlasData {
    listfile: HashMap<u32, String>,
    atlases: HashMap<u32, AtlasEntry>,
    elements: HashMap<u32, String>,
    slices: HashMap<u32, SliceEntry>,
    members: Vec<MemberEntry>,
    canvases: HashMap<u32, Canvas>,
    /// The optional atlas set the client loads next to set 0.
    wanted_set: u32,
}

/// The screen size that art on a canvas is made for.
#[derive(Clone, Copy)]
struct Canvas {
    width: u32,
    height: u32,
}

struct GeneratedOutput {
    count: u32,
    skipped: u32,
    elem_count: u32,
    output_path: PathBuf,
}

fn load_atlas_data(
    wow_data: &Path,
    listfile_path: &Path,
    slices_path: &Path,
    no_atlas_sets: bool,
) -> Result<AtlasData, Box<dyn std::error::Error>> {
    println!("Loading listfile...");
    let listfile = load_listfile(listfile_path)?;
    println!("  {} entries", listfile.len());

    println!("Loading UiTextureAtlas...");
    let atlases = load_atlas(&wow_data.join("UiTextureAtlas.csv"), no_atlas_sets)?;
    println!("  {} entries", atlases.len());

    println!("Loading UiTextureAtlasElement...");
    let elements = load_elements(&wow_data.join("UiTextureAtlasElement.csv"))?;
    println!("  {} entries", elements.len());

    println!("Loading UiTextureAtlasElementSliceData...");
    let slices = load_slices(slices_path, &elements)?;
    println!("  {} entries", slices.len());

    println!("Loading UiTextureAtlasMember...");
    let members = load_members(&wow_data.join("UiTextureAtlasMember.csv"))?;
    println!("  {} entries", members.len());

    let canvases = load_canvases(&wow_data.join("UiCanvas.csv"))?;
    let wanted_set = if no_atlas_sets {
        0
    } else {
        load_wanted_set(&wow_data.join("UiTextureAtlasSet.csv"))?
    };

    Ok(AtlasData {
        listfile,
        atlases,
        elements,
        slices,
        members,
        canvases,
        wanted_set,
    })
}

fn load_canvases(path: &Path) -> Result<HashMap<u32, Canvas>, Box<dyn std::error::Error>> {
    let records = read_csv_records(BufReader::new(File::open(path)?))?;
    let header = parse_csv_line(records.first().ok_or("empty UiCanvas CSV")?);
    let column = |name: &str| {
        header
            .iter()
            .position(|column| column == name)
            .ok_or_else(|| format!("UiCanvas CSV missing required column '{name}'"))
    };
    let (id, width, height) = (column("ID")?, column("Width")?, column("Height")?);
    records[1..]
        .iter()
        .map(
            |record| -> Result<(u32, Canvas), Box<dyn std::error::Error>> {
                let fields = parse_csv_line(record);
                let field = |index: usize| -> Result<u32, Box<dyn std::error::Error>> {
                    Ok(fields.get(index).ok_or("short UiCanvas CSV row")?.parse()?)
                };
                let canvas = Canvas {
                    width: field(width)?,
                    height: field(height)?,
                };
                Ok((field(id)?, canvas))
            },
        )
        .collect()
}

/// Set 1 if `UiTextureAtlasSet` has the row with ID 1, else set 0.
fn load_wanted_set(path: &Path) -> Result<u32, Box<dyn std::error::Error>> {
    let records = read_csv_records(BufReader::new(File::open(path)?))?;
    let header = parse_csv_line(records.first().ok_or("empty UiTextureAtlasSet CSV")?);
    let id = header
        .iter()
        .position(|column| column == "ID")
        .ok_or("UiTextureAtlasSet CSV missing required column 'ID'")?;
    let has_set_1 = records[1..]
        .iter()
        .any(|record| parse_csv_line(record).get(id).is_some_and(|id| id == "1"));
    Ok(u32::from(has_set_1))
}

fn slice_data_path(wow_data: &Path) -> std::path::PathBuf {
    let local = Path::new("data/blizzard/db2/UiTextureAtlasElementSliceData.csv");
    if local.exists() {
        local.to_path_buf()
    } else {
        wow_data.join("UiTextureAtlasElementSliceData.csv")
    }
}

fn generate_output_files(
    atlas_data: &AtlasData,
    output_path: &Path,
    elem_path: &Path,
) -> Result<GeneratedOutput, Box<dyn std::error::Error>> {
    println!("Generating atlas_data.rs...");
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if let Some(parent) = elem_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut out = File::create(output_path)?;

    write_header(&mut out)?;
    write_lookup_fn(&mut out)?;
    let (count, skipped) = write_atlas_entries(&mut out, atlas_data)?;
    write_slice_lookup(&mut out, &atlas_data.slices)?;

    let mut elem_out = File::create(elem_path)?;
    let elem_count = write_element_map(&mut elem_out, &atlas_data.elements)?;
    super::direct_maps::convert_file(output_path)?;
    super::direct_maps::convert_file(elem_path)?;

    Ok(GeneratedOutput {
        count,
        skipped,
        elem_count,
        output_path: output_path.to_path_buf(),
    })
}

fn write_header(out: &mut File) -> std::io::Result<()> {
    writeln!(out, "//! Auto-generated atlas data from WoW CSV exports.")?;
    writeln!(
        out,
        "//! Do not edit manually - regenerate with: wow-cli generate atlas"
    )?;
    writeln!(out)?;
    writeln!(out, "use phf::phf_map;")?;
    writeln!(out)?;
    write_atlas_structs(out)?;
    write_atlas_lookup_struct(out)?;
    Ok(())
}

fn write_atlas_structs(out: &mut File) -> std::io::Result<()> {
    write_literal_lines(out, ATLAS_INFO_STRUCT)?;
    write_literal_lines(out, ATLAS_SLICE_MODE_ENUM)?;
    write_literal_lines(out, ATLAS_SLICE_INFO_STRUCT)?;
    Ok(())
}

const ATLAS_INFO_STRUCT: &[&str] = &[
    "#[derive(Debug, Clone)]",
    "pub struct AtlasInfo {",
    "    pub file: &'static str,",
    "    pub width: f32,",
    "    pub height: f32,",
    "    /// The member rectangle in texels: not scaled, without the override.",
    "    pub raw_size: (u32, u32),",
    "    pub left_tex_coord: f32,",
    "    pub right_tex_coord: f32,",
    "    pub top_tex_coord: f32,",
    "    pub bottom_tex_coord: f32,",
    "    pub tiles_horizontally: bool,",
    "    pub tiles_vertically: bool,",
    "    /// `width`/`height` are logical sizes. This says that they come from the",
    "    /// member's OverrideWidth/Height, not from its rectangle.",
    "    pub size_is_override: bool,",
    "}",
    "",
];

const ATLAS_SLICE_MODE_ENUM: &[&str] = &[
    "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
    "pub enum AtlasSliceMode {",
    "    Stretch,",
    "    Tile,",
    "}",
    "",
];

const ATLAS_SLICE_INFO_STRUCT: &[&str] = &[
    "#[derive(Debug, Clone, Copy)]",
    "pub struct AtlasSliceInfo {",
    "    pub left: u32,",
    "    pub top: u32,",
    "    pub right: u32,",
    "    pub bottom: u32,",
    "    pub mode: AtlasSliceMode,",
    "}",
    "",
];

const ATLAS_LOOKUP_STRUCT: &[&str] = &[
    "pub struct AtlasLookup {",
    "    pub info: &'static AtlasInfo,",
    "    pub is_2x_fallback: bool,",
    "    /// Logical size of the element when the texels come from its high",
    "    /// resolution entry.",
    "    pub logical_size: Option<(f32, f32)>,",
    "}",
    "",
    "impl AtlasLookup {",
    "    pub fn width(&self) -> f32 {",
    "        self.logical_size.map_or(self.info.width, |(width, _)| width)",
    "    }",
    "",
    "    pub fn height(&self) -> f32 {",
    "        self.logical_size",
    "            .map_or(self.info.height, |(_, height)| height)",
    "    }",
    "}",
    "",
];

fn write_literal_lines(out: &mut File, lines: &[&str]) -> std::io::Result<()> {
    for line in lines {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

fn write_atlas_lookup_struct(out: &mut File) -> std::io::Result<()> {
    write_literal_lines(out, ATLAS_LOOKUP_STRUCT)
}

fn write_lookup_fn(out: &mut File) -> std::io::Result<()> {
    write_get_atlas_info_fn(out)?;
    write_get_atlas_slice_info_fn(out)?;
    write_atlas_db_header(out)?;
    Ok(())
}

fn write_get_atlas_info_fn(out: &mut File) -> std::io::Result<()> {
    write_literal_lines(out, GET_ATLAS_INFO_FN)
}

const GET_ATLAS_INFO_FN: &[&str] = &[
    "/// Find an element name, ignoring letter case. Member names find nothing.",
    "pub fn get_atlas_info(name: &str) -> Option<AtlasLookup> {",
    "    let info = ATLAS_DB.get(&name.to_lowercase() as &str)?;",
    "    Some(AtlasLookup {",
    "        info,",
    "        is_2x_fallback: false,",
    "        logical_size: None,",
    "    })",
    "}",
    "",
];

const ATLAS_DB_HEADER: &[&str] =
    &["pub static ATLAS_DB: phf::Map<&'static str, AtlasInfo> = phf_map! {"];

const ATLAS_SLICE_DB_HEADER: &[&str] = &[
    "",
    "pub static ATLAS_SLICE_DB: phf::Map<&'static str, AtlasSliceInfo> = phf_map! {",
];

fn write_get_atlas_slice_info_fn(out: &mut File) -> std::io::Result<()> {
    writeln!(
        out,
        "pub fn get_atlas_slice_info(name: &str) -> Option<AtlasSliceInfo> {{"
    )?;
    writeln!(out, "    let lower = name.to_lowercase();")?;
    writeln!(out, "    ATLAS_SLICE_DB.get(&lower as &str).copied()")?;
    writeln!(out, "}}")?;
    writeln!(out)?;
    Ok(())
}

fn write_atlas_db_header(out: &mut File) -> std::io::Result<()> {
    write_literal_lines(out, ATLAS_DB_HEADER)
}

fn write_atlas_entries(
    out: &mut File,
    data: &AtlasData,
) -> Result<(u32, u32), Box<dyn std::error::Error>> {
    let mut count = 0u32;
    let mut skipped = 0u32;
    let mut entries: BTreeMap<(usize, bool), String> = BTreeMap::new();

    for (element_id, candidates) in candidates_by_element(data)? {
        let name = data.elements[&element_id].to_lowercase();
        match element_entries(data, &name, candidates)? {
            Some(chosen) => entries.extend(chosen),
            None => skipped += 1,
        }
    }
    // Table order of the chosen members keeps regenerated tables comparable.
    for line in entries.values() {
        writeln!(out, "    {line}")?;
        count += 1;
    }

    writeln!(out, "}};")?;
    Ok((count, skipped))
}

/// The members of each named element, in row ID order, with their table position.
fn candidates_by_element(
    data: &AtlasData,
) -> Result<BTreeMap<u32, Vec<(usize, Candidate<'_>)>>, Box<dyn std::error::Error>> {
    let mut by_element: BTreeMap<u32, Vec<_>> = BTreeMap::new();
    for (position, member) in data.members.iter().enumerate() {
        if !data.elements.contains_key(&member.element_id) {
            continue;
        }
        let Some(atlas) = data.atlases.get(&member.atlas_id) else {
            continue;
        };
        let canvas_id = match member.canvas_id {
            0 => atlas.canvas_id,
            id => id,
        };
        let canvas = data.canvases.get(&canvas_id).copied();
        let candidate = Candidate {
            member,
            atlas,
            canvas_id,
            canvas,
        };
        by_element
            .entry(member.element_id)
            .or_default()
            .push((position, candidate));
    }
    // The client keeps the order of the DB2 file. Its plain records are in
    // ascending row ID order.
    for members in by_element.values_mut() {
        members.sort_by_key(|(_, candidate)| candidate.member.id);
    }
    Ok(by_element)
}

/// The table lines of one element, keyed for output order; `None` if the client
/// can use no member or the chosen atlas has file ID 0.
fn element_entries(
    data: &AtlasData,
    name: &str,
    members: Vec<(usize, Candidate)>,
) -> Result<Option<Vec<((usize, bool), String)>>, Box<dyn std::error::Error>> {
    let mut candidates: Vec<_> = members.iter().map(|(_, candidate)| *candidate).collect();
    selection::drop_placeholders(&mut candidates);
    let choose = |preferred: u32| {
        let canvas = data
            .canvases
            .get(&preferred)
            .ok_or_else(|| format!("UiCanvas CSV has no canvas {preferred}"))?;
        Ok::<_, String>(selection::choose(
            &candidates,
            data.wanted_set,
            preferred,
            canvas.height,
        ))
    };
    let position = |chosen: &Candidate| {
        members
            .iter()
            .find(|(_, candidate)| std::ptr::eq(candidate.member, chosen.member))
            .map_or(0, |(position, _)| *position)
    };

    let Some(chosen) = choose(PREFERRED_CANVAS)? else {
        return Ok(None);
    };
    let Some(line) = format_atlas_entry(name, &chosen, &data.listfile) else {
        return Ok(None);
    };
    let mut lines = vec![((position(&chosen), false), line)];

    let high_resolution = choose(HIGH_RESOLUTION_CANVAS)?.filter(|high| {
        high.canvas_id == HIGH_RESOLUTION_CANVAS && !std::ptr::eq(high.member, chosen.member)
    });
    if let Some(high) = high_resolution
        && let Some(line) = format_atlas_entry(&format!("hires:{name}"), &high, &data.listfile)
    {
        lines.push(((position(&high), true), line));
    }
    Ok(Some(lines))
}

fn write_slice_lookup(
    out: &mut File,
    slices: &HashMap<u32, SliceEntry>,
) -> Result<(), Box<dyn std::error::Error>> {
    write_literal_lines(out, ATLAS_SLICE_DB_HEADER)?;

    for slice in sorted_slices(slices) {
        write_slice_entry(out, slice)?;
    }

    writeln!(out, "}};")?;
    Ok(())
}

fn sorted_slices(slices: &HashMap<u32, SliceEntry>) -> Vec<&SliceEntry> {
    let mut sorted: Vec<_> = slices.iter().collect();
    sorted.sort_by_key(|(id, _)| *id);
    sorted.into_iter().map(|(_id, slice)| slice).collect()
}

fn write_slice_entry(out: &mut File, slice: &SliceEntry) -> std::io::Result<()> {
    let Some(mode) = atlas_slice_mode_name(slice.mode) else {
        return Ok(());
    };

    writeln!(
        out,
        "    \"{}\" => AtlasSliceInfo {{ left: {}u32, top: {}u32, right: {}u32, bottom: {}u32, mode: {} }},",
        slice.name, slice.left, slice.top, slice.right, slice.bottom, mode
    )
}

fn atlas_slice_mode_name(mode: u8) -> Option<&'static str> {
    match mode {
        0 => Some("AtlasSliceMode::Stretch"),
        1 => Some("AtlasSliceMode::Tile"),
        _ => None,
    }
}

fn format_atlas_entry(
    key: &str,
    chosen: &Candidate,
    listfile: &HashMap<u32, String>,
) -> Option<String> {
    let atlas = chosen.atlas;
    // File ID 0 names no file, so SetAtlas fails. A file without a listfile path
    // keeps its member and size, and is named by its ID.
    if atlas.file_data_id == 0 {
        return None;
    }
    let file_path = listfile
        .get(&atlas.file_data_id)
        .cloned()
        .unwrap_or_else(|| format!("filedataid/{}.blp", atlas.file_data_id));

    let wow_path = normalize_atlas_path(&file_path);
    Some(render_atlas_entry(key, &wow_path, chosen))
}

fn render_atlas_entry(key: &str, wow_path: &str, chosen: &Candidate) -> String {
    let Candidate {
        member,
        atlas,
        canvas,
        ..
    } = *chosen;
    let (left, right, top, bottom) = compute_tex_coords(member, atlas);
    let key = key.replace('\\', "\\\\").replace('"', "\\\"");
    let (width, height) = logical_size(member, canvas);
    let (raw_width, raw_height) = raw_size(member);
    let tiles_h = (member.flags & 0x4) != 0;
    let tiles_v = (member.flags & 0x2) != 0;
    let size_is_override = member.override_width > 0 || member.override_height > 0;

    format!(
        "\"{key}\" => AtlasInfo {{ file: r\"{wow_path}\", width: {width:?}, height: {height:?}, \
         raw_size: ({raw_width}, {raw_height}), \
         left_tex_coord: {left:.6}, right_tex_coord: {right:.6}, \
         top_tex_coord: {top:.6}, bottom_tex_coord: {bottom:.6}, \
         tiles_horizontally: {tiles_h}, tiles_vertically: {tiles_v}, \
         size_is_override: {size_is_override} }},"
    )
}

/// The member rectangle in texels.
fn raw_size(member: &MemberEntry) -> (u32, u32) {
    (member.right - member.left, member.bottom - member.top)
}

/// The override size, else the rectangle size, scaled from the member's canvas
/// to the 1024x768 base. Without a canvas row it is not scaled. A fraction is
/// kept.
fn logical_size(member: &MemberEntry, canvas: Option<Canvas>) -> (f32, f32) {
    let pick = |given: u32, rect: u32| if given > 0 { given } else { rect } as f32;
    let (raw_width, raw_height) = raw_size(member);
    let width = pick(member.override_width, raw_width);
    let height = pick(member.override_height, raw_height);
    match canvas {
        Some(canvas) => (
            width * 1024.0 / canvas.width as f32,
            height * 768.0 / canvas.height as f32,
        ),
        None => (width, height),
    }
}

fn normalize_atlas_path(file_path: &str) -> String {
    let wow_path = file_path
        .trim_end_matches(".blp")
        .trim_end_matches(".BLP")
        .replace('/', "\\");
    if let Some(rest) = wow_path.strip_prefix("interface") {
        format!("Interface{rest}")
    } else {
        wow_path
    }
}

fn compute_tex_coords(member: &MemberEntry, atlas: &AtlasEntry) -> (f32, f32, f32, f32) {
    let left = member.left as f32 / atlas.width as f32;
    let right = member.right as f32 / atlas.width as f32;
    let top = member.top as f32 / atlas.height as f32;
    let bottom = member.bottom as f32 / atlas.height as f32;
    (left, right, top, bottom)
}

struct AtlasEntry {
    file_data_id: u32,
    width: u32,
    height: u32,
    set_id: Option<u32>,
    canvas_id: u32,
}

struct MemberEntry {
    id: u32,
    name: String,
    element_id: u32,
    atlas_id: u32,
    left: u32,
    right: u32,
    top: u32,
    bottom: u32,
    override_width: u32,
    override_height: u32,
    flags: u32,
    canvas_id: u32,
}

struct SliceEntry {
    name: String,
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
    mode: u8,
}

fn load_listfile(path: &Path) -> Result<HashMap<u32, String>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut map = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        if let Some((id_str, path)) = line.split_once(';')
            && let Ok(id) = id_str.parse::<u32>()
        {
            map.insert(id, path.to_string());
        }
    }
    Ok(map)
}

fn load_atlas(
    path: &Path,
    no_atlas_sets: bool,
) -> Result<HashMap<u32, AtlasEntry>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut map = HashMap::new();

    let mut records = read_csv_records(reader)?.into_iter();
    let header = records.next().ok_or("empty atlas CSV")?;
    let columns = AtlasColumns::parse(&header, no_atlas_sets)?;
    for (index, record) in records.enumerate() {
        let (id, entry) = columns.parse_row(&record, index + 2)?;
        map.insert(id, entry);
    }
    Ok(map)
}

const ATLAS_COLUMNS: [&str; 6] = [
    "ID",
    "FileDataID",
    "UiTextureAtlasSetID",
    "AtlasWidth",
    "AtlasHeight",
    "UiCanvasID",
];

struct AtlasColumns {
    indices: [Option<usize>; 6],
    count: usize,
}

impl AtlasColumns {
    fn parse(header: &str, no_atlas_sets: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let columns = parse_csv_line(header);
        let mut indices = [None; 6];
        for (slot, name) in ATLAS_COLUMNS.iter().enumerate() {
            if slot == 2 && no_atlas_sets {
                continue;
            }
            indices[slot] = Some(
                columns
                    .iter()
                    .position(|column| column == name)
                    .ok_or_else(|| format!("atlas CSV missing required column '{name}'"))?,
            );
        }
        Ok(Self {
            indices,
            count: columns.len(),
        })
    }

    fn parse_row(
        &self,
        line: &str,
        row: usize,
    ) -> Result<(u32, AtlasEntry), Box<dyn std::error::Error>> {
        let fields = parse_csv_line(line);
        if fields.len() != self.count {
            return Err(format!(
                "atlas CSV row {row}: expected {} columns, got {}",
                self.count,
                fields.len()
            )
            .into());
        }
        let mut values = [0u32; 6];
        for (slot, index) in self.indices.iter().enumerate() {
            let Some(index) = index else { continue };
            values[slot] = fields[*index].parse().map_err(|error| {
                format!(
                    "atlas CSV row {row}, column '{}': {error}",
                    ATLAS_COLUMNS[slot]
                )
            })?;
        }
        let [id, file_data_id, set_id, width, height, canvas_id] = values;
        Ok((
            id,
            AtlasEntry {
                file_data_id,
                width,
                height,
                set_id: self.indices[2].map(|_| set_id),
                canvas_id,
            },
        ))
    }
}

fn load_elements(path: &Path) -> Result<HashMap<u32, String>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut map = HashMap::new();

    for (i, line) in read_csv_records(reader)?.into_iter().enumerate() {
        if i == 0 {
            continue;
        }

        // Names with spaces are quoted in the export.
        let fields = parse_csv_line(&line);
        if fields.len() >= 2 {
            let name = fields[0].clone();
            let id: u32 = fields[1].parse()?;
            map.insert(id, name);
        }
    }
    Ok(map)
}

/// Write element ID → atlas name map (for numeric atlas lookups like iconElementID).
fn write_element_map(
    out: &mut File,
    elements: &HashMap<u32, String>,
) -> Result<u32, Box<dyn std::error::Error>> {
    write_element_map_header(out)?;
    let count = write_element_entries(out, elements)?;
    writeln!(out, "}};")?;
    Ok(count)
}

fn write_element_map_header(out: &mut File) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(out, "//! Auto-generated atlas element ID → name map.")?;
    writeln!(
        out,
        "//! Do not edit manually - regenerate with: wow-cli generate atlas"
    )?;
    writeln!(out)?;
    writeln!(out, "use phf::phf_map;")?;
    writeln!(out)?;
    writeln!(
        out,
        "pub fn get_atlas_name_by_element_id(id: u32) -> Option<&'static str> {{"
    )?;
    writeln!(out, "    ATLAS_ELEMENT_DB.get(&id).copied()")?;
    writeln!(out, "}}")?;
    writeln!(out)?;
    writeln!(
        out,
        "/// Each element ID with its atlas name, in no fixed order."
    )?;
    writeln!(
        out,
        "pub fn atlas_elements() -> impl Iterator<Item = (u32, &'static str)> {{"
    )?;
    writeln!(
        out,
        "    ATLAS_ELEMENT_DB.entries().map(|(&id, &name)| (id, name))"
    )?;
    writeln!(out, "}}")?;
    writeln!(out)?;
    writeln!(
        out,
        "static ATLAS_ELEMENT_DB: phf::Map<u32, &'static str> = phf_map! {{"
    )?;
    Ok(())
}

fn write_element_entries(
    out: &mut File,
    elements: &HashMap<u32, String>,
) -> Result<u32, Box<dyn std::error::Error>> {
    let mut sorted: Vec<_> = elements.iter().collect();
    sorted.sort_by_key(|(id, _)| *id);

    let mut count = 0u32;
    for (id, name) in &sorted {
        let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
        writeln!(out, "    {}u32 => \"{}\",", id, escaped)?;
        count += 1;
    }
    Ok(count)
}

fn load_members(path: &Path) -> Result<Vec<MemberEntry>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut entries = Vec::new();

    for (i, line) in read_csv_records(reader)?.into_iter().enumerate() {
        if i == 0 {
            continue;
        }

        let fields = parse_csv_line(&line);
        if fields.len() < 14 {
            return Err(format!(
                "member CSV row {}: missing UiCanvasID (expected at least 14 columns, got {})",
                i + 1,
                fields.len()
            )
            .into());
        }
        entries.push(MemberEntry {
            id: fields[1].parse()?,
            name: fields[0].clone(),
            element_id: fields[9].parse()?,
            atlas_id: fields[2].parse()?,
            left: fields[5].parse()?,
            right: fields[6].parse()?,
            top: fields[7].parse()?,
            bottom: fields[8].parse()?,
            override_width: fields[10].parse().unwrap_or(0),
            override_height: fields[11].parse().unwrap_or(0),
            flags: fields[12].parse().unwrap_or(0),
            canvas_id: fields[13]
                .parse()
                .map_err(|error| format!("member CSV row {}, UiCanvasID: {error}", i + 1))?,
        });
    }
    Ok(entries)
}

fn load_slices(
    path: &Path,
    elements: &HashMap<u32, String>,
) -> Result<HashMap<u32, SliceEntry>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut entries = HashMap::new();

    for (i, line) in read_csv_records(reader)?.into_iter().enumerate() {
        if i == 0 {
            continue;
        }

        let fields = parse_csv_line(&line);
        if fields.len() >= 7 {
            let element_id: u32 = fields[1].parse()?;
            let Some(name) = elements.get(&element_id) else {
                continue;
            };
            entries.insert(
                element_id,
                SliceEntry {
                    name: name.to_lowercase(),
                    left: fields[2].parse()?,
                    top: fields[3].parse()?,
                    right: fields[4].parse()?,
                    bottom: fields[5].parse()?,
                    mode: fields[6].parse()?,
                },
            );
        }
    }
    Ok(entries)
}
