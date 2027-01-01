pub mod macros;
pub mod roster_events;
pub mod world_trade;
use rilua::RustFn;
use rilua::Val;

/// Global name and its Wrath reader.
pub type Functions = &'static [(&'static str, RustFn)];

/// Global name, `C_*` namespace and member. Use it only when arguments and returns are equal.
pub type Aliases = &'static [(&'static str, &'static str, &'static str)];

/// Wrath predicates give 1 or nil, not a boolean.
pub fn flag(value: bool) -> Val {
    if value { Val::Num(1.0) } else { Val::Nil }
}
