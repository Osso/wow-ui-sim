# Mount journal lifecycle

The mount journal and player movement state describe the same summon/dismiss transition.

## What it must do

- [ ] Summoning a collected usable mount updates `IsMounted` and the active mount tuple; dismissing clears both. The original button displays Mount or Dismount.
- [ ] `SetIsFavorite` changes the favorite projection of the same mount ID and refreshes the original star. Clearing reverses the projection.
- [ ] INFERRED: publish `PLAYER_MOUNT_DISPLAY_CHANGED`, `COMPANION_UPDATE` and a model-scene refresh when the mounted presentation changes; publish a journal search refresh after a favorite change. Native acknowledgment and notification order are unknown.

- [ ] **VERIFIED (Retail 70688 native collector):** Variant reads preserve provider order and duplicate IDs, skip zero source rows, and return an empty collection with no provider. `MountJournalDocumentation.lua:53–65` declares the Lua array. The original Retail Trading Post consumes it at `Blizzard_PerksProgram.lua:508–530`; unknown-ID provider behavior remains **UNKNOWN**.

- [ ] VERIFIED (R88h244): Retail chat links use the first supplied nonzero passing display row in order. Exactly one model relationship permits the supplied appearance result. No passing row supplies no link. INFERRED: Demo eligibility is not a live player’s eligibility.

## Implementation inventory

- `src/lua_api/globals/font_strings_collection/mount_journal.rs` — journal projections and mutations.
- `src/lua_api/globals/real/player_actions.rs` — legacy dismount.

## Evidence

VERIFIED: Retail Collections Mainline `Blizzard_MountCollection.lua:298–305,329,396–400,414–426,799–807,868–889` reads the favorite and active projections and refreshes the displayed mount on the model-scene event.

## Tests asserting this spec

- `tests/startup_collection_regressions.rs`
- `tests/ui_fix_70.rs`: original row drag buttons insert the selected link payload.

## Out of scope

3D mount preview rendering and server spell acknowledgments.
