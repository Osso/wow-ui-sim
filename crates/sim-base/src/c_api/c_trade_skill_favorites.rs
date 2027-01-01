//! Recipe favorite state and deferred notifications (WM83).

use std::collections::HashSet;

/// An empty initial set is an emulated default, not a native preference claim.
#[derive(Debug, Clone, Default)]
pub struct RecipeFavorites {
    favorites: HashSet<i32>,
    pub pending: Vec<(bool, i32)>,
}

impl RecipeFavorites {
    pub fn contains(&self, recipe_id: i32) -> bool {
        self.favorites.contains(&recipe_id)
    }

    pub fn set(&mut self, recipe_id: i32, favorite: bool) -> bool {
        let changed = if favorite {
            self.favorites.insert(recipe_id)
        } else {
            self.favorites.remove(&recipe_id)
        };
        let event = (favorite, recipe_id);
        if changed && !self.pending.contains(&event) {
            self.pending.push(event);
        }
        changed
    }
}
