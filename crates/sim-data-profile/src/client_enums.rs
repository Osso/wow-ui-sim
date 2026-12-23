//! Clients without generated `Enum` tables use the shared tables of the core crate.

pub static ENUMS: &[crate::EnumTable<i64>] = &[];
pub static STRING_ENUMS: &[crate::EnumTable<&str>] = &[];
