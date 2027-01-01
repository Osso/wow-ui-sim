pub(crate) use sim_base::loader::chunk_cache::PROFILE_PHASE;
pub(crate) use sim_base::loader::chunk_cache::start_generated_chunk_profile;
pub struct GeneratedChunkScope(&'static str);

impl GeneratedChunkScope {
    pub fn enter(phase: &'static str) -> Option<Self> {
        start_generated_chunk_profile()
            .map(|_| Self(PROFILE_PHASE.with(|current| current.replace(phase))))
    }
}

impl Drop for GeneratedChunkScope {
    fn drop(&mut self) {
        PROFILE_PHASE.with(|current| current.set(self.0));
    }
}
