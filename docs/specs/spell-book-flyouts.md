# Flyouts in the spell book

Retail and PTR show some groups of spells as one item with a popup: Call Pet, Teleport, Portal, Summon Demon, Poisons. The rows come from `SpellFlyout` and `SpellFlyoutItem` of the client ([data](../../data/spellbook/flyouts-retail.tsv), made by `tools/gen_spell_flyouts.py`). The books of the other clients have no flyouts.

## The item

- [ ] Each flyout of the class and race with one or more known members is one item. It is in the tab of its members and sorts by its name (INFERRED).
- [ ] The known members have no item of their own. A member that the player learns later keeps its `FutureSpell` item until then (INFERRED).
- [ ] `C_SpellBook.GetSpellBookItemInfo` gives `itemType` `Flyout`, the flyout ID as `actionID`, no `spellID`, and the name and icon of the flyout.
- [ ] The queries of a slot that want a spell have no result for a flyout (clean room answers 272 and 328).
- [ ] `C_SpellBook.PickupSpellBookItem` puts the flyout on the cursor, and an action slot takes it.

## The members

- [ ] `IsSpellInSpellBook` is false for a known spell that is only in a flyout (answer 300). `IsSpellKnown` is true.
- [ ] `CastSpellByID` casts a known member, as the stock popup does (INFERRED).
- [ ] `FindSpellBookSlotForSpell` gives the slot of the flyout, and nothing if `includeFlyouts` is false. `FindFlyoutSlotBySpellID` gives the same slot, or 0.

## Flyout queries

- [ ] `GetFlyoutInfo` and `GetFlyoutSlotInfo` answer from the rows of the client. A slot is known if the player knows the spell and the flyout is for his class and race. A flyout is known if one of its slots is.
- [ ] `GetNumFlyouts` counts all rows, also those of other classes (INFERRED).
- [ ] `A_Admin.SetSpellFlyouts` replaces the list, and its rows win over those of the client with the same ID. They do not add items to the book.

## Known gaps

- The rule for the items is not checked against the native client. It is in one function, `flyouts::gather`.
- `IsSpellBookItemLooseFlyoutMember` knows only what the host supplies.
- A mage knows only the city teleports of the class table for his race, so the popup has few entries.
- Forever has these tables too, but the simulator does not read them.

## Code

- `crates/sim-base/src/lua_api/globals/spellbook_data/flyouts.rs`: rows and book items.
- `crates/sim-combat/src/c_api/c_flyout.rs`: queries.
- Tests: `tests/spell_book_flyouts.rs`.
