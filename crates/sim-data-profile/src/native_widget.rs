//! Which methods and scripts the native client gives to a widget type.

use crate::widget_methods::WIDGETS;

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

    /// `CreateFrame` accepts a type name in any case.
    pub fn find_ignoring_case(name: &str) -> Option<&'static Self> {
        Self::find(name).or_else(|| {
            WIDGETS
                .iter()
                .find(|widget| widget.name.eq_ignore_ascii_case(name))
        })
    }

    /// Whether the type or one of its parents has the method.
    pub fn has_method(&self, method: &str) -> bool {
        self.methods.binary_search(&method).is_ok()
            || self
                .parents
                .iter()
                .filter_map(|parent| Self::find(parent))
                .any(|parent| parent.has_method(method))
    }

    /// The script of the type or of one of its parents that `name` names in any
    /// case, in the spelling of the client.
    pub fn script(&self, name: &str) -> Option<&'static str> {
        named_script(self.scripts, name).or_else(|| {
            self.parents
                .iter()
                .filter_map(|parent| Self::find(parent))
                .find_map(|parent| parent.script(name))
        })
    }

    /// The script of any widget type of the client that `name` names in any case.
    pub fn any_script(name: &str) -> Option<&'static str> {
        WIDGETS
            .iter()
            .find_map(|widget| named_script(widget.scripts, name))
    }
}

fn named_script(scripts: &[&'static str], name: &str) -> Option<&'static str> {
    scripts
        .iter()
        .find(|script| script.eq_ignore_ascii_case(name))
        .copied()
}

#[cfg(test)]
#[path = "native_widget_tests.rs"]
mod tests;
