# Forever collection search, pickup and actions (70707)

## Contract

- The original Mount Journal search field must update the displayed mount list on `MOUNT_JOURNAL_SEARCH_UPDATED` when the result set changes.
- Toy Box search must update the count and displayed item IDs from one shared case-insensitive filter. The original search callback updates pages and buttons after setting the term.
- Pickup of a collected displayed mount, owned toy, or owned battle pet must put its identity on the cursor. The original action-button receive-drag handler must place that identity in the target slot, update its presence and icon, and clear the cursor. Pickup and clearing of the slot must also preserve correct slot membership. A toy binding does not represent a bag-owned item.
- Pet favorite and unfavorite must change the owned pet's favorite flag, list update, and context menu.
- `C_Reputation.ToggleFactionAtWar` must toggle the currently displayed eligible row selected by sort index, leave other rows unchanged, and notify `UPDATE_FACTION`.

## Evidence and limits

**VERIFIED** (Forever pin 70707): `Blizzard_Collections.toc:25–29,34–35` selects `Mainline/Blizzard_MountCollection.lua:134,342–351,905–908`, `Mainline/Blizzard_MountCollection.xml:148–179`, `Mainline/Blizzard_ToyBox.lua:306–308,465–475`, and `Classic/Blizzard_PetCollection.lua:375–388,453–463`. `MountJournalDocumentation.lua:522,644` declares pickup and search update; `ToyBoxInfoDocumentation.lua:89` declares the toy-update event. The legacy `C_ToyBox.SetFilterString`, `PickupToyBoxItem`, `C_PetJournal.PickupPet`, `SetFavorite`, and `PetIsFavorite` calls are evidenced by these original consumers rather than generated declarations. `PetJournalInfoDocumentation.lua:228` declares `HasFavoritePets`. `Blizzard_UIPanels_Game.toc:69–70` selects `Camelot/ReputationFrame.lua:866–874`; `ReputationInfoDocumentation.lua:299` declares ToggleFactionAtWar.

**VERIFIED** (simulator diagnostic at `7bf53deeb7`): queued mount notifications do not reach the list during the original search callback and manual clock tick (provider stays 10 for API counts 1 and 0). **INFERRED**: Forever dispatches the notification synchronously; Retail retains its existing queue behavior.

**INFERRED**: an ordinary mount produces a spell action. A mount with supplied dragonriding eligibility retains its mount ID as a `summonmount` action so the original tutorial can match it (`Blizzard_Tutorials_RPE.lua:484–490`). Native placement rules are UNKNOWN. Toy placement produces an item action using the existing item-ID cursor representation, and pet placement produces a `summonpet` action with its owned GUID (`Blizzard_ActionBar/Shared/ActionButton.lua:1062–1066` checks that action kind). Exact native cursor tuples, event timing, persistence beyond the session, action activation and occupied-slot swap behavior are not established. This contract concerns placement and visible state, not native execution or storage parity.
