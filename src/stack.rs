pub use sim_system::stack::PROGRAM_STACK_BYTES;
#[cfg(unix)]
pub use sim_system::stack::ensure_large_stack;
#[cfg(not(unix))]
pub use sim_system::stack::ensure_large_stack;
