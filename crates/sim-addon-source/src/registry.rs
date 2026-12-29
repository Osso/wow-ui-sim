//! Loaded-module metadata: file origins, load attempts and completed modules.

use std::collections::{HashMap, HashSet};

use rilua::vm::proto::Proto;
use rilua::vm::state::LuaState;
use rilua::{LuaError, LuaResult, runtime_error};

use crate::caller::Caller;
use crate::import::{ImportError, ModuleIdentity, resolve_import};

/// Each Lua environment has its own `import` and its own modules (answer 375 d9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleEnvironment {
    Global,
    Secure,
}

impl ModuleEnvironment {
    fn key(self, identity: &ModuleIdentity) -> String {
        let prefix = match self {
            Self::Global => "global:",
            Self::Secure => "secure:",
        };
        prefix.to_owned() + &identity.key()
    }
}

#[derive(Clone)]
struct FileOrigin {
    identity: ModuleIdentity,
    direct_deps: Vec<String>,
}

/// Metadata only. The host keeps Lua values and the closures that own the
/// registered prototypes alive in GC roots.
#[derive(Clone, Default)]
pub struct ModuleRegistry {
    origins: HashMap<usize, FileOrigin>,
    completed: HashSet<String>,
    loading: HashMap<String, u64>,
    next_generation: u64,
}

/// Identifies one load attempt; a later begin supersedes an earlier attempt.
pub struct ModuleToken {
    key: String,
    generation: u64,
}

impl ModuleToken {
    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }
}

impl ModuleRegistry {
    /// Register file provenance before execution and hide a completed module.
    /// `proto` must stay alive for as long as this registry: a reused address
    /// would give this file's origin to an unrelated chunk.
    pub fn begin(
        &mut self,
        environment: ModuleEnvironment,
        identity: ModuleIdentity,
        proto: &Proto,
        direct_deps: &[String],
    ) -> ModuleToken {
        let key = environment.key(&identity);
        self.next_generation += 1;
        let generation = self.next_generation;
        let origin = FileOrigin {
            identity,
            direct_deps: direct_deps.to_vec(),
        };
        register_prototypes(proto, &origin, &mut self.origins);
        self.completed.remove(&key);
        self.loading.insert(key.clone(), generation);
        ModuleToken { key, generation }
    }

    /// Complete the current attempt. Returns false for a superseded attempt.
    pub fn finish(&mut self, token: &ModuleToken) -> bool {
        if !self.is_current(token) {
            return false;
        }
        self.loading.remove(&token.key);
        self.completed.insert(token.key.clone());
        true
    }

    /// Failed files stay unavailable. Escaped closures keep their provenance.
    pub fn abort(&mut self, token: &ModuleToken) {
        if self.is_current(token) {
            self.loading.remove(&token.key);
        }
    }

    fn is_current(&self, token: &ModuleToken) -> bool {
        self.loading.get(&token.key) == Some(&token.generation)
    }

    /// Key of the completed module that the immediate Lua caller requests.
    pub fn completed_key(
        &self,
        state: &LuaState,
        environment: ModuleEnvironment,
        request: &str,
    ) -> LuaResult<String> {
        let origin = self.caller_origin(state);
        let caller = origin.map(|origin| &origin.identity);
        let dependencies = origin.map_or(&[][..], |origin| origin.direct_deps.as_slice());
        let identity = resolve_import(request, caller, dependencies)
            .map_err(|error| import_error(state, error))?;
        let key = environment.key(&identity);
        if !self.completed.contains(&key) {
            return Err(import_error(state, ImportError::NoModule));
        }
        Ok(key)
    }

    /// An unregistered dynamic chunk must not inherit an older file's identity.
    fn caller_origin(&self, state: &LuaState) -> Option<&FileOrigin> {
        let caller = Caller::immediate(state)?;
        self.origins.get(&prototype_id(caller.proto))
    }
}

fn prototype_id(proto: &Proto) -> usize {
    proto as *const Proto as usize
}

fn register_prototypes(
    proto: &Proto,
    origin: &FileOrigin,
    origins: &mut HashMap<usize, FileOrigin>,
) {
    origins.insert(prototype_id(proto), origin.clone());
    for nested in &proto.protos {
        register_prototypes(nested, origin, origins);
    }
}

/// The error with the file and the line of the immediate Lua caller.
pub fn import_error(state: &LuaState, error: ImportError) -> LuaError {
    let location = Caller::immediate(state).and_then(|caller| caller.location());
    runtime_error(format!("{}{error}", location.unwrap_or_default()))
}

#[cfg(test)]
mod tests;
