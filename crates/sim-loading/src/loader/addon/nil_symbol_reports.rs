use crate::loader::LoadDiagnosticAttribution;
use crate::loader::MissingRequirement;
use crate::loader::MissingRequirementKind;
use crate::loader::NilSymbolObservation;
use crate::loader::NilSymbolObservationKind;
use crate::lua_api::state::{NilSymbolAccess, NilSymbolEnvironment, SimState};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

pub struct LoadingNilSymbolEnvironmentGuard {
    pub state: Rc<RefCell<SimState>>,
    pub previous: Option<NilSymbolEnvironment>,
}

impl Drop for LoadingNilSymbolEnvironmentGuard {
    fn drop(&mut self) {
        self.state.borrow_mut().loading_nil_symbol_environment = self.previous;
    }
}

pub fn publications_for_addon(
    publications: &HashSet<(u16, String)>,
    addon_index: u16,
) -> Vec<String> {
    publications
        .iter()
        .filter(|(owner_index, _)| *owner_index == addon_index)
        .map(|(_, name)| name.clone())
        .collect()
}

pub struct ResolvedGlobals {
    pub public: HashSet<String>,
    pub secure: HashSet<String>,
}

pub fn summarize_nil_symbol_accesses(
    accesses: &[NilSymbolAccess],
    addon_index: u16,
    addon_name: &str,
    resolved_names: &ResolvedGlobals,
) -> crate::loader::LoadDiagnostics {
    let mut observations = BTreeMap::new();
    let mut requirements = BTreeMap::new();

    for access in accesses {
        if access.addon_index != Some(addon_index) || is_resolved_global(access, resolved_names) {
            continue;
        }

        let attribution = diagnostic_attribution(addon_name, access);
        match classify_nil_symbol_access(access) {
            ClassifiedNilSymbol::Observation(kind) => {
                observations
                    .entry((access.environment, kind))
                    .or_insert(attribution);
            }
            ClassifiedNilSymbol::Requirement(kind) => {
                requirements
                    .entry((access.environment, kind))
                    .or_insert(attribution);
            }
        }
    }

    crate::loader::LoadDiagnostics {
        warnings: Vec::new(),
        nil_symbol_observations: observations
            .into_iter()
            .map(|((_, kind), attribution)| NilSymbolObservation { kind, attribution })
            .collect(),
        missing_requirements: requirements
            .into_iter()
            .map(|((_, kind), attribution)| MissingRequirement { kind, attribution })
            .collect(),
    }
}

fn is_resolved_global(access: &NilSymbolAccess, resolved_names: &ResolvedGlobals) -> bool {
    if !matches!(access.container.as_str(), "_G" | "__secureenv") || access.key.starts_with("C_") {
        return false;
    }

    match access.environment {
        NilSymbolEnvironment::Public => resolved_names.public.contains(&access.key),
        NilSymbolEnvironment::Secure => resolved_names.secure.contains(&access.key),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ClassifiedNilSymbol {
    Observation(NilSymbolObservationKind),
    Requirement(MissingRequirementKind),
}

fn classify_nil_symbol_access(access: &NilSymbolAccess) -> ClassifiedNilSymbol {
    if matches!(access.container.as_str(), "_G" | "__secureenv") {
        if access.key.starts_with("C_") {
            return ClassifiedNilSymbol::Requirement(MissingRequirementKind::CNamespace {
                namespace: access.key.clone(),
            });
        }
        return ClassifiedNilSymbol::Observation(NilSymbolObservationKind::Global {
            name: access.key.clone(),
        });
    }

    if access.container.starts_with("C_") {
        return ClassifiedNilSymbol::Requirement(MissingRequirementKind::CMethod {
            namespace: access.container.clone(),
            method: access.key.clone(),
        });
    }

    ClassifiedNilSymbol::Observation(NilSymbolObservationKind::Global {
        name: format!("{}.{}", access.container, access.key),
    })
}

fn diagnostic_attribution(addon_name: &str, access: &NilSymbolAccess) -> LoadDiagnosticAttribution {
    LoadDiagnosticAttribution {
        addon_name: addon_name.to_string(),
        environment: access.environment,
        source: access.source.as_deref().map(summarize_chunk_source),
        line: access.line,
    }
}

fn summarize_chunk_source(source: &str) -> String {
    let stripped = source.trim_start_matches(['@', '=']);
    let path = PathBuf::from(stripped);
    path.file_name()
        .and_then(|name| name.to_str())
        .map(ToOwned::to_owned)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| stripped.to_string())
}
