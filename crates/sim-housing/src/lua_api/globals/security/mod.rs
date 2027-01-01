pub mod cmd_option;
#[cfg(all(
    any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ),
    feature = "retail-12-0-5"
))]
pub(crate) use cmd_option::resolve_cmd_option_with_explicit_unit;
