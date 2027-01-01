pub use sim_base::loader::chunk_cache::load_chunk;
pub(crate) use sim_base::loader::chunk_cache::profile_generated_chunk;
#[cfg(any(test, feature = "test-support"))]
#[cfg(test)]
pub(crate) use sim_base::loader::chunk_cache::record_chunk_keys;
pub(crate) use sim_base::loader::chunk_cache::start_generated_chunk_profile;
pub(crate) use sim_loading::loader::chunk_cache::GeneratedChunkScope;
