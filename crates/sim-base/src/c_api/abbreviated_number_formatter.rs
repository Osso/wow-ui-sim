#[cfg(not(feature = "client-wrath"))]
pub mod formatter;
pub mod model;

#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use formatter::format_input as abbreviated_format_input;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use formatter::format_value;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use formatter::is_formatter;
