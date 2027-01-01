pub mod combat_system;
pub mod game_system;
pub mod widget;
pub use game_system::*;

/// Enum definition: (enum_name, &[(variant_name, value)])
pub type EnumDef = (&'static str, &'static [(&'static str, i32)]);

/// Sequential enum: (enum_name, &[variant_names]) - values are 0, 1, 2, ...
pub type SeqEnumDef = (&'static str, &'static [&'static str]);
