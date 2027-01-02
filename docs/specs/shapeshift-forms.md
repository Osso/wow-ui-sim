# Shapeshift forms

`GetNumShapeshiftForms` and `GetShapeshiftFormInfo` give the forms of the stance bar. The stock bar reads them again for `UPDATE_SHAPESHIFT_FORMS` (`Blizzard_ActionBar/Shared/StanceBar.lua`, `FrameXML/BonusActionBarFrame.lua` of Wrath).

## Data

`tools/gen_shapeshift_forms.py` writes `data/blizzard/shapeshift_forms/<client>.tsv` from the DB2 tables of the client. Anniversary reads the Era table. `needed_forms.tsv` has the spells that need a form, for all clients. `freed_spells.tsv` has the auras that free such a spell: aura effect 275 with the class mask of the spell, for example Shadow Dance, Fluid Form 449193 (Shred and Mangle) and Warbringer. VERIFIED in the client tables; INFERRED: the action test reads them.

## What it must do

- [ ] Wrath, Mists, Era, Anniversary and Forever: the list holds the known spells of the table. INFERRED: a table spell can be learned and has a shapeshift aura, or has bit 0x10 of `SpellMisc.Attributes_2` (paladin auras and seals, hunter aspects, death knight presences).
- [ ] INFERRED: the order is `SpellShapeshift.StanceBarOrder` (0 without a record), then the spell ID.
- [ ] INFERRED: only the last known rank of a chain is in the list. The chain is `SkillLineAbility.SupercedesSpell`; Mists also has `SpecializationSpells.OverridesSpellID`.
- [ ] Retail and PTR keep a scenario list for each class (INFERRED membership and order). A Paladin has only the auras of the list that the player knows.
- [ ] The list follows a change of class, level, race, specialization and known spells. A form that stays in the list stays active. A form of an imported action bar counts as known, also for another class, until the next import.
- [ ] INFERRED: a new higher rank of the active form becomes the active form in the same step, with its buff.
- [ ] `UPDATE_SHAPESHIFT_FORMS` follows `SPELLS_CHANGED` and only when the list changed. A class change on Retail, PTR and Forever always sends it.
- [ ] A completed cast of a spell of the table enters its form. UNKNOWN: what the server does with a cast of an active spell. The simulator keeps it, with the same buff and without an event.
- [ ] The active form is the last active one of the list. VERIFIED on Mists and Retail (clean room answer 292, as all VERIFIED rules below), INFERRED on the other clients.
- [ ] `GetShapeshiftFormID()` is the `SpellShapeshiftForm` ID of the active form. It is one nil without a form and for a listed spell without a form (paladin auras, seals, aspects, presences). `GetShapeshiftForm(true)` is 0 for such a spell.
- [ ] Classic clients and Forever: a warrior or monk without a stance enters the first known one (Battle Stance for a new warrior). INFERRED scenario policy. It does not enter a stance whose page has no action while page 1 has one, because the main bar would be empty. The rule applies after each change of the character and after the import of a snapshot; it stores nothing.
- [ ] `A_Admin.SetActionSlot` writes the slot and never changes the form. The main bar of a warrior in Battle Stance shows the slots 73 to 84, not 1 to 12. A script fills the slots of the page `C_ActionBar.GetBonusBarIndex()`, or page 1 when that is 0.
- [ ] The login sends `UPDATE_SHAPESHIFT_FORM` before `PLAYER_LOGIN`, only for a character that is already in a form. VERIFIED on Mists and Retail (clean room answer 107), INFERRED on the other clients. A UI reload does not send it.
- [ ] Retail and PTR: Stealth is form 30. INFERRED from its aura 443 with the value 30. The warrior stances and the paladin auras are no forms there.
- [ ] The texture is a path on Wrath and a file ID on the other clients of the table.

### Cancel of an active spell

VERIFIED on Mists and Retail (clean room answer 305), INFERRED on the other clients. The rules hold for the spells of this model.

- [ ] A use of an active spell cancels it, with no cast event and no cooldown, if `SpellMisc.ActiveIconFileDataID` is not 0: the forms, Stealth, Prowl, the paladin auras and the seals of Mists. The seals of Wrath, Era, Anniversary and Forever have no active icon, so they are cast again.
- [ ] The test reads the spell ID of the player's auras, not their caster. INFERRED: a spell without a visible buff is active when its button is.
- [ ] A stance of a warrior or monk has an active icon, but the client refuses the cancel (`SpellShapeshiftForm.Flags` 0x2; on Retail and PTR bit 31 of `SpellMisc.Attributes_0`). A second use does nothing.
- [ ] These entries cancel: `CastShapeshiftForm`, `UseAction` and the action buttons, `CastSpellByName` and `/cast`. `CastSpellByName("!Name")` always casts.
- [ ] The same test dismounts for the spell of the active mount (VERIFIED on Mists and Retail, clean room answer 305; INFERRED elsewhere).
- [ ] `CastSpellByID` always casts on Mists (INFERRED: Wrath, Era and Anniversary too). On Retail a true third argument cancels (INFERRED: PTR and Forever too, and before the test of the book, which has no mount).
- [ ] INFERRED, not in the answer: a click in the spell book (`CastSpell(slot, book)`, `C_SpellBook.CastSpellBookItem`) cancels, and a click binding casts.
- [ ] `CancelShapeshiftForm()`, the function of `/cancelform`, leaves the active form. It keeps paladin auras, seals and stances. On Retail and PTR it also keeps Stealth, whose aura has another type.

### Buff of a form

- [ ] The active form and its buff always agree. One function sets and removes both. An active form has its aura, VERIFIED on Mists and Retail.
- [ ] INFERRED: a spell with the flag 0x10000000 of `SpellMisc.Attributes_1` shows no buff: the Classic warrior stances, and the seals and monk stances of Mists. Such a form stays active when buffs change.
- [ ] A canceled, removed or expired buff ends its form. A buff of a listed form that a host adds starts the form.
- [ ] A cast of a lower rank shows its buff, removes the buff of another form and leaves the stance bar without an active button (INFERRED). If the spell has a form, the player is in that form: power, bonus bar and stealth follow it, and `GetShapeshiftForm()` and `[form]` give the length of the list plus 1 (VERIFIED on Mists and Retail). A lower rank of an aura gives 0.
- [ ] INFERRED: the next change of the list moves such a lower rank to the listed rank.
- [ ] `UNIT_AURA` follows the events of the form (INFERRED order).
- [ ] A spell of the spellbook with a mask in `SpellShapeshift.ShapeshiftMask` needs one of these forms, for example Overpower needs Battle Stance on the Classic clients. A passive spell (INFERRED) and a spell with the flag 0x40000 of `Attributes_13` (VERIFIED on Retail, PTR, Forever and Mists, clean room answer 496) have no check of the form. The flag 0x80000 of `SpellMisc.Attributes_2` frees a spell only without a form or in a form that counts as none (VERIFIED on the same clients); these forms have the flag 1 of `SpellShapeshiftForm.Flags` (VERIFIED there, answer 500), for example the stances, Stealth and Shadowform. Prowl needs Cat Form on Wrath, Era, Anniversary and Forever. Without the form the cast fails with `UI_ERROR_MESSAGE` "Must be in Cat Form" (`SPELL_FAILED_ONLY_SHAPESHIFT`), then `UNIT_SPELLCAST_FAILED` (VERIFIED on Mists and Retail, clean room answers 305 and 306), with no buff and no cooldown. Mists, Retail and PTR have no mask for Prowl (VERIFIED in the DB2 tables). INFERRED from the text of the spell: one cast of Prowl enters Cat Form and Prowl there.
- [ ] A spell does not fit the forms of its `SpellShapeshift.ShapeshiftExclude`. This comes first, also for a form that counts as none. A spell with the flag 0x10000 of `Attributes_0` also fits no real shape except a form that it needs (VERIFIED on Retail, PTR, Forever and Mists, answer 500), for example Rejuvenation in Cat Form on the clients other than Retail and PTR. If the CVar `autoUnshift` is on and the form can be cancelled, the cast cancels the form and goes on (VERIFIED on the same clients, answers 496 and 500). The range, the cooldown, the power and the movement come first: a cast that they refuse keeps the form. While the form is on, `C_Spell.IsSpellUsable` gives `true, false`, or `false, true` if only the power is missing. A spell without its needed form stays unusable. INFERRED on Wrath, Era and Anniversary. Otherwise `UI_ERROR_MESSAGE` `SPELL_FAILED_NOT_SHAPESHIFT` and `UNIT_SPELLCAST_FAILED`, and the spell is not usable (`false, false`).
- [ ] The client never enters a needed form by itself (VERIFIED on the same clients), and `IsSpellUsable` is false, false without it. An aura with the effect 275 frees a spell from the whole check (VERIFIED).
- [ ] The random default buffs have no paladin aura, because an aura makes its form active.

### Bonus bar

- [ ] One function sets the bonus bar from the active form. With the offset `SpellShapeshiftForm.BonusActionBar`: `HasBonusActionBar` is true, `GetBonusBarIndex` is 6 + offset, `GetBonusBarOffset` is the offset. Without a form, with offset 0 or for a form with preset spells: false, 0 and 0. VERIFIED on Mists and Retail, INFERRED on the other clients.
- [ ] A form change sends, in this order: `UNIT_DISPLAYPOWER` if the power type changed, `UPDATE_SHAPESHIFT_FORM` with the new offset already stored, and at the next frame `UPDATE_BONUS_ACTIONBAR` once if the bonus bar changed. VERIFIED for one unit update. INFERRED: with network delay a real cast often shows `UPDATE_BONUS_ACTIONBAR` first; the simulator has no such delay.
- [ ] A class change sends `UNIT_DISPLAYPOWER` once at most: on Retail, PTR and Forever always, on the other clients only with a new form and power type (INFERRED host notifications).
- [ ] A change of the page alone sends no `ACTIONBAR_SLOT_CHANGED`.
- [ ] The login sends `UPDATE_BONUS_ACTIONBAR` only for a changed bonus bar.
- [ ] `C_ActionBar.GetBonusBarIndexForSlot(slot)`: 7 to 11 for the slots 73 to 132, one nil for all others, for every class and form. VERIFIED on Retail, INFERRED on PTR and Forever. Mists does not have the function (VERIFIED), Era and Anniversary neither (INFERRED). The shared `ActionButtonUtil.lua` calls it there only for the search of the spell book, which no frame of these clients uses.

## Known gaps

- An aura of type 446 (Skyriding, page 11) is read before the form natively. The simulator has no such aura.
- Shadow Dance of Retail (185422, page 7) is not in the Retail list.
- UNKNOWN: which stance a new warrior or monk has natively.
- `ACTIONBAR_SLOT_CHANGED` for the slots with the spell of a new aura, before `UPDATE_SHAPESHIFT_FORM` (VERIFIED natively), is not sent.
- Not simulated from clean room answer 305: the refusal of a cancel by addon code; the 3 seconds of local prediction; the short guard against repeated cancels; the spell list for the third argument of `CastSpellByID` on Retail (UNKNOWN content).
- The cancel by a second use covers only the spells of this model and the active mount. Natively it covers every spell with an active icon.
- An attack, damage or the cast of another spell does not end stealth. The simulator has no combat model for it.
- Vanish and Shadowmeld are not stealth. The forms have no duration.

## Tests

- `tests/shapeshift_forms.rs`
- `tests/form_buffs.rs`
- `tests/form_bar_page.rs`
- `tests/form_page_seed.rs`
- `tests/server_snapshot_import.rs`: `an_import_without_a_stance_page_shows_page_1`, `an_imported_form_is_on_the_stance_bar_until_the_next_import`
- `tests/blizzard_ui/blizzard_actionbarcontroller/behavior_form_page.rs`: the stock main bar
- `tests/c_shapeshift_globals.rs`
- `tests/tooltip_basic.rs`: `test_set_shapeshift_populates_spell_tooltip`
- `tests/forever_audit6_consumers.rs`: `stance_hover_follows_the_active_class`
