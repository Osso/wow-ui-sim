//! Only Retail, PTR and Forever have a native-name gate.

pub static KEEP_NAMES: &[(&str, &str)] = &[];

pub fn contains(_name: &str) -> bool {
    false
}
