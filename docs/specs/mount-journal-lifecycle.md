# Mount journal lifecycle

The mount journal and player movement state describe the same summon/dismiss transition.

## What it must do

- [ ] Summoning a collected usable mount updates `IsMounted` and the active mount tuple; dismissing clears both. The original button displays Mount or Dismount.
- [ ] `SetIsFavorite` changes the favorite projection of the same mount ID and refreshes the original star. Clearing reverses the projection.
- [ ] VERIFIED on Retail and Mists (clean room answer 307, A), INFERRED on PTR and Forever: `C_MountJournal.SummonByID(mountID)` with an unknown ID gives the error `ERR_MOUNT_NO_MOUNTS`. An active mount ends first. If it was the same mount, the call stops. Else the journal check runs, and then the spell of the mount goes to the common cast with its cast time.
- [ ] The first failure of the journal check gives its text as a game error and no cast event: `MOUNT_JOURNAL_NOT_COLLECTED`, then `MOUNT_JOURNAL_CANT_USE`, then `SPELL_FAILED_AFFECTING_COMBAT` (order VERIFIED, answer 307, B). A refused second mount leaves the player on foot. INFERRED: the error has the number of the spell errors.
- [ ] `SummonByID(0)` is a random favorite (answer 307, A): an active mount ends and nothing else happens. Else combat gives `SPELL_FAILED_AFFECTING_COMBAT`. Else one of the favorites that pass the journal check is summoned as above. Without one: `ERR_MOUNT_NO_FAVORITES`, or `ERR_MOUNT_NO_MOUNTS` for an empty journal. The client prefers a type of mount (flying, ground, water); the rule is UNKNOWN, so the choice here is even.
- [ ] `UseAction` with a mount action is the function of `SummonByID` on Retail (VERIFIED, answer 307, C), and on PTR and Forever (INFERRED). The ID 268435455 is the random favorite there. Mists has the spell of the mount in the slot (VERIFIED, answer 315, B): the active mount ends without a cast, another mount is cast without the journal check and without a dismount before it.
- [ ] `C_MountJournal.Pickup(index)` takes the index in the displayed list. A bad index and a mount that is not collected do nothing. An addon cannot call it in combat. VERIFIED on Retail and Mists (clean room answer 315, A and B), INFERRED on PTR and Forever, which follow Retail.
  - Retail: the cursor gets the mount, never its spell. `GetCursorInfo` gives `"mount"`, the mount ID and the index in the list that the journal shows now, or 0. `GetActionInfo` gives `"summonmount"` and the mount ID.
  - Mists: the cursor gets the spell of the mount, which is a [companion](companion-functions.md) there and in the action.
- [ ] `Pickup(0)` is the random favorite, without a check for a favorite. Retail: a mount with the ID 268435455, the index 0 and the icon of spell 150544; its action summons as `SummonByID(0)`. Mists: the cursor only becomes empty.
- [ ] `CallCompanion` and `DismissCompanion` do not use the journal check: see [companion functions](companion-functions.md).
- [ ] The end of a mount cast stores the mount, puts the aura of its spell on the player and sends `COMPANION_UPDATE "MOUNT"`, then `PLAYER_MOUNT_DISPLAY_CHANGED`. A dismount takes the aura and sends the same two. VERIFIED on Retail and Mists (clean room answer 307): both are direct, and the second comes only for a changed value, after the store. They come after the two events of the end of the cast: `STOP`, `SUCCEEDED` on Retail, PTR and Forever, and `SUCCEEDED`, `STOP` on Mists ([cast times](spell-cast-times.md)). That the mount events come after both, and their order, is a **choice of the simulator**, not a proved fact.
- [ ] `UNIT_AURA` for the mount comes at the next frame (VERIFIED: the client sends it from the frame update). INFERRED: as a full update.
- [ ] A mount ends with its aura, also when the host or `CancelUnitBuff` removes the aura.
- [ ] The client itself does not end a mount for death or for a form, and it looks for combat only before the cast (VERIFIED, answer 540, 3). INFERRED, the part of the server: the death of the player and the form of a druid end the mount; combat that starts during the cast does not stop it.
- [ ] The host input `A_Admin.SetMounted` and the Mounted box of the GUI keep `IsMounted`, the active mount and its aura consistent: `false` is a dismount. `true` with an active mount changes nothing. `true` without one is a host override: `IsMounted` is true, no mount of the journal is active and there is no aura. `PLAYER_MOUNT_DISPLAY_CHANGED` comes when `IsMounted` changes, in both directions.
- [ ] A mount or dismount does not send `MOUNT_JOURNAL_USABILITY_CHANGED` (answer 307: no send found in that path).
- [ ] INFERRED: a model-scene refresh follows a changed mount, and a journal search refresh a changed favorite.

- [ ] **VERIFIED (Retail 70688 native collector):** Variant reads preserve provider order and duplicate IDs, skip zero source rows, and return an empty collection with no provider. `MountJournalDocumentation.lua:53–65` declares the Lua array. The original Retail Trading Post consumes it at `Blizzard_PerksProgram.lua:508–530`; unknown-ID provider behavior remains **UNKNOWN**.

## Implementation inventory

- `src/lua_api/globals/font_strings_collection/mount_journal.rs` — journal projections and mutations.
- `src/c_api/mount_summon.rs` — the summon, the aura and the dismount.
- `crates/sim-housing/src/c_api/mount_pickup.rs` — the pickup from the journal.
- `src/lua_api/globals/real/player_actions.rs` — legacy dismount.

## Evidence

VERIFIED: Retail Collections Mainline `Blizzard_MountCollection.lua:298–305,329,396–400,414–426,799–807,868–889` reads the favorite and active projections and refreshes the displayed mount on the model-scene event.

## Tests asserting this spec

- `tests/startup_collection_regressions.rs`
- `tests/mount_summon.rs`
- `tests/known_and_book_spells.rs`
- `tests/shapeshift_forms.rs`: the form of a druid
- `tests/ui_fix_64.rs`, `tests/ui_fix_65.rs`
- `tests/wrath_character_pane.rs`

## Known gaps

- Checks of the client without state here: mercenary, "not known by this character" and faction, player condition, mount type data, indoors, mount type / area / riding skill, and the area check of Mists. A collected mount counts as known.
- `SummonByID(0)`: no test for outdoors (`IsOutdoors` is always true here) and no aura that permits a mount in combat.
- The common cast has no `MOVING` check, for no spell. The journal check has none in the client either.

## Out of scope

3D mount preview rendering and server spell acknowledgments.
