//! Module names: identity of a Lua file and resolution of a logical import.
//!
//! Paths contain addon-relative components, including the module's file stem.
//! Registry existence, file loading, and return-value storage belong to the caller.

use std::fmt;
use std::path::{Component, Path};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModuleIdentity {
    addon: String,
    path: Vec<String>,
}

impl ModuleIdentity {
    /// Identity of a Lua file. TOCs may explicitly include a sibling addon's
    /// files, so the path is normalized from the AddOns root. Logical imports
    /// keep their separate same-addon and direct-dependency checks.
    pub fn from_file(addon: &str, relative_path: &Path) -> Result<Self, ImportError> {
        let mut path = source_path(addon, relative_path)?;
        if path.len() < 2 {
            return Err(ImportError::NoModule);
        }
        let addon = path.remove(0);
        let filename = path.last_mut().ok_or(ImportError::NoModule)?;
        *filename = lua_file_stem(filename)?;
        Ok(Self { addon, path })
    }

    /// Case-insensitive registry key.
    pub(crate) fn key(&self) -> String {
        let mut key = self.addon.clone();
        for component in &self.path {
            key.push('\0');
            key.push_str(component);
        }
        key.make_ascii_lowercase();
        key
    }
}

fn source_path(addon: &str, relative_path: &Path) -> Result<Vec<String>, ImportError> {
    let mut path = vec![addon.to_owned()];
    for component in relative_path.components() {
        match component {
            Component::Normal(value) => {
                let value = value.to_str().ok_or(ImportError::NoModule)?;
                path.push(value.to_owned());
            }
            Component::CurDir => {}
            Component::ParentDir => {
                path.pop().ok_or(ImportError::NoModule)?;
            }
            _ => return Err(ImportError::NoModule),
        }
    }
    Ok(path)
}

fn lua_file_stem(filename: &str) -> Result<String, ImportError> {
    let file = Path::new(filename);
    if !file
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("lua"))
    {
        return Err(ImportError::NoModule);
    }
    file.file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_owned)
        .ok_or(ImportError::NoModule)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    Usage,
    EmptyName,
    NoModule,
    RelativeNonmodule,
    RelativeOutsideAddon,
    RelativeWithoutIdentifier,
    MissingDirectDependency,
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Usage => "Usage: import(moduleName)",
            Self::EmptyName => "Invalid import: Module name is empty",
            Self::NoModule => "Invalid import: No module with that name exists",
            Self::RelativeNonmodule => {
                "Invalid import: Can't perform a relative import from a non-module"
            }
            Self::RelativeOutsideAddon => {
                "Invalid import: Relative imports may only be used within the same addon"
            }
            Self::RelativeWithoutIdentifier => {
                "Invalid import: Relative imports without a trailing identifier may only refer to the addon root"
            }
            Self::MissingDirectDependency => {
                "Invalid import: Modules from other addons may only be imported if the calling addon has a direct dependency on the addon being imported"
            }
        })
    }
}

impl std::error::Error for ImportError {}

/// Resolve a logical import; `direct_deps` contains required and optional names.
///
/// Dynamic callers have no addon identity and may import absolute names without
/// a dependency. Relative imports without an origin use the relative-import
/// error: this is explicit simulator policy for a case unspecified by the Wiki.
pub(crate) fn resolve_import(
    request: &str,
    caller: Option<&ModuleIdentity>,
    direct_deps: &[String],
) -> Result<ModuleIdentity, ImportError> {
    if request.is_empty() {
        return Err(ImportError::EmptyName);
    }
    let suffix = request.trim_start_matches('.');
    let leading_dots = request.len() - suffix.len();
    if leading_dots > 0 && caller.is_none() {
        return Err(ImportError::RelativeNonmodule);
    }
    let components = if suffix.is_empty() {
        Vec::new()
    } else {
        split_components(suffix)?
    };
    if leading_dots == 0 {
        return resolve_absolute(&components, caller, direct_deps);
    }
    resolve_relative(&components, caller, leading_dots - 1)
}

fn split_components(path: &str) -> Result<Vec<&str>, ImportError> {
    let components: Vec<_> = path.split('.').collect();
    let malformed = components.iter().any(|component| {
        component.is_empty()
            || component
                .chars()
                .any(|character| character.is_control() || matches!(character, '/' | '\\'))
    });
    if malformed {
        return Err(ImportError::NoModule);
    }
    Ok(components)
}

fn resolve_absolute(
    components: &[&str],
    caller: Option<&ModuleIdentity>,
    direct_deps: &[String],
) -> Result<ModuleIdentity, ImportError> {
    let (addon, path) = components.split_first().ok_or(ImportError::NoModule)?;
    if let Some(caller) = caller {
        let same_addon = caller.addon.eq_ignore_ascii_case(addon);
        let declared = direct_deps
            .iter()
            .any(|dep| dep.eq_ignore_ascii_case(addon));
        if !same_addon && !declared {
            return Err(ImportError::MissingDirectDependency);
        }
    }
    let path = if path.is_empty() {
        vec!["init".to_string()]
    } else {
        path.iter().map(|part| (*part).to_owned()).collect()
    };
    Ok(ModuleIdentity {
        addon: (*addon).to_owned(),
        path,
    })
}

fn resolve_relative(
    components: &[&str],
    caller: Option<&ModuleIdentity>,
    parent_steps: usize,
) -> Result<ModuleIdentity, ImportError> {
    let caller = caller.ok_or(ImportError::RelativeNonmodule)?;
    let directory_len = caller
        .path
        .len()
        .checked_sub(1)
        .ok_or(ImportError::RelativeOutsideAddon)?;
    let retained_len = directory_len
        .checked_sub(parent_steps)
        .ok_or(ImportError::RelativeOutsideAddon)?;
    let path = match (components, retained_len) {
        ([], 0) => vec!["init".to_owned()],
        ([], _) => return Err(ImportError::RelativeWithoutIdentifier),
        _ => caller.path[..retained_len]
            .iter()
            .cloned()
            .chain(components.iter().map(|part| (*part).to_owned()))
            .collect(),
    };
    Ok(ModuleIdentity {
        addon: caller.addon.clone(),
        path,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{ImportError, ModuleIdentity, resolve_import};

    fn module(addon: &str, path: &[&str]) -> ModuleIdentity {
        ModuleIdentity {
            addon: addon.to_owned(),
            path: path.iter().map(|part| (*part).to_owned()).collect(),
        }
    }

    #[test]
    fn absolute_import_preserves_addon_and_module_spelling() {
        let caller = module("ExampleAddon", &["Core", "Startup"]);
        assert_eq!(
            resolve_import("ExampleAddon.UI.Panel", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["UI", "Panel"]))
        );
    }

    #[test]
    fn relative_import_uses_callers_directory() {
        let caller = module("ExampleAddon", &["Core", "Logging"]);
        assert_eq!(
            resolve_import(".Startup", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["Core", "Startup"]))
        );
    }

    #[test]
    fn additional_leading_dot_ascends_one_directory() {
        let caller = module("ExampleAddon", &["Core", "Logging"]);
        assert_eq!(
            resolve_import("..UI.Panel", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["UI", "Panel"]))
        );
    }

    #[test]
    fn deep_relative_import_can_reach_addon_root() {
        let caller = module("ExampleAddon", &["UI", "Widgets", "Panel"]);
        assert_eq!(
            resolve_import("...Data.Constants", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["Data", "Constants"]))
        );
    }

    #[test]
    fn relative_import_cannot_escape_addon_even_with_dependency() {
        let caller = module("ExampleAddon", &["Core", "Startup"]);
        assert_eq!(
            resolve_import(
                "...ExampleLibrary.Formatting.Text",
                Some(&caller),
                &["ExampleLibrary".to_owned()],
            ),
            Err(ImportError::RelativeOutsideAddon)
        );
    }

    #[test]
    fn root_module_can_import_sibling_but_not_ascend() {
        let caller = module("ExampleAddon", &["Startup"]);
        assert_eq!(
            resolve_import(".Logging", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["Logging"]))
        );
        assert_eq!(
            resolve_import("..Logging", Some(&caller), &[]),
            Err(ImportError::RelativeOutsideAddon)
        );
    }

    #[test]
    fn direct_required_or_optional_dependency_grants_cross_addon_import() {
        let caller = module("ExampleAddon", &["UI", "Panel"]);
        let direct_deps = vec!["OtherRequired".to_owned(), "ExampleLibrary".to_owned()];
        assert_eq!(
            resolve_import(
                "ExampleLibrary.Formatting.Text",
                Some(&caller),
                &direct_deps,
            ),
            Ok(module("ExampleLibrary", &["Formatting", "Text"]))
        );
    }

    #[test]
    fn dependency_authorization_is_case_insensitive_without_rewriting_identity() {
        let caller = module("ExampleAddon", &["UI", "Panel"]);
        assert_eq!(
            resolve_import(
                "EXAMPLElibrary.Formatting.TeXt",
                Some(&caller),
                &["exampleLIBRARY".to_owned()],
            ),
            Ok(module("EXAMPLElibrary", &["Formatting", "TeXt"]))
        );
    }

    #[test]
    fn same_addon_case_difference_needs_no_dependency() {
        let caller = module("ExampleAddon", &["Core", "Startup"]);
        assert_eq!(
            resolve_import("exampleaddon.Core.Logging", Some(&caller), &[]),
            Ok(module("exampleaddon", &["Core", "Logging"]))
        );
    }

    #[test]
    fn missing_direct_dependency_is_not_granted_by_intermediary_or_prefix() {
        let caller = module("ExampleAddon", &["Core", "Startup"]);
        for deps in [
            vec![],
            vec!["Intermediary".to_owned()],
            vec!["ExampleLibraryExtra".to_owned()],
        ] {
            assert_eq!(
                resolve_import("ExampleLibrary.Text", Some(&caller), &deps),
                Err(ImportError::MissingDirectDependency)
            );
        }
    }

    #[test]
    fn dynamic_absolute_import_is_exempt_but_relative_import_has_no_origin() {
        assert_eq!(
            resolve_import("ExampleLibrary.Formatting.Text", None, &[]),
            Ok(module("ExampleLibrary", &["Formatting", "Text"]))
        );
        assert_eq!(
            resolve_import(".Text", None, &[]),
            Err(ImportError::RelativeNonmodule)
        );
    }

    #[test]
    fn resolver_does_not_check_existence_or_block_self_import() {
        let caller = module("ExampleAddon", &["Core", "Logging"]);
        assert_eq!(
            resolve_import(".Logging", Some(&caller), &[]),
            Ok(caller.clone())
        );
        assert_eq!(
            resolve_import(".NotLoaded", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["Core", "NotLoaded"]))
        );
    }

    #[test]
    fn malformed_dot_names_and_filesystem_separators_are_not_aliases() {
        let caller = module("ExampleAddon", &["Core", "Logging"]);
        assert_eq!(
            resolve_import("ExampleAddon", Some(&caller), &[]),
            Ok(module("ExampleAddon", &["init"]))
        );
        for request in [
            "ExampleAddon.",
            "ExampleAddon..Core",
            ".Core..Text",
            ".Core.",
            "ExampleAddon/Core/Text",
            "ExampleAddon\\Core\\Text",
            "ExampleAddon.Core/Text",
            "ExampleAddon.Core\\Text",
            ".../Text",
            "ExampleAddon.Core\0Text",
            "ExampleAddon.Core\nText",
        ] {
            assert_eq!(
                resolve_import(request, Some(&caller), &[]),
                Err(ImportError::NoModule),
                "request {request:?}"
            );
        }
    }

    #[test]
    fn dots_without_an_identifier_name_only_the_addon_root() {
        let caller = module("ExampleAddon", &["Core", "Logging"]);
        for (request, expected) in [
            ("", Err(ImportError::EmptyName)),
            (".", Err(ImportError::RelativeWithoutIdentifier)),
            ("..", Ok(module("ExampleAddon", &["init"]))),
            ("...", Err(ImportError::RelativeOutsideAddon)),
        ] {
            assert_eq!(
                resolve_import(request, Some(&caller), &[]),
                expected,
                "request {request:?}"
            );
        }
    }

    #[test]
    fn logical_components_do_not_require_lua_identifier_syntax() {
        assert_eq!(
            resolve_import("Example-Addon.Core_Widgets.2D-Panel", None, &[]),
            Ok(module("Example-Addon", &["Core_Widgets", "2D-Panel"]))
        );
    }

    #[test]
    fn empty_caller_path_has_no_relative_origin() {
        let caller = module("ExampleAddon", &[]);
        assert_eq!(
            resolve_import(".Text", Some(&caller), &[]),
            Err(ImportError::RelativeOutsideAddon)
        );
    }

    #[test]
    fn errors_have_exact_import_messages() {
        assert_eq!(
            ImportError::NoModule.to_string(),
            "Invalid import: No module with that name exists"
        );
        assert_eq!(
            ImportError::RelativeNonmodule.to_string(),
            "Invalid import: Can't perform a relative import from a non-module"
        );
        assert_eq!(
            ImportError::RelativeOutsideAddon.to_string(),
            "Invalid import: Relative imports may only be used within the same addon"
        );
        assert_eq!(
            ImportError::MissingDirectDependency.to_string(),
            "Invalid import: Modules from other addons may only be imported if the calling addon has a direct dependency on the addon being imported"
        );
    }

    #[test]
    fn file_identity_drops_the_extension_and_follows_a_sibling_addon() {
        let from_file = |path: &str| ModuleIdentity::from_file("Addon", Path::new(path));
        assert_eq!(
            from_file("./Core/Main.LUA"),
            Ok(module("Addon", &["Core", "Main"]))
        );
        assert_eq!(
            from_file("../Library/Data.v2.lua"),
            Ok(module("Library", &["Data.v2"]))
        );
    }

    #[test]
    fn file_identity_rejects_other_files_and_paths_outside_an_addon() {
        for path in [
            "Main.xml",
            "Main",
            "",
            "../Main.lua",
            "../../Main.lua",
            "/Main.lua",
        ] {
            assert_eq!(
                ModuleIdentity::from_file("Addon", Path::new(path)),
                Err(ImportError::NoModule),
                "{path}"
            );
        }
    }

    #[test]
    fn keys_ignore_ascii_case_and_keep_component_boundaries() {
        let nested = module("Addon", &["Core", "Main"]);
        assert_eq!(nested.key(), module("ADDON", &["core", "MAIN"]).key());
        assert_ne!(nested.key(), module("Addon", &["Core.Main"]).key());
    }
}
