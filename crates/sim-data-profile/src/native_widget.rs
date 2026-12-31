//! Which methods and scripts the native client gives to a widget type.

use std::collections::HashSet;
use std::sync::LazyLock;

use crate::widget_methods::WIDGETS;

/// The scripts of all widget types, in the spelling of the client.
static SCRIPTS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    WIDGETS
        .iter()
        .flat_map(|widget| widget.scripts)
        .copied()
        .collect()
});

/// One widget type. `methods` and `scripts` leave out those of the parents.
#[derive(Debug, PartialEq, Eq)]
pub struct NativeWidget {
    pub name: &'static str,
    pub parents: &'static [&'static str],
    pub methods: &'static [&'static str],
    pub scripts: &'static [&'static str],
}

impl NativeWidget {
    pub fn find(name: &str) -> Option<&'static Self> {
        let index = WIDGETS.binary_search_by_key(&name, |widget| widget.name);
        index.ok().map(|index| &WIDGETS[index])
    }

    /// The methods of the type and of its parents.
    pub fn all_methods(&self) -> HashSet<&'static str> {
        let parents = self.parents.iter().filter_map(|parent| Self::find(parent));
        let inherited = parents.flat_map(Self::all_methods);
        self.methods.iter().copied().chain(inherited).collect()
    }

    /// Whether the type or one of its parents has the name `requested`, in any case.
    pub fn is_object_type(&self, requested: &str) -> bool {
        self.type_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(requested))
            || self
                .parents
                .iter()
                .filter_map(|parent| Self::find(parent))
                .any(|parent| parent.is_object_type(requested))
    }

    /// The name of the type in the client. `None`: `IsObjectType` accepts no name for it, or
    /// (`Actor`, `Checkout`, `TextureCoord`) only the other name that `GetObjectType` returns.
    fn type_name(&self) -> Option<&'static str> {
        match self.name {
            "LayeredRegion" => Some("SimpleRegion"),
            "ParentedObjectBase" => Some("Object"),
            "TextureBase" => Some("Texture"),
            "Actor" | "AnimatableObject" | "Checkout" | "FontInstance" | "POIFrame"
            | "ParentedObject" | "RegionBase" | "ScriptObject" | "ScriptObjectBase"
            | "TextureCoord" | "TranslationBase" | "UIObject" => None,
            name => Some(name),
        }
    }

    /// The script of the type or of one of its parents that `name` names in any
    /// case, in the spelling of the client.
    ///
    /// Nearly every caller uses the spelling of the client, so that comes first.
    pub fn script(&self, name: &str) -> Option<&'static str> {
        self.find_script(name, exact_script)
            .or_else(|| self.find_script(name, script_in_any_case))
    }

    fn find_script(&self, name: &str, search: ScriptSearch) -> Option<&'static str> {
        search(self.scripts, name).or_else(|| {
            self.parents
                .iter()
                .filter_map(|parent| Self::find(parent))
                .find_map(|parent| parent.find_script(name, search))
        })
    }

    /// The script of any widget type of the client that `name` names in any case.
    pub fn any_script(name: &str) -> Option<&'static str> {
        let exact = SCRIPTS.get(name).copied();
        exact.or_else(|| {
            WIDGETS
                .iter()
                .find_map(|widget| script_in_any_case(widget.scripts, name))
        })
    }
}

type ScriptSearch = fn(&[&'static str], &str) -> Option<&'static str>;

fn exact_script(scripts: &[&'static str], name: &str) -> Option<&'static str> {
    let index = scripts.binary_search(&name);
    index.ok().map(|index| scripts[index])
}

fn script_in_any_case(scripts: &[&'static str], name: &str) -> Option<&'static str> {
    scripts
        .iter()
        .find(|script| script.eq_ignore_ascii_case(name))
        .copied()
}

#[cfg(test)]
#[path = "native_widget_tests.rs"]
mod tests;
