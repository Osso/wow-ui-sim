//! Generator for global_strings.rs from WoW CSV exports.
//!
//! Reads from the folder in `WOW_SIM_CSV_DIR`:
//!   - GlobalStrings.csv
//!
//! Generates: crates/sim-data-profile/data/blizzard/global_strings.rs

use super::csv_util::read_csv_records;
use super::csv_util::{parse_csv_line, wow_data_dir};
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::Path;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let wow_data = wow_data_dir()?;
    let csv_path = wow_data.join("GlobalStrings.csv");
    println!("Loading GlobalStrings from {}...", csv_path.display());

    let file = File::open(&csv_path)?;
    let reader = BufReader::new(file);

    std::fs::create_dir_all("data")?;
    let output_path = Path::new("crates/sim-data-profile/data/blizzard/global_strings.rs");
    let mut out = File::create(output_path)?;

    write_header(&mut out)?;
    let count = write_string_entries(&mut out, reader)?;
    writeln!(out, "}};")?;
    write_tests(&mut out)?;

    println!("Generated {} global string entries", count);
    println!("Output: {}", output_path.display());
    Ok(())
}

fn write_header(out: &mut File) -> std::io::Result<()> {
    write_literal_lines(out, GLOBAL_STRINGS_HEADER)
}

const GLOBAL_STRINGS_HEADER: &[&str] = &[
    "//! Auto-generated global strings from WoW CSV exports.",
    "//! Do not edit manually - regenerate with: wow-cli generate global-strings",
    "",
    "use phf::phf_map;",
    "",
    "pub fn get_global_string(name: &str) -> Option<&'static str> {",
    "    GLOBAL_STRINGS.get(name).copied()",
    "}",
    "",
    "pub static GLOBAL_STRINGS: phf::Map<&'static str, &'static str> = phf_map! {",
];

fn write_literal_lines(out: &mut File, lines: &[&str]) -> std::io::Result<()> {
    for line in lines {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

fn write_string_entries(
    out: &mut File,
    reader: BufReader<File>,
) -> Result<u32, Box<dyn std::error::Error>> {
    let mut count = 0u32;

    for (i, line) in read_csv_records(reader)?.into_iter().enumerate() {
        if i == 0 {
            continue;
        }

        let fields = parse_csv_line(&line);
        if fields.len() >= 3 {
            let tag = &fields[1];
            let text = &fields[2];
            if tag.is_empty() {
                continue;
            }

            let escaped_text = text
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t");

            writeln!(out, "    \"{}\" => \"{}\",", tag, escaped_text)?;
            count += 1;
        }
    }
    Ok(count)
}

fn write_tests(out: &mut File) -> std::io::Result<()> {
    writeln!(out)?;
    writeln!(out, "#[cfg(test)]")?;
    writeln!(out, "mod tests {{")?;
    writeln!(out, "    use super::*;")?;
    writeln!(out)?;
    write_test_addon_list_string(out)?;
    write_test_common_strings_exist(out)?;
    write_test_nonexistent_string_returns_none(out)?;
    write_test_string_count(out)?;
    writeln!(out, "}}")?;
    Ok(())
}

fn write_test_addon_list_string(out: &mut File) -> std::io::Result<()> {
    writeln!(out, "    #[test]")?;
    writeln!(out, "    fn test_addon_list_string() {{")?;
    writeln!(
        out,
        "        assert_eq!(get_global_string(\"ADDON_LIST\"), Some(\"AddOn List\"));"
    )?;
    writeln!(out, "    }}")?;
    writeln!(out)?;
    Ok(())
}

fn write_test_common_strings_exist(out: &mut File) -> std::io::Result<()> {
    writeln!(out, "    #[test]")?;
    writeln!(out, "    fn test_common_strings_exist() {{")?;
    write_test_common_string_asserts(out)?;
    writeln!(out, "    }}")?;
    writeln!(out)?;
    Ok(())
}

const COMMON_STRING_TEST_KEYS: &[&str] = &[
    "OKAY", "CANCEL", "ACCEPT", "DECLINE", "YES", "NO", "ENABLE", "DISABLE",
];

fn write_test_common_string_asserts(out: &mut File) -> std::io::Result<()> {
    for key in COMMON_STRING_TEST_KEYS {
        writeln!(
            out,
            "        assert!(get_global_string(\"{key}\").is_some());"
        )?;
    }
    Ok(())
}

fn write_test_nonexistent_string_returns_none(out: &mut File) -> std::io::Result<()> {
    writeln!(out, "    #[test]")?;
    writeln!(out, "    fn test_nonexistent_string_returns_none() {{")?;
    writeln!(
        out,
        "        assert_eq!(get_global_string(\"THIS_STRING_DOES_NOT_EXIST_12345\"), None);"
    )?;
    writeln!(out, "    }}")?;
    writeln!(out)?;
    Ok(())
}

fn write_test_string_count(out: &mut File) -> std::io::Result<()> {
    writeln!(out, "    #[test]")?;
    writeln!(out, "    fn test_string_count() {{")?;
    writeln!(out, "        assert!(GLOBAL_STRINGS.len() > 20000);")?;
    writeln!(out, "    }}")?;
    Ok(())
}
