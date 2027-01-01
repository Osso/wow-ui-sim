//! The forms on the stance bar of the player. See `docs/specs/shapeshift-forms.md`.

#[cfg(any(
    all(
        feature = "retail-12-1-5",
        not(any(
            feature = "client-wrath",
            feature = "client-mists",
            feature = "client-era",
            feature = "client-anniversary",
            feature = "client-wowforever"
        ))
    ),
    any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )
))]
use super::ShapeshiftForm;
use super::SimState;
use crate::lua_api::game_data::{AuraInfo, player_aura};
use crate::spell_description_resolver::has_aura;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `SpellShapeshiftForm` ID.
const STEALTH_FORM: u32 = 30;

/// Prowl and its ranks. The spell sets no form, so it is not on the stance bar.
const PROWL: [u32; 3] = [5215, 6783, 9913];

const CAT_FORM: u32 = 768;

/// Client, spell, mask of the forms in which the client casts the spell (bit 0 is form 1), 1 if it also casts
/// it without a form, and the names of the needed forms.
const NEEDED_FORMS: &str = include_str!("../../../../../data/shapeshift_forms/needed_forms.tsv");

#[derive(Clone, Copy)]
struct NeededForms {
    mask: u32,
    is_free_without_form: bool,
    names: &'static str,
}

/// `None` for a spell that needs no form.
fn needed_forms(spell_id: u32) -> Option<NeededForms> {
    static FORMS: LazyLock<HashMap<u32, NeededForms>> = LazyLock::new(read_needed_forms);
    FORMS.get(&spell_id).copied()
}

/// Client, mask of forms, and the spells that the client does not cast in these forms.
const REFUSED_IN_FORMS: &str =
    include_str!("../../../../../data/shapeshift_forms/refused_in_forms.tsv");

/// The mask of the forms that the spell does not fit.
fn refused_forms(spell_id: u32) -> u32 {
    static FORMS: LazyLock<HashMap<u32, u32>> = LazyLock::new(read_refused_forms);
    FORMS.get(&spell_id).copied().unwrap_or(0)
}

/// Why the form of the player stops a spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormRefusal {
    /// The spell needs one of these forms.
    Needs(&'static str),
    /// The spell does not fit the active form.
    InForm,
}

/// The rows of this client behind its name.
fn client_rows(table: &'static str) -> impl Iterator<Item = &'static str> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let client = match ACTIVE {
        ClientProfile::Anniversary => ClientProfile::Era,
        client => client,
    };
    let key = format!("{}\t", client.cache_subdir());
    table.lines().filter_map(move |row| row.strip_prefix(&key))
}

fn read_needed_forms() -> HashMap<u32, NeededForms> {
    client_rows(NEEDED_FORMS)
        .map(|row| {
            let cells: Vec<&'static str> = row.split('\t').collect();
            let [spell_id, mask, is_free, names] = cells[..] else {
                panic!("row of needed_forms.tsv: {row}");
            };
            let forms = NeededForms {
                mask: mask.parse().expect("mask of needed_forms.tsv"),
                is_free_without_form: is_free == "1",
                names,
            };
            let spell_id = spell_id.parse().expect("spell ID of needed_forms.tsv");
            (spell_id, forms)
        })
        .collect()
}

fn read_refused_forms() -> HashMap<u32, u32> {
    client_rows(REFUSED_IN_FORMS)
        .flat_map(|row| {
            let (mask, spells) = row.split_once('\t').expect("mask of refused_in_forms.tsv");
            let mask: u32 = mask.parse().expect("mask of refused_in_forms.tsv");
            let spells = spells.split(',');
            spells.map(move |spell| (spell.parse().expect("spell of refused_in_forms.tsv"), mask))
        })
        .collect()
}

/// Client, aura, and the spells that pass the check of the form while the player has the aura (Shadow Dance).
const FREED_SPELLS: &str = include_str!("../../../../../data/shapeshift_forms/freed_spells.tsv");

/// The auras that free the spell from the check of the form.
fn freeing_auras(spell_id: u32) -> impl Iterator<Item = u32> {
    client_rows(FREED_SPELLS).filter_map(move |row| {
        let (aura, spells) = row.split_once('\t').expect("aura of freed_spells.tsv");
        let is_freed = spells.split(',').any(|spell| spell.parse() == Ok(spell_id));
        is_freed.then(|| aura.parse().expect("aura ID of freed_spells.tsv"))
    })
}

/// What the events of a form change report.
#[derive(Clone)]
pub(crate) struct FormState {
    pub(crate) spell: Option<u32>,
    pub(crate) power_type: i32,
    pub(crate) is_stealthed: bool,
    /// The instance IDs of all auras of the player.
    pub(crate) auras: Vec<i32>,
}

pub struct FormChange {
    pub(crate) before: FormState,
    pub(crate) after: FormState,
}

impl FormChange {
    pub(crate) fn has_new_form(&self) -> bool {
        self.before.spell != self.after.spell
    }

    /// The events of the form include `UNIT_DISPLAYPOWER`.
    pub fn has_power_event(&self) -> bool {
        self.has_new_form() && self.before.power_type != self.after.power_type
    }
}

/// `active` is the bit of the active form; `None` without a form. VERIFIED on Retail, PTR, Forever and Mists (clean
/// room answer 500, 2): the excluded forms come first, also for a form that counts as none. The table has the
/// refusal in a real shape only for the forms that the spell does not need, and it comes before the unmet need.
fn refusal_in_form(spell_id: u32, active: Option<u32>) -> Option<FormRefusal> {
    if active.is_some_and(|bit| refused_forms(spell_id) & bit != 0) {
        return Some(FormRefusal::InForm);
    }
    let needed = needed_forms(spell_id)?;
    let fits = active.map_or(needed.is_free_without_form, |bit| needed.mask & bit != 0);
    (!fits).then_some(FormRefusal::Needs(needed.names))
}

impl SimState {
    pub(crate) fn form_state(&self) -> FormState {
        let auras = self.player.buffs.iter();
        FormState {
            spell: self.active_form_spell(),
            power_type: self.player.power_type,
            is_stealthed: self.is_stealthed(),
            auras: auras.map(|aura| aura.aura_instance_id).collect(),
        }
    }

    pub(crate) fn form_change_since(&self, before: FormState) -> FormChange {
        FormChange {
            before,
            after: self.form_state(),
        }
    }

    /// The forms follow the class and the known spells. A form that stays in the list keeps
    /// its active state. A higher rank takes the place of the active form, with a new buff.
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
        if let Some(spell) = active
            && !self.is_listed(spell)
        {
            let higher_rank = self
                .form_spells()
                .find(|&form| source::replaces(form, spell));
            self.set_form(higher_rank);
        }
        self.follow_form_buffs();
    }

    /// INFERRED scenario policy: a warrior or monk of the Classic clients and Forever always has
    /// a stance, because it is a form that a second cast does not leave. Without one, the first
    /// known stance is active, but it does not hide the actions of page 1 behind an empty page.
    /// The stances of Retail and PTR are no forms.
    pub(super) fn enter_start_stance(&mut self) {
        if self.active_form_spell().is_some() {
            return;
        }
        let start = self.form_spells().find(|&form| is_permanent_form(form));
        if start.is_some_and(|stance| !self.hides_the_main_bar(stance)) {
            self.set_form(start);
        }
    }

    /// Call after a host replaced the action bars.
    pub(super) fn restart_stance(&mut self) {
        if self.active_form_spell().is_some_and(is_permanent_form) {
            self.set_form(None);
        }
        self.enter_start_stance();
    }

    fn hides_the_main_bar(&self, form: u32) -> bool {
        use crate::spell_auto_place::page_is_empty;
        let page = source::bar_offset(form).map(|offset| 6 + offset);
        page.is_some_and(|page| page_is_empty(self, page)) && !page_is_empty(self, 1)
    }

    /// The power, the bonus bar and the usability of spells follow the active form.
    pub(crate) fn follow_active_form(&mut self) {
        self.select_form_power();
        self.refresh_bonus_bar();
        self.usability_watch.mark_dirty();
    }

    /// The only writer of the bonus bar. VERIFIED on Mists and Retail (clean room answer 292),
    /// INFERRED on the other clients: a form with a bar offset shows page 6 plus the offset, and
    /// a form with preset spells shows no bonus bar. The client reads an aura of type 446
    /// (Skyriding) before the form; the simulator has no such aura.
    fn refresh_bonus_bar(&mut self) {
        let offset = self.active_form_spell().and_then(source::bar_offset);
        let index = offset.map_or(0, |offset| 6 + offset as i32);
        if index == self.bonus_bar_index {
            return;
        }
        self.bonus_bar_index = index;
        self.has_bonus_action_bar = index != 0;
        self.bonus_bar_changed = true;
    }

    pub fn form_spells(&self) -> impl Iterator<Item = u32> + '_ {
        self.shapeshift_forms.iter().map(|form| form.spell_id)
    }

    fn is_listed(&self, spell_id: u32) -> bool {
        self.form_spells().any(|form| form == spell_id)
    }

    /// The active form of the list, or else the form of a spell that is not in the list.
    pub(super) fn active_form_spell(&self) -> Option<u32> {
        // The client searches from the last form to the first (VERIFIED, clean room answer 292).
        let listed = self.shapeshift_forms.iter().rfind(|form| form.is_active);
        listed
            .map(|form| form.spell_id)
            .or_else(|| self.newest_form_buff(|id| source::form_id(id) != 0))
    }

    fn newest_form_buff(&self, is_wanted: impl Fn(u32) -> bool) -> Option<u32> {
        let buffs = self.player.buffs.iter().rev();
        buffs
            .filter(|aura| is_form_buff(aura))
            .map(|aura| aura.spell_id as u32)
            .find(|&id| is_wanted(id))
    }

    /// The `SpellShapeshiftForm` ID of the active form; `None` for a spell without a form.
    pub fn active_form_id(&self) -> Option<u32> {
        self.active_form_spell()
            .map(source::form_id)
            .filter(|&form| form != 0)
    }

    /// The one-based index of the active form; 0 for none. VERIFIED (clean room answer 292): a
    /// form that is not in the list has the length of the list plus 1.
    pub fn active_form_index(&self) -> usize {
        let forms = &self.shapeshift_forms;
        match forms.iter().rposition(|form| form.is_active) {
            Some(index) => index + 1,
            None if self.active_form_spell().is_some() => forms.len() + 1,
            None => 0,
        }
    }

    /// The form Stealth, or the buff Prowl.
    pub fn is_stealthed(&self) -> bool {
        self.active_form_id() == Some(STEALTH_FORM) || PROWL.iter().any(|&id| self.has_own_buff(id))
    }

    /// Why the active form stops the spell. An aura with the effect 275 and the class mask of the spell frees it.
    /// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 496, Q4): the aura, the attribute that frees a
    /// spell from the check, and the attribute that counts only without a form. The flag 1
    /// of a form that counts as none is VERIFIED there too (answer 500). UNKNOWN: a direct cast of the active form; it is not stopped.
    fn form_refusal(&self, spell_id: u32) -> Option<FormRefusal> {
        if self.active_form_spell() == Some(spell_id) {
            return None;
        }
        let active = self
            .active_form_id()
            .map(|form| 1u32.checked_shl(form - 1).unwrap_or(0));
        let refusal = refusal_in_form(spell_id, active)?;
        let is_freed = freeing_auras(spell_id).any(|aura| has_aura(self, aura));
        (!is_freed).then_some(refusal)
    }

    /// The names of the forms that the spell needs, and whether the player is in one of them. INFERRED: a spell that
    /// the client also casts without a form does not name its forms.
    pub fn shown_form_need(&self, spell_id: u32) -> Option<(&'static str, bool)> {
        let needed = needed_forms(spell_id).filter(|needed| !needed.is_free_without_form)?;
        let is_refused = matches!(self.form_refusal(spell_id), Some(FormRefusal::Needs(_)));
        Some((needed.names, !is_refused))
    }

    /// The refusal of a cast after the client had the chance to leave the form.
    pub fn blocking_form(&self, spell_id: u32) -> Option<FormRefusal> {
        self.form_refusal(spell_id)
            .filter(|&refusal| !self.can_leave_form_after(refusal))
    }

    /// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 496, Q4): with `autoUnshift` the client can
    /// cancel a form that the spell does not fit, but it never enters a needed form.
    pub fn leaves_form_for(&self, spell_id: u32) -> bool {
        self.form_refusal(spell_id)
            .is_some_and(|refusal| self.can_leave_form_after(refusal))
    }

    fn can_leave_form_after(&self, refusal: FormRefusal) -> bool {
        refusal == FormRefusal::InForm
            && self.can_cancel_form()
            && self.cvars.get_bool("autoUnshift")
    }

    fn has_own_buff(&self, spell_id: u32) -> bool {
        let mut own = self.player.buffs.iter().filter(|aura| is_own_buff(aura));
        own.any(|aura| aura.spell_id as u32 == spell_id)
    }

    /// The action bar pages of the known forms. INFERRED: page 6 plus the bonus bar offset.
    #[cfg(not(feature = "retail-12-1-5"))]
    pub(super) fn form_pages(&self) -> impl Iterator<Item = u32> + '_ {
        self.form_spells()
            .filter_map(source::bar_offset)
            .map(|offset| 6 + offset)
    }

    pub(crate) fn is_form_or_prowl(&self, spell_id: u32) -> bool {
        PROWL.contains(&spell_id) || source::is_form_spell(spell_id) || self.is_listed(spell_id)
    }

    /// The server ends a mount for the form of a druid. INFERRED (clean room answer 540, 3): the
    /// client itself neither dismounts nor refuses the cast.
    pub(crate) fn form_ends_the_mount(&self, spell_id: u32) -> bool {
        const DRUID: i32 = 11;
        self.player.class_index == DRUID
            && (PROWL.contains(&spell_id) || source::form_id(spell_id) != 0)
    }

    /// A completed cast enters the form. The spell can be a lower rank, which is not on the
    /// stance bar. UNKNOWN: what the server does for an active spell. The simulator keeps it,
    /// with the same buff.
    pub(crate) fn cast_form(&mut self, spell_id: u32) {
        if self.is_active_form_spell(spell_id) {
            return;
        }
        if PROWL.contains(&spell_id) {
            self.enter_prowl(spell_id);
        } else {
            self.set_form(Some(spell_id));
        }
    }

    fn is_active_form_spell(&self, spell_id: u32) -> bool {
        self.active_form_spell() == Some(spell_id) || self.has_own_buff(spell_id)
    }

    /// Prowl is a buff beside Cat Form. INFERRED from the text of the spell (clean room answer
    /// 305): the server also enters Cat Form. A client that needs the form refuses the cast.
    fn enter_prowl(&mut self, spell_id: u32) {
        if self.active_form_spell() != Some(CAT_FORM) {
            self.set_form(Some(CAT_FORM));
        }
        let prowl = player_aura(self, spell_id);
        let buffs = &mut self.player.buffs;
        buffs.retain(|aura| !(is_own_buff(aura) && PROWL.contains(&(aura.spell_id as u32))));
        buffs.extend(prowl);
    }

    /// The client cancels an active spell instead of a cast. VERIFIED on Mists and Retail (clean
    /// room answer 305), INFERRED on the other clients: the spell has an active icon, and the
    /// player has its aura, from any caster. A form without a buff counts as its aura.
    pub(crate) fn click_cancels(&self, spell_id: u32) -> bool {
        let has_active_icon = PROWL.contains(&spell_id)
            || self.is_form_or_prowl(spell_id) && source::has_active_icon(spell_id);
        let mut buffs = self.player.buffs.iter().filter(|aura| aura.is_helpful);
        has_active_icon
            && (self.active_form_spell() == Some(spell_id)
                || buffs.any(|aura| aura.spell_id as u32 == spell_id))
    }

    /// Cancel an active spell of the form model. A stance of a warrior or monk stays.
    pub(crate) fn cancel_form_spell(&mut self, spell_id: u32) {
        if source::refuses_cancel(spell_id) {
            return;
        }
        if !PROWL.contains(&spell_id) && self.is_active_form_spell(spell_id) {
            self.set_form(None);
        }
        let buffs = &mut self.player.buffs;
        buffs.retain(|aura| !(aura.is_helpful && aura.spell_id as u32 == spell_id));
    }

    /// `CancelShapeshiftForm` cancels the aura of type 36 with the current form. Stealth has
    /// another aura type on Retail. VERIFIED on Mists and Retail (clean room answer 305).
    pub fn can_cancel_form(&self) -> bool {
        let is_modern = cfg!(feature = "retail-12-1-5");
        self.active_form_spell().is_some_and(|spell| {
            let form = source::form_id(spell);
            let has_form_aura = form != 0 && !(is_modern && form == STEALTH_FORM);
            has_form_aura && !source::refuses_cancel(spell)
        })
    }

    /// The only writer of the active form and its buff. A change of the form also ends Prowl.
    pub(crate) fn set_form(&mut self, spell_id: Option<u32>) {
        for form in &mut self.shapeshift_forms {
            form.is_active = spell_id == Some(form.spell_id);
        }
        let new_buff = spell_id
            .filter(|&id| source::puts_buff(id) && !self.has_own_buff(id))
            .and_then(|id| player_aura(self, id));
        let buffs = &mut self.player.buffs;
        buffs.retain(|aura| !is_form_buff(aura) || spell_id == Some(aura.spell_id as u32));
        buffs.extend(new_buff);
        self.follow_active_form();
    }

    /// Call after a change of the player's auras from outside. The newest buff of a form or of a
    /// listed spell selects the active form. A form without a buff, as a warrior stance, stays.
    pub fn follow_form_buffs(&mut self) {
        let active = self.active_form_spell();
        if active.is_some_and(|form| !source::puts_buff(form)) {
            return;
        }
        let newest = self.newest_form_buff(|id| source::form_id(id) != 0 || self.is_listed(id));
        if newest != active {
            self.set_form(newest);
        }
    }
}

/// A form that the player cannot cancel: the stances of a warrior or monk.
fn is_permanent_form(spell_id: u32) -> bool {
    source::form_id(spell_id) != 0 && source::refuses_cancel(spell_id)
}

fn is_own_buff(aura: &AuraInfo) -> bool {
    aura.is_helpful && aura.source_unit == "player"
}

fn is_form_buff(aura: &AuraInfo) -> bool {
    let spell_id = aura.spell_id as u32;
    is_own_buff(aura) && (PROWL.contains(&spell_id) || source::is_form_spell(spell_id))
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
    use crate::spell_lookup::{get_spell_icon, get_spell_name};
    use std::collections::{HashMap, HashSet};
    use std::sync::OnceLock;

    #[cfg(feature = "client-wrath")]
    const ROWS: &str = include_str!("../../../../../data/shapeshift_forms/wrath.tsv");
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    const ROWS: &str = include_str!("../../../../../data/shapeshift_forms/era.tsv");
    #[cfg(feature = "client-mists")]
    const ROWS: &str = include_str!("../../../../../data/shapeshift_forms/mists.tsv");
    #[cfg(feature = "client-wowforever")]
    const ROWS: &str = include_str!("../../../../../data/shapeshift_forms/wowforever.tsv");

    struct FormSpell {
        order: i32,
        /// `SpellShapeshiftForm` ID; 0 for an aura, a seal or a presence without a form.
        form: u32,
        /// 0 for a form without a bonus bar or with preset spells.
        bar_offset: u32,
        has_active_icon: bool,
        refuses_cancel: bool,
        /// The spell that this one replaces; 0 for none.
        replaces: u32,
        puts_buff: bool,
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
        let Some(
            &[
                spell,
                order,
                form,
                bar_offset,
                icon,
                refused,
                replaces,
                buff,
            ],
        ) = fields.as_deref()
        else {
            panic!("shapeshift form table: bad row {row:?}");
        };
        let form_spell = FormSpell {
            order,
            form: form as u32,
            bar_offset: bar_offset as u32,
            has_active_icon: icon == 1,
            refuses_cancel: refused == 1,
            replaces: replaces as u32,
            puts_buff: buff == 1,
        };
        (spell as u32, form_spell)
    }

    pub(super) fn is_form_spell(spell_id: u32) -> bool {
        form_spells().contains_key(&spell_id)
    }

    pub(super) fn puts_buff(spell_id: u32) -> bool {
        form_spells()
            .get(&spell_id)
            .is_some_and(|spell| spell.puts_buff)
    }

    /// A spell that a host lists has no row; its button cancels it.
    pub(super) fn has_active_icon(spell_id: u32) -> bool {
        form_spells()
            .get(&spell_id)
            .is_none_or(|spell| spell.has_active_icon)
    }

    pub(super) fn refuses_cancel(spell_id: u32) -> bool {
        form_spells()
            .get(&spell_id)
            .is_some_and(|spell| spell.refuses_cancel)
    }

    pub(super) fn bar_offset(spell_id: u32) -> Option<u32> {
        let spell = form_spells().get(&spell_id)?;
        (spell.bar_offset != 0).then_some(spell.bar_offset)
    }

    pub(super) fn form_id(spell_id: u32) -> u32 {
        form_spells().get(&spell_id).map_or(0, |spell| spell.form)
    }

    /// Only the last known rank is a form.
    pub(super) fn forms_of_player(sim: &SimState) -> Vec<ShapeshiftForm> {
        let table = form_spells();
        let known = crate::lua_api::globals::spellbook_data::known_player_spells(sim);
        let mut forms: Vec<(i32, u32)> = known
            .filter_map(|id| table.get(&id).map(|spell| (spell.order, id)))
            .collect();
        let replaced: HashSet<u32> = forms
            .iter()
            .flat_map(|(_, id)| lower_ranks(&table[id]))
            .collect();
        forms.retain(|(_, id)| !replaced.contains(id));
        forms.sort_unstable();
        // A learned spell can also be on an imported bar.
        forms.dedup();
        forms.into_iter().filter_map(|(_, id)| form(id)).collect()
    }

    pub(super) fn replaces(higher_rank: u32, spell_id: u32) -> bool {
        form_spells()
            .get(&higher_rank)
            .is_some_and(|spell| lower_ranks(spell).any(|id| id == spell_id))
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
        Some(ShapeshiftForm {
            name: get_spell_name(spell_id)?.to_owned(),
            texture: texture(get_spell_icon(spell_id).unwrap_or_default()),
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
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )))]
    use super::ShapeshiftForm;
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )))]
    use super::SimState;
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )))]
    use crate::spell_lookup::get_spell_icon;
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )))]
    use crate::spell_lookup::get_spell_name;

    const TRAVEL_FORM: u32 = 783;
    const STEALTH: u32 = 1784;
    const WARRIOR_STANCES: [u32; 3] = [386_164, 386_208, 386_196];

    /// VERIFIED data: Cat and Bear Form have aura 36 with the form. INFERRED: the aura 443 of
    /// Stealth sets form 30, and Travel Form has the form of its ground spell. The auras of the
    /// paladin and the stances of the warrior have no form.
    pub(super) fn form_id(spell_id: u32) -> u32 {
        match spell_id {
            768 => 1,
            TRAVEL_FORM => 3,
            5487 => 5,
            STEALTH => super::STEALTH_FORM,
            _ => 0,
        }
    }

    /// `SpellShapeshiftForm.BonusActionBar`.
    pub(super) fn bar_offset(spell_id: u32) -> Option<u32> {
        match form_id(spell_id) {
            1 | super::STEALTH_FORM => Some(1),
            5 => Some(3),
            _ => None,
        }
    }

    /// The listed spells of all classes, and Concentration Aura.
    pub(super) fn is_form_spell(spell_id: u32) -> bool {
        const PALADIN_AURAS: [u32; 4] = [465, 32223, 183435, 317_920];
        form_id(spell_id) != 0
            || PALADIN_AURAS.contains(&spell_id)
            || WARRIOR_STANCES.contains(&spell_id)
    }

    /// VERIFIED data: none of these spells has the hidden flag of `SpellMisc.Attributes_1`.
    pub(super) fn puts_buff(spell_id: u32) -> bool {
        is_form_spell(spell_id)
    }

    /// VERIFIED data: `SpellMisc.ActiveIconFileDataID` is not 0 for all these spells.
    pub(super) fn has_active_icon(_spell_id: u32) -> bool {
        true
    }

    /// VERIFIED data: bit 31 of `SpellMisc.Attributes_0`.
    pub(super) fn refuses_cancel(spell_id: u32) -> bool {
        WARRIOR_STANCES.contains(&spell_id)
    }

    /// The lists have no ranks.
    pub(super) fn replaces(_higher_rank: u32, _spell_id: u32) -> bool {
        false
    }

    pub(super) fn forms_of_player(sim: &SimState) -> Vec<ShapeshiftForm> {
        let spells: &[u32] = match sim.player.class_index {
            1 => &WARRIOR_STANCES,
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
        let texture =
            get_spell_icon(spell_id).and_then(crate::manifest_interface_data::get_texture_path);
        ShapeshiftForm {
            name: get_spell_name(spell_id).unwrap_or(fallback_name).to_owned(),
            texture: texture
                .unwrap_or("Interface/Icons/INV_Misc_QuestionMark")
                .to_owned(),
            spell_id,
            is_active: false,
            is_castable: true,
        }
    }

    fn class_form(spell_id: u32) -> Option<ShapeshiftForm> {
        Some(ShapeshiftForm {
            name: get_spell_name(spell_id)?.to_owned(),
            texture: get_spell_icon(spell_id)?.to_string(),
            spell_id,
            is_active: false,
            is_castable: true,
        })
    }
}
