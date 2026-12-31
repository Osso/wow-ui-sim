# World map action spell

The world map has a button for a spell that acts on a world quest. The spell waits for a click on a quest, then it is cast.

## What it must do

Evidence: clean-room answer 543 (Retail and Forever), `Blizzard_UIPanels_Game/Mainline/WorldMapActionButton.lua`, `Blizzard_SharedMapDataProviders/WorldQuestDataProvider.lua`.

- [ ] `GetWorldMapActionButtonSpellInfo()` gives the spell ID and, when the spell has one, the visual kit ID. Without a spell it gives no value, and the button stays hidden.
- [ ] `ClickWorldMapActionButton()` gives false without a spell. Otherwise the spell waits for a quest and the result is true.
- [ ] `IsQuestIDValidSpellTarget(questID)` is true while such a spell waits and the client has the data of the quest.
- [ ] `UseWorldMapActionButtonSpellOnQuest(questID)` casts the waiting spell and gives true. With another quest, or when no spell waits, it shows an error and gives false. It is protected.
- [ ] An argument that is no number gives the native usage error. The text of the test function says `IsQuestValidSpellTarget`.

## Host data

- `A_Admin.SetWorldMapActionSpell([spellID [, visualKitID]])` supplies the spell of the button.

## Not modeled

- The two quest flags with which the client refuses a quest.
- UNKNOWN: the change of the quest after the cast. The server makes it, so the quest stays as it is.

## Implementation inventory

- `src/lua_api/globals/real/quest_spell_target.rs`: the five functions and the host input.
- `src/lua_api/globals/combat_verbs/targeting_cursor.rs`: the waiting cast.

## Tests

`tests/target_spell_item_context.rs`.
