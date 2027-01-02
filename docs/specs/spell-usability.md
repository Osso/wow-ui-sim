# Spell and action usability

The queries `IsUsableSpell`, `C_Spell.IsSpellUsable`, `C_SpellBook.IsSpellBookItemUsable`, `IsUsableAction` and `C_ActionBar.IsUsableAction` return `(isUsable, insufficientPower)`. Evidence: clean room answers 181 and 186.

## What it must do

- [ ] Return `(false,false)` for a spell that is not eligible, `(true,false)` for an eligible spell with enough power and `(false,true)` for an eligible spell without enough power. Check power only after eligibility. Order: VERIFIED on Retail and Mists.
- [ ] Spell queries (`IsUsableSpell`, `C_Spell.IsSpellUsable`): no check that the player knows the spell. VERIFIED on Retail and Mists (clean room answer 299), INFERRED on the other clients. A spell is eligible if the [client spell table](client-spell-table.md) has it and no supplied reagent is short (Retail, PTR, Forever).
- [ ] Action slots and spell book items: a spell that the player does not know, without a known replacement, is `(false,false)`, before the power check. The membership gate of actions is VERIFIED on Retail and Mists, the result INFERRED. Known: learned, a pet spell, or, on Retail, PTR and Forever, in the class catalogue. Replacement: see [spell overrides](spell-overrides.md). The form, reagents and power are those of the replacing spell (VERIFIED for actions, answer 547; INFERRED for book items).
- [ ] Spell book: `C_SpellBook.IsSpellBookItemUsable` has no vendor caller. INFERRED: a catalogue spell above the level of the player (a future spell) is `(false,false)`, because the player cannot cast it from the book.
- [ ] Power: a current pool holds less than the lowest price of an applicable cost. A power type without a pool (Holy Power) is never short.
- [ ] Form: a spell that needs a [form](shapeshift-forms.md) is `(false,false)` while the player is in none of its forms (INFERRED). A change of the active form marks usability.
- [ ] Combo points: with game rule 112 a finisher needs [the unit that holds the points](forever-combo-points.md) as the target.
- [ ] Worn item: a spell that needs an item type (`SpellEquippedItems`, [`data/blizzard/spell_requirements/`](tooltip-spell-requirements.md)) is `(false,false)` while the player wears none of the types, for example Backstab without a dagger. The cast ends with the error `SPELL_FAILED_EQUIPPED_ITEM_CLASS` and `UNIT_SPELLCAST_FAILED` (INFERRED). A change of the worn items marks usability. Test: `a_spell_needs_a_worn_item_of_its_types`.
- [ ] The default Protection Paladin of Retail and Mists wears a shield, so his seeded bar is usable. A change of the class keeps the worn items: a hunter without a bow cannot use his shots.
- [ ] A running spell, category or global cooldown does not change the result. INFERRED on Retail and Mists; PTR and Forever follow Retail.
- [ ] Era, Anniversary and Wrath use the same rule. Native behaviour is UNKNOWN; INFERRED from vendor code: `ActionButton.lua` draws the result as icon color and the cooldown as a separate sweep, and the Wrath spell book grays an icon only for a disabled cooldown record.
- [ ] A [supplied classification](action-usability-supplied.md) replaces the rule.
- [ ] A passive or off-spec spell book item is `(false,false)`.

## Events

Evidence: clean room answer 186.

- [ ] A supplied power change of the player that stores a different value sends `UNIT_POWER_UPDATE` and then `UNIT_POWER_FREQUENT`. An equal value sends neither and starts no refresh. VERIFIED order on Retail and Mists; the `UNIT_POWER_UPDATE` condition of a host write is INFERRED. Essence recharge sends `UNIT_POWER_FREQUENT`, and `UNIT_POWER_UPDATE` before it when the pool becomes full. Combo points keep the events of their own rule on Mists, Era and Anniversary.
- [ ] A change marks usability. The next event processing of the simulator makes one refresh for all marks: it compares usable and noMana of each action slot (228; 408 on PTR and Forever, clean room answer 234) with the result of the previous refresh. No number of frames is promised; the native delay is UNKNOWN.
- [ ] If at least one slot changed: `ACTION_USABLE_CHANGED` with one array of `{slot, usable, noMana}` of the changed slots only, then `ACTIONBAR_UPDATE_USABLE` once.
- [ ] Each refresh then sends `SPELL_UPDATE_USABLE` once, also if no result changed.
- [ ] Marks besides power: action slot writes, deleted macros, known spells, learn levels, spell replacements, class, level and specialization, spell reagents and bag receipts (INFERRED).
- [ ] A slot without a previous result counts as `(false,false)`, so the first refresh reports each usable slot (INFERRED).
- [ ] Forever and PTR follow Retail, Era and Anniversary follow Mists (INFERRED). Wrath sends `ACTIONBAR_UPDATE_USABLE` only, the one of these events that its vendor UI registers (INFERRED).

## Seeded class spells and action bar

A spell that the user places on the bar without knowing it is unusable (INFERRED). The spell of a collected mount is usable on every client, also where a mount is not a known spell (INFERRED).

- [ ] The player has three lists (clean room answers 287, 300, 303: VERIFIED on Retail and Mists, INFERRED on PTR and Forever). The known set is stored state: the spells of the class and specialization, committed talents, learned spells, collected mounts, professions and imported bar spells. `C_SpellBook.IsSpellKnown`, spell slots and usability read it. Tests: `tests/known_and_book_spells.rs`.
- [ ] The name list is each known spell; Retail, PTR, Mists and Forever leave out recipes and the spells with `Attributes_4` value 0x8000, for example Dual Wield (674) and Parry (82242) on Retail (**VERIFIED** Retail and Forever, answer 701, and Mists, answer 275). A spell with only `Attributes_7` value 0x10000 is found (**VERIFIED**, same answers). `CastSpellByName`, macros and the name queries read it, on every client.
- [ ] The book list is each known spell with a book item: no mount, recipe or imported bar spell, no spell with `Attributes_4` value 0x8000 or `Attributes_7` value 0x10000 (**VERIFIED** Retail and Forever, answer 701), and no spell that another known spell has as its override now. `C_SpellBook.IsSpellInSpellBook` reads it; with its default argument it also finds the current override of a book spell. `CastSpellByID` casts a spell of this list, with overrides, or of the pet, or a spell of the current scenario step (**VERIFIED** on Retail and Mists, answer 303; INFERRED on PTR and Forever), and else does nothing.
- [ ] The end of a cast of a mount spell mounts the player, see [mount journal lifecycle](mount-journal-lifecycle.md). `CastSpellByName`, a macro line and `UseAction` with the active mount dismount the player without a cast (clean room answer 305: VERIFIED on Retail and Mists, INFERRED elsewhere and for the mount action of a slot). `!Name` and `CastSpellByID` do not make this test. Tests: `tests/known_and_book_spells.rs`.
- [ ] Era, Anniversary and Wrath have the same known set. `CastSpellByID` has no list check there, and a name also finds a recipe; natively this was not examined.
- [ ] The global `IsSpellKnown` is native only on Wrath. On the other clients the stock `Blizzard_DeprecatedSpellBook` defines it, together with `IsSpellKnownOrOverridesKnown` and `IsPlayerSpell`.
- [ ] Change of class, race, level or specialization: the known spells and the seeded bar follow the class data of the client. A bar that the user changed stays.
- [ ] Each spell on the seeded bar is known. Retail and PTR: the active spells of the class group of the book, then those of the specialization group, both with the chosen talents, until the page is full.
- [ ] The seeded bar also fills the pages of the forms, slots 73-120. This is a scenario choice (INFERRED): natively the server supplies the slots. Mists and Retail: the first twelve known active spells with the page in their [page mask](spell-auto-place.md). Wrath, Era, Anniversary, Forever, PTR: a copy of page 1 on page 6 + the bonus bar offset of each known [form](shapeshift-forms.md). Mists uses only the pages of known forms too. The authored Forever paladin bar has no form pages.
- [ ] Retail, PTR: the book of a Paladin has the line of the active specialization as his; the two other lines are off-spec and not known. Test: `a_paladin_casts_the_spells_of_the_active_specialization_only`.
- [ ] Retail, PTR: a committed node with a selected entry gives only the spell of that entry. Without a selection, its ranks go to its entries in their order, each up to its highest rank, and each entry with a rank gives its spell (INFERRED). Tests: `the_ranks_of_a_node_give_the_spells_of_its_entries_in_order`, `a_choice_gives_only_the_spell_of_the_selected_entry`.
- [ ] Forever: the same rule for the talents of its class tree (INFERRED); its book does not list such a spell. Test: `original_apply_commits_two_distinct_talent_purchases`.
- [ ] Retail, PTR: the spell of a committed rank of the active class talents is known, in the class and specialization of its node; a staged rank gives nothing before the commit (INFERRED). Known gaps: the talent model has no ranks that the client grants without a purchase; `A_Admin.LearnSpell` gives such a spell. Mists: see [Mists talents](mists-talents.md). The spell counts as a book item, although the fixed catalogue has no row for it (INFERRED). A loaded or deleted loadout can change the known spells; the next refresh announces it. Tests: `a_paladin_casts_the_spell_of_a_committed_talent`, `a_committed_talent_is_known_has_a_name_and_is_in_the_book`, `a_loadout_change_that_takes_a_spell_is_announced_at_the_next_refresh`.
- [ ] The spells of an imported action bar are known until the next import or `A_Admin.UnlearnSpell`, also after a change of class or level: a slot with a spell of the old class still casts it. The spell book does not list them. Tests: `server_snapshot_teaches_the_spells_of_its_slots`, `an_imported_slot_still_casts_after_a_level_and_a_class_reapply`.
- [ ] Retail, PTR, Mists, Forever: the spell of each collected mount is known (INFERRED) and in no book. Test: `the_spell_of_a_mount_is_known_while_the_mount_is_collected`.
- [ ] The spells of the seeded professions (2018, 2575, 2576, 2657) are known until the player abandons the profession. A profession rank is known by its exact ID. Test: `the_spells_of_a_profession_are_known_until_it_is_abandoned`.
- [ ] A change of class, race, level or specialization sends `ACTIONBAR_SLOT_CHANGED` once for each slot whose content changed, and for no other slot. The host verbs and the class and race dropdowns use this one path.
- [ ] Classic and Forever: known spells are the class spells of the class, race and level in `data/blizzard/spellbook/<client>.tsv`, not a Retail catalogue. Wrath, Era, Mists and Forever have one table each; Anniversary reads the Era table. Mists also follows the specialization. `tools/gen_classic_spellbook.py` makes the tables from the DB2 tables of the client's UI file build (Wrath 3.4.3.53788, Era 1.15.9.70003, Mists 5.5.4.70268, Forever 1.60.1.70707). Era and Mists name their build in `CLIENT_BUILD` (`src/client_profile.rs`). Its header lists the INFERRED rules. The Mists class line gives the automatic spells and a trainer spell that replaces one of them; that is only Swift Flight Form (40120). Other Mists trainer spells, such as the Shattrath teleports and the Polymorph variants, are missing.
- [ ] Wrath, Mists, Era, Anniversary, Forever: `C_SpellBook` and `C_SpecializationInfo.GetSpellsDisplay` read the class table of the active class. The book has General, the class or specialization tabs, and the professions. `GetSpellsDisplay` gives the rows of one specialization without the class spells. Only Retail and PTR use the Retail paladin catalogue. INFERRED: tabs and spells are in name order; the spells of a Mists tab have their own rule.
- [x] Mists, tabs: General, the active specialization, the other specializations in class order, the professions. The tab of the active specialization also has the class spells and the learned talents; without a specialization the same tab has the name of the class. A specialization without spells has no tab. VERIFIED code (clean room answer 640). INFERRED: the other specializations follow the class tab too. Tests: `the_active_specialization_takes_the_place_of_the_class_tab`, `get_spell_book_skill_line_info_returns_class_and_spec_data`.
- [ ] Mists: `GetSpecsForSpell` gives the name of each specialization of the class whose rows have the spell, and no value for a class spell (INFERRED).
- [ ] Mists, order in a tab: `SPELL` before `FUTURESPELL`; a spell above the player level after the others, by level; active before passive; name byte by byte; rank; subtext. VERIFIED code (answer 274). INFERRED: the level key also in the tabs of the other specializations. Not modeled: the player flag that turns the level key off. A level change sorts the book again.
- [ ] Mists: a spell with `Attributes[0]` 0x80 or 0x20, `Attributes[4]` 0x8000 or `Attributes[7]` 0x10000 is in no tab, also when the player has it (VERIFIED code, answer 274; INFERRED for the data build). These are Dodge, Block, Attack 88163 and Demonic Fury 109145, the `H` rows of the table. They stay known, and their records stay. `C_SpellBook.IsSpellKnown` is true and `FindSpellBookSlotBySpellID` is nil for them (VERIFIED code, answer 275).
- [ ] Mists: a hidden spell is not on the seeded bar. Natively the server supplies the bar of a character, and the client never places a hidden spell by itself (VERIFIED code, answer 275). UNKNOWN: which spells the server sends for a new warrior.
- [ ] Mists: a query by name finds a known spell of the player's book, then of the pet book, and nothing else: no hidden spell, no `FUTURESPELL`, no spell of another class or specialization. Another known spell with the same name is found. An ID is never blocked. VERIFIED code (answer 275) for `GetSpellInfo`, `IsUsableSpell`, `CastSpellByName` and the macro check; and (answer 276 E, Mists 5.5.4 build 70631) for `DoesSpellExist`, `GetSpellTexture`, `IsPassiveSpell` (`Mists/Blizzard_TalentUI.lua:672` calls it with a name) and `IsSpellInRange`. For the data build 70268 all of this is INFERRED. A name that finds nothing gives: `DoesSpellExist` `false` (INFERRED), `GetSpellTexture` `nil, nil` (INFERRED), `IsPassiveSpell` `false` (VERIFIED), `IsSpellInRange` no value (VERIFIED). `IsSpellInRange` by name also needs a book slot (VERIFIED). An empty book slot also gives `nil, nil` from `GetSpellTexture(slot, book)`; the native values are UNKNOWN. Not modeled: a spell with only `Attributes[7]` 0x10000 has no slot but has a name; the table lists no such spell, and an `H` row removes both.
- [ ] Retail: `C_Spell.GetSpellInfo(name)` finds a known spell only, with the lookup of the macros, and then applies the override. An ID or a link does not use the names. VERIFIED code (answer 248 section 4). The other Retail queries by name, and all of them on PTR, read all spell records; which lookup they use natively is UNKNOWN.
- Known gap, Retail: the native lookup skips a spell with `Attributes[4]` 0x8000 and has no entry for `Attributes[0]` 0x80 or 0x20 or `Attributes[14]` 0x180000 (VERIFIED code, answers 243 and 275). The Retail catalogue does not mark these spells.
- [ ] Mists: the legacy spell book globals and the spell tabs read the same book, with the other specializations as off spec.
- [ ] Wrath, Era, Anniversary spell tabs: General is always there, a class skill line has a tab only with at least one known spell, and the offsets have no gap. INFERRED. OPEN: does the native client count a class line without a known spell? A first learned spell adds its tab, and the learned event names the tab index after that change.
- [ ] Era, Anniversary: the legacy slots follow those tabs. General also has the known profession spells, which `C_SpellBook` lists in lines of their own; `C_SpellBook` also lists class lines without a known spell (INFERRED). An index without a tab gives `nil, nil, 0, 0, false, 0, false, 0`. Wrath: the legacy slots keep their own order (name, rank) and add the other known spells (INFERRED).
- [ ] Mists, General and the tab of the active specialization or of the class: a spell above the player level that is not known is `FUTURESPELL` and is counted in its tab. `GetSpellBookItemInfo` returns `"FUTURESPELL", spellID`; `GetSpellAvailableLevel` returns the learn level. A known spell is `SPELL` and gives 0. VERIFIED (answer 193); natively an added skill requirement can raise the level, which the simulator does not model.
- [ ] Mists, off specialization tabs: every spell of the specialization, also above the player level, is `SPELL` and `GetSpellAvailableLevel` gives 0 (VERIFIED).
- [ ] Mists: a spell at or below the player level is known in this model, so no item gives the vendor text "See Trainer". An active specialization spell at or below the level that is not known has no item (INFERRED).
- [ ] Mists: `GetSpellLevelLearned(spellID)` looks up the spell only, without a book, known spell or level check; without a record it gives 0 (VERIFIED). A supplied learn level is the record when the host gives one.
- [ ] Retail, PTR, Forever: a spell of the class that the player does not know yet is a `FutureSpell` row with its learn level (`tests/future_spells.rs`):
  - Each spell of the class with a level that the player does not know, also at or below his level (on Retail and PTR the player of this model knows all of these), and several ranks together; Retail and PTR also a spell of the active specialization above his level (**VERIFIED**, answer 705). The stock book writes "Level N" above the player level, and else "See your trainer".
  - A spell has no future row when the player knows a later rank of it, over any number of ranks (**VERIFIED**, answer 705). No pair of Retail spells in this book is a case. The links are `SupercedesSpell` of the client table; many ranks of Forever have none.
  - Forever: the CVar `spellBookHideFutureSpells`, "1" by default, hides all these rows; Retail has no such CVar (**VERIFIED**, answer 705). Its change sends `SPELLS_CHANGED` (**INFERRED**).
  - The row exists also with `Attributes_7` value 0x10000; only `Attributes_4` value 0x8000 hides it (**VERIFIED**, answer 701).
  - It is not known, no name finds it, `IsSpellInSpellBook` is false (**VERIFIED**, answers 275, 279, 285), and a cast from the book does nothing.
  - `FindSpellBookSlotForSpell` finds it only with `includeFutureSpells` (`SpellBookDocumentation.lua`).
  - Order in each tab, known rows too (**VERIFIED**, answer 705; `the_book_has_the_order_of_the_client`): known before future; a spell above the player level after the other ones, by level; active before passive; name; on Forever the number of the rank; subtext. A profession tab keeps the order of its table, with the opener first. The starting action bar keeps the order of the class table.
  - A spell of another specialization is a normal row at each level (**VERIFIED** on Mists, answer 193; **INFERRED** here).
- [ ] `GetSpellBookItemLevelLearned` and `GetSpellLevelLearned` on Forever read the class table, whether the spell is known or not.
- [ ] Mists: a `FUTURESPELL` is not known, not on the seeded bar, not found by name (VERIFIED code, answer 275), and a cast by ID or slot is refused with `UNIT_SPELLCAST_FAILED` (INFERRED event).
- [ ] Mists: `C_SpellBook.GetSpellBookItemInfo` and `GetSpellBookItemType` agree with the legacy function. Natively Mists does not register `GetSpellBookItemInfo` (VERIFIED); the simulator still does.
- [ ] Wrath, Era, Anniversary, Retail, PTR, Forever: every spell book item is `SPELL` or `Spell`. UNKNOWN for Era and Anniversary.
- [ ] Mists: a spell that replaces another one removes it (`SkillLineAbility.SupercedesSpell`, `SpecializationSpells.OverridesSpellID`).
- [ ] Wrath, Mists, Era, Anniversary and Forever send `SPELLS_CHANGED` once on a supplied class, race or level change. INFERRED.
- [ ] The same clients, whose book follows `known_spells`: `A_Admin.LearnSpell` and `UnlearnSpell` send `SPELLS_CHANGED` when the set changes. Before it, a learned spell sends `LEARNED_SPELL_IN_SKILL_LINE(spellID, skillLineIndex, false)` (`SpellBookDocumentation.lua`), on Wrath `LEARNED_SPELL_IN_TAB(tab)` (`FrameXML/SpellBookFrame.lua:36,62`). A class trainer sends the same events. INFERRED: the order. No vendor file names an event for an unlearned spell.
- [ ] A learned spell, from a trainer or `A_Admin.LearnSpell`, moves no action and fills no empty slot. On Mists it removes the spells that it replaces and takes their action slots. A supplied class, race, level or specialization still builds a seeded bar anew, unless the user changed it. INFERRED.
- [ ] Every client: a specialization change, from the game or the host, changes the known spells and the seeded bar, and then sends `SPELLS_CHANGED`. INFERRED: the order, and that the action slot events and `SPELLS_CHANGED` come before the specialization events.
- [ ] A spell description conditional (`$?s`) reads the known spells of the active class on every client.
- [ ] Higher ranks of a talent spell are not learned without a trainer visit.
- [ ] Retail, PTR: a class other than paladin gets the active spells of its class tab. The paladin keeps the authored bar.
- [ ] Forever: the paladin bar is authored from spells of the class table that the player knows at the default level; a spell above the level is not on it. Another class gets its first learned active spells, one rank for each name.
- [ ] Forever: a trainer spell has `AcquireMethod` 0, a starting spell 2. A row with 3 is in the table only if the Era tables give it from a trainer and no other spell gives it (INFERRED: Tiger's Fury, Curse of Idiocy). The data has one specialization per class, so there are no off specialization tabs.

## Known gaps

- Retail, PTR, Forever: the book order does not model the spell attribute that turns the passive key off, nor the player flag that turns the level key off (answer 705).
- [ ] A mount whose record has the flag 0x100 gets a normal book item (VERIFIED, clean room answer 300). Retail and PTR have 14 of these spells (`action_macros/mount_spells.rs`), Forever has none.
- The spells of a scenario step are not in the known set. Recipes of the profession model (`A_Admin.LearnRecipe`) are not either; a recipe that `A_Admin.LearnSpell` gives is.
- Smelt Copper (2657) is a recipe with a row in the book catalogue, so it has a book item and `CastSpellByID` casts it.
- The override of a talent definition (`overrides_spell_id`) is not read, so a talent spell that replaces another one stays a book item of its own.
- Forever: the class table has no taunt and no active mitigation spell for the paladin; the bar has Righteous Fury and Hammer of the Righteous in their places. Spells of the class table do not replace each other: all learned ranks stay known.

No simulator state per spell exists for these native conditions, so they do not change the result:

- Combat, target, death, silence and loss of control.
- Reagents on Mists, Wrath, Era and Anniversary (no reagent input).
- Mists: a cooldown record with the disabled flag makes a spell unusable (VERIFIED). The simulator has no such flag.
- `IsUsableSpell` accepts a spell ID only, not a name or a book slot. `C_Spell.IsSpellUsable` does not accept a name.
- Pet spell costs use the pools of the player. Pet book items and the pet action bar do not use this rule.
- `UPDATE_SHAPESHIFT_USABLE` is not sent: the simulator computes no shapeshift usability.
- Health costs, aura-dependent costs and bag changes that do not report a receipt or a craft mark nothing.
- A class or form change of the primary power type sends no power event.
- The simulator does not clamp a supplied power value to its bounds.

## Implementation inventory

- `src/c_api/action_usability.rs` — the rule, the refresh and the usability events.
- `src/lua_api/globals/admin.rs` — the power events of the player.
- `crates/sim-combat/src/c_api/spell_affordability.rs` — the power check, shared with the cast refusal.
- `crates/sim-base/src/lua_api/state/class_kit.rs` — known spells and seeded bar of the class.
- `src/class_spellbook.rs`, `crates/sim-base/src/lua_api/globals/spellbook_data/class_book.rs` — the Classic class tables and their book.

## Tests asserting this spec

- `tests/spell_usable.rs`
- `tests/form_page_seed.rs`
- `tests/classic_spellbook_sources.rs` (Wrath, Mists, Era, Anniversary)
- `tests/talent_spec_probes.rs`, `tests/click_targeting.rs`
- `tests/spell_state_probes.rs`, `tests/c_spell_probes.rs`, `tests/spellbook_catalog_projections.rs`
