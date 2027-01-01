//! Write `phf_map!` tables as direct `phf::Map` data.
//!
//! The macro parses each row and calculates the hash in each build. The direct data needs neither.
//! A table has one row on each line, `KEY => VALUE,`, with a plain string or a `u32` as key.

use std::error::Error;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Options {
    /// Rust files with `phf_map!` tables; they are changed in place
    #[arg(required = true)]
    files: Vec<PathBuf>,
}

pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    options.files.iter().try_for_each(|file| convert_file(file))
}

pub fn convert_file(path: &Path) -> Result<(), Box<dyn Error>> {
    let source = std::fs::read_to_string(path)?;
    let direct = direct_maps(&source).map_err(|error| format!("{}: {error}", path.display()))?;
    std::fs::write(path, direct)?;
    Ok(())
}

fn direct_maps(source: &str) -> Result<String, Box<dyn Error>> {
    let mut output = String::with_capacity(source.len());
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        if line == "use phf::phf_map;" {
            continue;
        }
        let Some(declaration) = line.strip_suffix("phf_map! {") else {
            output.push_str(line);
            output.push('\n');
            continue;
        };
        let rows: Vec<&str> = lines.by_ref().take_while(|row| *row != "};").collect();
        output.push_str(declaration);
        output.push_str(&direct_map(&rows)?);
        output.push_str(";\n");
    }
    Ok(output)
}

fn direct_map(rows: &[&str]) -> Result<String, Box<dyn Error>> {
    let rows = rows
        .iter()
        .map(|row| split_row(row).ok_or_else(|| format!("not a table row: {row}")))
        .collect::<Result<Vec<_>, _>>()?;
    if rows.iter().all(|(key, _)| key.starts_with('"')) {
        string_map(&rows)
    } else {
        number_map(&rows)
    }
}

fn split_row(row: &str) -> Option<(&str, &str)> {
    row.trim_start().strip_suffix(',')?.split_once(" => ")
}

fn string_map(rows: &[(&str, &str)]) -> Result<String, Box<dyn Error>> {
    let mut map = phf_codegen::Map::new();
    for (key, value) in rows {
        let name = key
            .strip_prefix('"')
            .and_then(|key| key.strip_suffix('"'))
            .filter(|name| !name.contains(['"', '\\']))
            .ok_or_else(|| format!("not a plain string key: {key}"))?;
        map.entry(name, value);
    }
    Ok(map.build().to_string())
}

fn number_map(rows: &[(&str, &str)]) -> Result<String, Box<dyn Error>> {
    let mut map = phf_codegen::Map::new();
    for (key, value) in rows {
        let number: u32 = key.strip_suffix("u32").unwrap_or(key).parse()?;
        map.entry(number, value);
    }
    Ok(map.build().to_string())
}

#[cfg(test)]
mod tests {
    use super::direct_maps;

    #[test]
    fn each_table_becomes_data_and_other_lines_stay() {
        let source = "//! Head.\nuse phf::phf_map;\nstatic A: phf::Map<&'static str, &'static str> = phf_map! {\n    \"a\" => \"x => \\\"y\\\"\",\n};\n\
                      static B: phf::Map<u32, u8> = phf_map! {\n    7u32 => 1,\n};\nfn tail() {}\n";
        let direct = direct_maps(source).unwrap();
        assert!(direct.starts_with(
            "//! Head.\nstatic A: phf::Map<&'static str, &'static str> = ::phf::Map {"
        ));
        assert!(direct.contains("(\"a\", \"x => \\\"y\\\"\"),"));
        assert!(direct.contains("static B: phf::Map<u32, u8> = ::phf::Map {"));
        assert!(direct.contains("(7, 1),"));
        assert!(direct.ends_with("};\nfn tail() {}\n"));
    }

    #[test]
    fn a_row_in_another_form_is_an_error() {
        for row in ["\"a\" =>", "\"a\\n\" => 1,", "name => 1,"] {
            let source = format!("static A: T = phf_map! {{\n    {row}\n}};\n");
            assert!(direct_maps(&source).is_err(), "{row}");
        }
    }
}
