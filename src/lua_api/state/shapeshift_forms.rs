//! The forms on the stance bar of the player. See `docs/specs/shapeshift-forms.md`.

use super::{ShapeshiftForm, SimState};

impl SimState {
    /// The forms follow the class and the known spells. A form that stays in the list keeps
    /// its active state.
    pub(super) fn refresh_shapeshift_forms(&mut self) {
        let mut forms = source::forms_of_player(self);
        let is_same = forms
            .iter()
            .map(|form| form.spell_id)
            .eq(self.form_spells());
        if is_same {
            return;
        }
        let active = self.active_form_spell();
        for form in &mut forms {
            form.is_active = active == Some(form.spell_id);
        }
        self.shapeshift_forms = forms;
        self.shapeshift_cooldowns.clear();
        if active != self.active_form_spell() {
            self.select_form_power();
        }
    }

    pub(crate) fn form_spells(&self) -> impl Iterator<Item = u32> + '_ {
        self.shapeshift_forms.iter().map(|form| form.spell_id)
    }

    fn active_form_spell(&self) -> Option<u32> {
        let active = self.shapeshift_forms.iter().find(|form| form.is_active);
        active.map(|form| form.spell_id)
    }

    /// The one-based index of the active form; 0 for none.
    pub(crate) fn active_form_index(&self) -> usize {
        let active = self.shapeshift_forms.iter().position(|form| form.is_active);
        active.map_or(0, |index| index + 1)
    }

    /// Only the forms on the stance bar count, not Prowl.
    pub(crate) fn is_stealthed(&self) -> bool {
        self.active_form_spell().is_some_and(source::is_stealth)
    }

    /// The action bar pages of the known forms. INFERRED: page 6 plus the bonus bar offset.
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub(super) fn form_pages(&self) -> impl Iterator<Item = u32> + '_ {
        self.form_spells()
            .filter_map(source::bar_offset)
            .map(|offset| 6 + offset)
    }

    /// Enter the form, or leave it if it is active and a second cast leaves it. Returns
    /// whether the active form changed.
    pub(crate) fn toggle_shapeshift_form(&mut self, index: usize) -> bool {
        let Some(form) = self.shapeshift_forms.get(index) else {
            return false;
        };
        let was_active = form.is_active;
        if was_active && !source::second_cast_leaves(form.spell_id) {
            return false;
        }
        for form in &mut self.shapeshift_forms {
            form.is_active = false;
        }
        self.shapeshift_forms[index].is_active = !was_active;
        self.select_form_power();
        true
    }
}

/// Classic and Forever: the known spells of `data/shapeshift_forms/<client>.tsv`.
/// `tools/gen_shapeshift_forms.py` describes the rows. Anniversary reads the Era table.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
mod source {
    use super::{ShapeshiftForm, SimState};
    use std::collections::{HashMap, HashSet};
    use std::sync::OnceLock;

    #[cfg(feature = "client-wrath")]
    const ROWS: &str = include_str!("../../../data/shapeshift_forms/wrath.tsv");
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    const ROWS: &str = include_str!("../../../data/shapeshift_forms/era.tsv");
    #[cfg(feature = "client-mists")]
    const ROWS: &str = include_str!("../../../data/shapeshift_forms/mists.tsv");
    #[cfg(feature = "client-wowforever")]
    const ROWS: &str = include_str!("../../../data/shapeshift_forms/wowforever.tsv");

    /// `SpellShapeshiftForm` ID.
    const STEALTH_FORM: i32 = 30;

    struct FormSpell {
        order: i32,
        /// `SpellShapeshiftForm` ID; 0 for an aura, a seal or a presence without a form.
        form: i32,
        /// 0 for a form without a bonus bar.
        bar_offset: u32,
        second_cast_leaves: bool,
        /// The spell that this one replaces; 0 for none.
        replaces: u32,
    }

    fn form_spells() -> &'static HashMap<u32, FormSpell> {
        static SPELLS: OnceLock<HashMap<u32, FormSpell>> = OnceLock::new();
        SPELLS.get_or_init(|| {
            let rows = ROWS.lines().filter(|row| !row.starts_with('#'));
            rows.map(parse_row).collect()
        })
    }

    fn parse_row(row: &str) -> (u32, FormSpell) {
        let fields: Option<Vec<i32>> = row.split('\t').map(|field| field.parse().ok()).collect();
        let Some(&[spell, order, form, bar_offset, leaves, replaces]) = fields.as_deref() else {
            panic!("shapeshift form table: bad row {row:?}");
        };
        let form_spell = FormSpell {
            order,
            form,
            bar_offset: bar_offset as u32,
            second_cast_leaves: leaves == 1,
            replaces: replaces as u32,
        };
        (spell as u32, form_spell)
    }

    pub(super) fn second_cast_leaves(spell_id: u32) -> bool {
        form_spells()
            .get(&spell_id)
            .is_none_or(|spell| spell.second_cast_leaves)
    }

    pub(super) fn bar_offset(spell_id: u32) -> Option<u32> {
        let spell = form_spells().get(&spell_id)?;
        (spell.bar_offset != 0).then_some(spell.bar_offset)
    }

    pub(super) fn is_stealth(spell_id: u32) -> bool {
        form_spells()
            .get(&spell_id)
            .is_some_and(|spell| spell.form == STEALTH_FORM)
    }

    /// Only the last known rank is a form.
    pub(super) fn forms_of_player(sim: &SimState) -> Vec<ShapeshiftForm> {
        let table = form_spells();
        let known = sim.known_spells.iter();
        let mut forms: Vec<(i32, u32)> = known
            .filter_map(|id| table.get(id).map(|spell| (spell.order, *id)))
            .collect();
        let replaced: HashSet<u32> = forms
            .iter()
            .flat_map(|(_, id)| lower_ranks(&table[id]))
            .collect();
        forms.retain(|(_, id)| !replaced.contains(id));
        forms.sort_unstable();
        forms.into_iter().filter_map(|(_, id)| form(id)).collect()
    }

    fn lower_ranks(spell: &'static FormSpell) -> impl Iterator<Item = u32> {
        let lower = |id: u32| (id != 0).then_some(id);
        std::iter::successors(lower(spell.replaces), move |id| {
            form_spells()
                .get(id)
                .and_then(|spell| lower(spell.replaces))
        })
    }

    fn form(spell_id: u32) -> Option<ShapeshiftForm> {
        let spell = crate::spells::get_spell(spell_id)?;
        Some(ShapeshiftForm {
            name: spell.name.to_owned(),
            texture: texture(spell.icon_file_data_id),
            spell_id,
            is_active: false,
            is_castable: true,
        })
    }

    /// Wrath returns the path of the icon, the other clients its file ID.
    fn texture(icon: u32) -> String {
        if !cfg!(feature = "client-wrath") {
            return icon.to_string();
        }
        crate::manifest_interface_data::get_texture_path(icon)
            .unwrap_or("Interface/Icons/INV_Misc_QuestionMark")
            .to_owned()
    }
}

/// Retail and PTR. INFERRED scenario membership and order; the spell IDs and icons are
/// catalog data.
#[cfg(feature = "retail-12-1-5")]
mod source {
    use super::{ShapeshiftForm, SimState};
    use crate::lua_api::globals::spellbook_data::spell_metadata;

    const TRAVEL_FORM: u32 = 783;
    const STEALTH: u32 = 1784;

    pub(super) fn is_stealth(spell_id: u32) -> bool {
        spell_id == STEALTH
    }

    pub(super) fn second_cast_leaves(_spell_id: u32) -> bool {
        true
    }

    pub(super) fn forms_of_player(sim: &SimState) -> Vec<ShapeshiftForm> {
        let spells: &[u32] = match sim.player.class_index {
            1 => &[386164, 386208, 386196],
            2 => return paladin_auras(),
            4 => &[STEALTH],
            11 => &[768, 5487, TRAVEL_FORM],
            _ => &[],
        };
        spells.iter().copied().filter_map(class_form).collect()
    }

    fn paladin_auras() -> Vec<ShapeshiftForm> {
        let auras = [
            (465, "Devotion Aura"),
            (32223, "Crusader Aura"),
            (183435, "Retribution Aura"),
        ];
        Vec::from(auras.map(|(id, name)| paladin_aura(id, name)))
    }

    fn paladin_aura(spell_id: u32, fallback_name: &str) -> ShapeshiftForm {
        let spell = crate::spells::get_spell(spell_id);
        let texture = spell.and_then(|spell| {
            crate::manifest_interface_data::get_texture_path(spell.icon_file_data_id)
        });
        ShapeshiftForm {
            name: spell.map_or(fallback_name, |spell| spell.name).to_owned(),
            texture: texture
                .unwrap_or("Interface/Icons/INV_Misc_QuestionMark")
                .to_owned(),
            spell_id,
            is_active: false,
            is_castable: true,
        }
    }

    fn class_form(spell_id: u32) -> Option<ShapeshiftForm> {
        // The spellbook catalog records Travel Form's display data under its learned entry.
        const TRAVEL_FORM_LEARNED_ENTRY: u32 = 159456;
        let display_id = if spell_id == TRAVEL_FORM {
            TRAVEL_FORM_LEARNED_ENTRY
        } else {
            spell_id
        };
        let (name, _, icon) = spell_metadata(display_id)?;
        Some(ShapeshiftForm {
            name: name.to_owned(),
            texture: icon.to_string(),
            spell_id,
            is_active: false,
            is_castable: true,
        })
    }
}
