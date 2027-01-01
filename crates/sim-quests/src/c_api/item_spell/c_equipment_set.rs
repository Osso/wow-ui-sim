pub mod retail_relocation;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use retail_relocation::ChangedSlots;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use retail_relocation::publish_changes;
