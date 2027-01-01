#[cfg(any(
    any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ),
    any(feature = "retail-12-0-5", feature = "client-wowforever")
))]
pub(crate) use sim_base::loader::stack_taint::with_secure_stack;
