use std::path::Path;
use std::process::ExitCode;
use wow_ui_sim::xml::parse_xml_file;

const USAGE: &str =
    "Usage: test_xml <file.xml>\nParses one UI XML file and prints its number of elements.";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let path = match arguments.as_slice() {
        [help] if help == "--help" || help == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [path] if !path.starts_with('-') => Path::new(path),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match parse_xml_file(path) {
        Ok(ui) => {
            println!("Parsed {} elements", ui.elements.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
