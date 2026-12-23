//! Data-only Wrath currency list records.

#[derive(Clone, Debug, Default)]
pub struct CurrencyToken {
    pub name: String,
    pub count: i32,
    pub extra_currency_type: i32,
    pub icon: String,
    pub item_id: Option<i32>,
    pub watched: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CurrencyCategory {
    pub name: String,
    pub expanded: bool,
    pub currencies: Vec<CurrencyToken>,
}

#[derive(Default)]
pub struct CurrencyListState {
    pub categories: Vec<CurrencyCategory>,
    /// Currency name to the category that it left for `UNUSED`.
    pub unused_from: std::collections::HashMap<String, String>,
}

/// Header of the currencies that the player marked as unused.
#[cfg(feature = "client-wrath")]
const UNUSED: &str = "Unused";

#[cfg(feature = "client-wrath")]
impl CurrencyListState {
    pub(crate) fn displayed_rows(&self) -> impl Iterator<Item = (usize, Option<usize>)> + '_ {
        self.categories
            .iter()
            .enumerate()
            .flat_map(|(category, data)| {
                let shown = if data.expanded {
                    data.currencies.len()
                } else {
                    0
                };
                std::iter::once((category, None))
                    .chain((0..shown).map(move |token| (category, Some(token))))
            })
    }

    pub(crate) fn is_unused(&self, name: &str) -> bool {
        self.unused_from.contains_key(name)
    }

    /// Move the currency in a displayed row to the "Unused" header or back.
    pub(crate) fn set_unused(&mut self, index: i32, unused: bool) {
        let Some((category, Some(token))) = self.displayed_row(index) else {
            return;
        };
        let name = self.categories[category].currencies[token].name.clone();
        if self.is_unused(&name) == unused {
            return;
        }
        let token = self.categories[category].currencies.remove(token);
        let home = if unused {
            let home = self.categories[category].name.clone();
            self.unused_from.insert(name, home);
            UNUSED.to_string()
        } else {
            self.unused_from.remove(&name).unwrap_or_default()
        };
        self.category_mut(&home).currencies.push(token);
        self.categories
            .retain(|row| row.name != UNUSED || !row.currencies.is_empty());
    }

    fn category_mut(&mut self, name: &str) -> &mut CurrencyCategory {
        let index = self.categories.iter().position(|row| row.name == name);
        let index = index.unwrap_or_else(|| {
            self.categories.push(CurrencyCategory {
                name: name.to_string(),
                expanded: true,
                currencies: Vec::new(),
            });
            self.categories.len() - 1
        });
        &mut self.categories[index]
    }

    pub(crate) fn displayed_row(&self, index: i32) -> Option<(usize, Option<usize>)> {
        let offset = usize::try_from(index.checked_sub(1)?).ok()?;
        self.displayed_rows().nth(offset)
    }
}
