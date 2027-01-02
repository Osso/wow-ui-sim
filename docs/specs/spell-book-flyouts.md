# Flyouts in the spell book

Retail, PTR and Forever show some groups of spells as one item with a popup, for example Call Pet, Teleport, Blessings and Stances. The rows come from `SpellFlyout` and `SpellFlyoutItem` of the client (`data/blizzard/spellbook/flyouts-<client>.tsv`, made by `tools/gen_spell_flyouts.py`; PTR uses those of Retail). The rules are VERIFIED on Retail and Forever by clean room answer 712, and INFERRED on PTR, unless a line says more.

## The item

- [ ] A flyout has an item if the player knows one or more of its members and his class and race fit.
- [ ] The item is in the tab of the first known member. It sorts as an active spell with its own name.
- [ ] `C_SpellBook.GetSpellBookItemInfo` gives `itemType` `Flyout`, the flyout ID as `actionID`, no `spellID`, and the name and icon of the flyout.
- [ ] The queries of a slot that want a spell have no result for a flyout.
- [ ] `C_SpellBook.PickupSpellBookItem` puts the flyout on the cursor, and an action slot takes it.

## The members

- [ ] Retail hides the item of each known member. Forever shows it, and `IsSpellBookItemLooseFlyoutMember` is true for it: the stock book hides either these items or the flyouts, by the setting `spellBookHideFlyouts`. INFERRED: PTR does the same as Forever, because its stock book has this filter too.
- [ ] A member that the player learns later has its usual `FutureSpell` item.
- [ ] `IsSpellInSpellBook` is true for a known member, also if its item is hidden.
- [ ] `FindSpellBookSlotForSpell` gives the first item in slot order that the options permit: a flyout of the spell counts, unless `includeFlyouts` is false. Future items and those of other specializations need their options. The flyout is also found for a member that the player does not know yet.
- [ ] `FindFlyoutSlotBySpellID` gives the book slot of the flyout, or 0.

## Flyout queries

- [ ] `GetFlyoutInfo` and `GetFlyoutSlotInfo` answer from the rows of the client. A slot is known if the player knows the spell and the flyout is for his class and race. A flyout is known if one of its slots is.
- [ ] `GetNumFlyouts` counts all rows, also those of other classes (INFERRED).
- [ ] `A_Admin.SetSpellFlyouts` replaces the list, and its rows win over those of the client with the same ID. They do not add items to the book.

## Known gaps

- A hidden item of Retail has no slot, so `includeHidden` has no effect.
- The client can also show a flyout of another specialization. The simulator does not.
- The spells 343127 Teleport and 343140 Portal of the Retail mage stay normal items. Their rows have no attribute that removes them; whether the client shows them is UNKNOWN.
- A Retail mage knows only the city teleports of the class table for his race, so the popup has few entries.

## Code

- `crates/sim-base/src/lua_api/globals/spellbook_data/flyouts.rs`: rows and the rules of the book.
- `crates/sim-combat/src/c_api/flyout_info.rs`, `c_flyout.rs`: queries.
- Tests: `tests/spell_book_flyouts.rs`.
