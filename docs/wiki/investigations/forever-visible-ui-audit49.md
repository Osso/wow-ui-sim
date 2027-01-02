# Forever audit 49: saved layout, bank slots, and mirror timers

The selected Camelot and Mainline widgets already support these updates. The simulator omitted the work at the layout, inventory notification, or timer-state boundary.

## Edit Mode

**VERIFIED (R88h246 stock control):** `Blizzard_EditMode/Shared/EditModeDialogs.lua:434–462` sends unsaved Exit through the manager's hide path. The original manager calls `RevertAllChanges` before its exit callback and event. The simulator exit workaround now calls the same restore. The existing Save and Exit path commits the layout before it hides the manager.

## Bank cooldowns

**VERIFIED (pinned Forever UI):** `Blizzard_UIPanels_Game/Blizzard_UIPanels_Game.toc:137–142` selects the Camelot bank frame and Mainline bank templates. The selected panel listens for `BAG_UPDATE`, not `BAG_UPDATE_COOLDOWN`. Each bank button reads its own slot's cooldown tuple.

**INFERRED refresh:** `A_Admin.SetItemCooldown` sends one `BAG_UPDATE` per affected Forever bank bag after updating the simulator-owned cooldown. In player-bags mode an occupied carried bag can also trigger the stock refresh. Native event order and shared cooldowns between two native copies of an item remain **UNKNOWN**.

**VERIFIED (R88h246 stock control):** Camelot chooses Character bank page 1 for either Banker interaction, even when only Account can be viewed. The non-Camelot `TabSystem` path is different. No simulator selection change is required.

## Mirror timers

**VERIFIED (R88h246):** Forever selects `Blizzard_MirrorTimer/Mainline/MirrorTimer.lua` and `.xml`. The original container consumes the START payload, then polls `GetMirrorTimerProgress` in milliseconds. START and STOP notify before mutation; the PAUSE caller does not update the progress record. Signed scale and wrapping arithmetic are part of the progress calculation; zero does not stop the timer.

The host saves the current simulator clock after each supplied START for Breath or Exhaustion. STOP removes the matching active record after it notifies listeners. **INFERRED:** The Lua getter returns numeric zero for an inactive recognized name, based on the native record staging and normal numeric publisher. The host does not choose a timer caption or model terrain transitions.

## Carryover: links and quest currency

**VERIFIED (R88h244 and 70707 formatter):** Camelot's `[Family]` mount journal is Mainline, not Classic. Its row and drag button pass a spell ID to `GetMountLink`. Forever now shares the mount formatter for supplied display and customization selections. No Forever default display IDs are claimed or seeded. The Classic companion route instead inserts `nonbattlepet:` links with the base English caption from the retained 70707 rows for the verified species.

**VERIFIED (70707 offer getter):** The offer currency branch exposes four fixed slots and the original mixed choice index. For records with `Currency_100_Scaler`, it truncates raw base, bonus, and their already-computed total separately. The fixed-list `C_QuestInfoSystem` consumer and `C_QuestLog` indexed getter remain separate contracts.

## Sources

- R88h246, R88h244, R88h239 and the Forever 70707 quest offer currency handoff.
- [Timer contract](../../specs/mirror-timer-events.md) and [host event input](../../admin-api/events.md#a_adminfireeventevent-).
- [Forever currency rows](../../../data/blizzard/db2/wowforever-1.60.1.71619/CurrencyTypes.csv) and [companion captions](../../../data/blizzard/db2/wowforever-1.60.1.71619/CompanionSpeciesNames.tsv).

## See Also

- [[consumer-selection-and-red-proof]] — distinguish the selected consumer from files that only ship in the cache.
