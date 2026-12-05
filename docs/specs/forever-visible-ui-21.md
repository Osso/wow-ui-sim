# Forever visible UI audit 20 consumer contracts

## Instance reset confirmation

- VERIFIED (Forever 70707): `Blizzard_UnitPopup/Camelot/UnitPopupMenus.lua:2–23` includes Reset All Instances; `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1190–1224` opens the confirmation; `Blizzard_StaticPopup_Game/GameDialogDefs.lua:654–660` calls the global `ResetInstances` on Yes. `InstanceDocumentation.lua:195` declares it.
- INFERRED: share the Retail request model. Outside an instance with the supplied reset visibility enabled, Yes records one request and the original confirmation closes. No closes the confirmation without recording a request. Actual native permission checks, lockout removal and server events are UNKNOWN.

## Toy Box favorite changes

- VERIFIED (Forever 70707): `Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:238–280` calls `C_ToyBox.SetIsFavorite` from the original menu, `:152–177` refreshes the list on `TOYS_UPDATED`, and `:398–402` draws or hides the favorite star. `ToyBoxInfoDocumentation.lua:87–99` declares the event with three nilable fields; Retail `ToyBoxInfoDocumentation.lua:78–90` has the corresponding declaration.
- INFERRED: a changed favorite publishes an immediate `TOYS_UPDATED` without new-toy or fanfare arguments, preserving the existing favorite model. Both Set Favorite and Remove Favorite update the visible star without closing the collection. Native event timing, idempotent-write notification and persistence are UNKNOWN.

## Mount link insertion

- VERIFIED (Forever 70707 and Retail): `MountJournalDocumentation.lua:325–337` declares `GetMountLink` with a numeric `spellID` and a nilable `mountCreatureDisplayInfoLink` return. The selected `Blizzard_Collections/Mainline/Blizzard_MountCollection.lua:864–878` in Forever passes the row's spell ID to this API, then passes the returned link to `ChatFrameUtil.InsertLink`.
- INFERRED: a spell ID which identifies a modeled mount returns the existing spell hyperlink representation, including the source spell ID and mount name from that record. The mount catalog, not the separate spell metadata table, is authoritative for this projection. A nonmatching ID yields nil. Two distinct mount icon clicks with the CHATLINK modifier insert distinct corresponding hyperlinks into the active original chat edit box. Native mount-specific link representation, color, availability and preview semantics are UNKNOWN; no creature display ID is invented.

## Tests asserting the contracts

- `tests/forever_visible_ui_16.rs`: `original_reset_instances_confirmation_records_only_acceptance`, `original_toy_favorite_menu_refreshes_both_star_states`, `original_mount_modified_click_inserts_two_distinct_links`.
- Each uses the original loaded UI callbacks on two distinct inputs; see `tests/fixtures/forever_visible_ui_20/`.
