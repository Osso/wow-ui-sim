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
    /// Identity of an addon file: the folders and the file name without its last
    /// extension. A path that starts with `..` gives no module (answer 375 d1).
    pub fn from_file(addon: &str, relative_path: &Path) -> Option<Self> {
        let mut path = addon_components(relative_path)?;
        let filename = path.pop()?;
        let stem = Path::new(&filename).file_stem()?.to_str()?;
        path.push(stem.to_owned());
        Some(Self {
            addon: addon.to_owned(),
            path,
        })
    }

    /// The dotted module name; the case of ASCII letters has no effect.
    pub(crate) fn key(&self) -> String {
        let mut key = self.addon.clone();
        for component in &self.path {
            key.push('.');
            key.push_str(component);
        }
        key.make_ascii_lowercase();
        key
    }
}

/// The components below the addon folder, or `None` when the path leaves it.
fn addon_components(relative_path: &Path) -> Option<Vec<String>> {
    let mut path = Vec::new();
    for component in relative_path.components() {
        match component {
            Component::Normal(value) => path.push(value.to_str()?.to_owned()),
            Component::CurDir => {}
            Component::ParentDir => {
                path.pop()?;
            }
            _ => return None,
        }
    }
    Some(path)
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
/// VERIFIED on PTR and Forever (answer 375 d3-d8): a caller that is no module may
/// import each absolute name without a dependency, but no relative name.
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
    if leading_dots == 0 {
        return resolve_absolute(suffix, caller, direct_deps);
    }
    resolve_relative(suffix, caller, leading_dots - 1)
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

/// The dependency test comes before the test of the rest of the name.
fn resolve_absolute(
    name: &str,
    caller: Option<&ModuleIdentity>,
    direct_deps: &[String],
) -> Result<ModuleIdentity, ImportError> {
    let addon = name.split('.').next().unwrap_or(name);
    split_components(addon)?;
    if let Some(caller) = caller {
        let same_addon = caller.addon.eq_ignore_ascii_case(addon);
        let declared = direct_deps
            .iter()
            .any(|dep| dep.eq_ignore_ascii_case(addon));
        if !same_addon && !declared {
            return Err(ImportError::MissingDirectDependency);
        }
    }
    let components = split_components(name)?;
    let path = &components[1..];
    if path.is_empty() {
        return Ok(init_module(addon));
    }
    Ok(ModuleIdentity {
        addon: addon.to_owned(),
        path: path.iter().map(|part| (*part).to_owned()).collect(),
    })
}

/// The module that an addon name alone means.
fn init_module(addon: &str) -> ModuleIdentity {
    ModuleIdentity {
        addon: addon.to_owned(),
        path: vec!["init".to_owned()],
    }
}

fn resolve_relative(
    suffix: &str,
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
    if suffix.is_empty() {
        return match retained_len {
            0 => Ok(init_module(&caller.addon)),
            _ => Err(ImportError::RelativeWithoutIdentifier),
        };
    }
    let components = split_components(suffix)?;
    let path = caller.path[..retained_len]
        .iter()
        .cloned()
        .chain(components.iter().map(|part| (*part).to_owned()))
        .collect();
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
            // `.../Text` also leaves the addon: the native order of the two checks is UNKNOWN.
            "../Text",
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
    fn an_undeclared_addon_is_refused_before_the_rest_of_the_name() {
        let caller = module("ExampleAddon", &["Core"]);
        let declared = ["Other".to_owned()];
        for request in ["Other..B", "Other.B.", "Other.B/C"] {
            let undeclared = resolve_import(request, Some(&caller), &[]);
            assert_eq!(
                undeclared,
                Err(ImportError::MissingDirectDependency),
                "{request}"
            );
            let listed = resolve_import(request, Some(&caller), &declared);
            assert_eq!(listed, Err(ImportError::NoModule), "{request}");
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
    fn dots_alone_mean_the_init_file_of_the_addon_root_only() {
        let root = module("Foo", &["A"]);
        let nested = module("Foo", &["Sub", "A"]);
        let resolve = |request, caller| resolve_import(request, Some(caller), &[]);
        let init = || Ok(module("Foo", &["init"]));
        assert_eq!(resolve(".", &root), init());
        assert_eq!(resolve("..", &nested), init());
        assert_eq!(
            resolve(".", &nested),
            Err(ImportError::RelativeWithoutIdentifier)
        );
        assert_eq!(resolve("..", &root), Err(ImportError::RelativeOutsideAddon));
        assert_eq!(
            resolve_import(".", None, &[]),
            Err(ImportError::RelativeNonmodule)
        );
        assert_eq!(resolve("", &root), Err(ImportError::EmptyName));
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
        assert_eq!(ImportError::Usage.to_string(), "Usage: import(moduleName)");
        assert_eq!(
            ImportError::EmptyName.to_string(),
            "Invalid import: Module name is empty"
        );
        assert_eq!(
            ImportError::RelativeWithoutIdentifier.to_string(),
            "Invalid import: Relative imports without a trailing identifier may only refer to the addon root"
        );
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
    fn file_identity_drops_the_last_extension() {
        let from_file = |path: &str| ModuleIdentity::from_file("Addon", Path::new(path));
        let main = module("Addon", &["Core", "Main"]);
        assert_eq!(from_file("./Core/Main.LUA"), Some(main.clone()));
        assert_eq!(from_file("Core/../Core/Main.lua"), Some(main));
        assert_eq!(
            from_file("Data.v2.lua"),
            Some(module("Addon", &["Data.v2"]))
        );
    }

    #[test]
    fn a_file_outside_its_addon_is_no_module() {
        for path in [
            "",
            "../Main.lua",
            "../Library/Data.lua",
            "Core/../../Library/Data.lua",
            "/Main.lua",
        ] {
            assert_eq!(
                ModuleIdentity::from_file("Addon", Path::new(path)),
                None,
                "{path}"
            );
        }
    }

    #[test]
    fn a_key_is_the_dotted_name_without_ascii_case() {
        let key = module("Addon", &["Core", "Main"]).key();
        assert_eq!(key, "addon.core.main");
        assert_eq!(key, module("ADDON", &["core", "MAIN"]).key());
    }
}
