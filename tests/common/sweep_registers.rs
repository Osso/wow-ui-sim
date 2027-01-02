//! The Retail registers of the publication sweeps, each included once per test program.

macro_rules! registers {
    ($($version:literal),* $(,)?) => {
        const VERSIONS: &[&str] = &[$($version),*];
        // The last one corrects names that the patch pages have wrong for the present client.
        static REGISTERS: &[&str] = &[$(include_str!(concat!(
            "../../data/project/patch-api/sources/", $version, "-wikitext-register.json"
        ))),*,
            include_str!("../data/retail_sweep_expectation_corrections.json")];
    };
}

// Oldest first.
registers![
    "3.0.8", "3.1.0", "3.2.0", "3.3.0", "3.3.3", "3.3.5", "4.0.1", "4.1.0", "4.2.0", "4.3.0",
    "4.3.4", "5.0.1", "5.0.4", "5.1.0", "5.2.0", "5.3.0", "5.4.0", "5.4.1", "5.4.2", "5.4.7",
    "5.4.8", "6.0.1", "6.0.2", "6.1.0", "6.2.0", "6.2.2", "6.2.4", "7.0.1", "7.0.3", "7.1.0",
    "7.2.0", "7.2.5", "7.3.0", "7.3.2", "8.0.1", "8.1.0", "8.1.5", "8.2.0", "8.2.5", "8.3.0",
    "8.3.7", "9.0.1", "9.0.2", "9.0.5", "9.1.0", "9.1.5", "9.2.0", "9.2.5", "9.2.7", "10.0.0",
    "10.0.2", "10.0.5", "10.0.7", "10.1.0", "10.1.5", "10.1.7", "10.2.0", "10.2.5", "10.2.6",
    "10.2.7", "11.0.0", "11.0.2", "11.0.5", "11.0.7", "11.1.0", "11.1.5", "11.1.7", "11.2.0",
    "11.2.5", "11.2.7", "12.0.0", "12.0.1", "12.0.5", "12.0.7", "12.1.0",
];

fn position(version: &str) -> usize {
    VERSIONS
        .iter()
        .position(|known| *known == version)
        .unwrap_or_else(|| panic!("no sweep register for patch {version}"))
}

/// The register of patch `version`.
pub(crate) fn of(version: &str) -> &'static str {
    REGISTERS[position(version)]
}

/// The registers of all patches after `version`, oldest first, then the corrections.
pub(crate) fn after(version: &str) -> &'static [&'static str] {
    &REGISTERS[position(version) + 1..]
}
