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
        let find = |search: ScriptSearch| {
            WIDGETS
                .iter()
                .find_map(|widget| search(widget.scripts, name))
        };
        find(exact_script).or_else(|| find(script_in_any_case))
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
