# Housing service requests and editor input

Functions of `C_Housing` and the house editor namespaces on Retail, PTR and Forever. Evidence: clean-room answer 508, A1 to B11, except where a line says something different.

## What it must do

- [ ] VERIFIED: `ValidateNeighborhoodName(name)` accepts 3 to 50 characters. INFERRED: `NEIGHBORHOOD_NAME_VALIDATED(approved)` comes inside the call. UNKNOWN: the word filter; the simulator has none.
- [ ] VERIFIED: a create, edit or rename call with a refused name sends no request. A creation needs the charter state; INFERRED: that is the open creation window of its kind.
- [ ] VERIFIED: each `On…Closed` function closes only its own interaction.
- [ ] VERIFIED: an ownership answer needs a stored offer; a declined invitation does not.
- [ ] VERIFIED: `TeleportHome` and `VisitHouse` report `ERR_CANT_DO_THAT_RIGHT_NOW` without a player and `ERR_NOT_WHILE_MOUNTED` on a mount, and then send no request.
- [ ] VERIFIED: `ReturnAfterVisitingHouse` casts spell 1270311. `LeaveHouse` does nothing outside a house.
- [ ] INFERRED: `RequestCurrentHouseInfo` and `RequestPlayerCharacterList` get their events after the call. UNKNOWN: the reply without a current house; the simulator sends none. INFERRED: the account has one character.
- [ ] VERIFIED: `GetHouseLevelRewardsForLevel(level)` answers from the client table with `RECEIVED_HOUSE_LEVEL_REWARDS(level, rewards)`. INFERRED: each row is an object reward. Forever has no rows.
- [ ] VERIFIED: `GetCurrentHouseRefundAmount()` is 0 without a current house or with one house. INFERRED: else the plot cost.
- [ ] VERIFIED: `CanTakeReportScreenshot(plot)` gives 4 without a player and 3 without the plot. The simulator has no camera, so 1 and 2 do not occur.
- [ ] `C_HousingNeighborhood.InvitePlayerToNeighborhood`, `CancelInviteToNeighborhood` and `RequestPendingNeighborhoodInvites` get `NEIGHBORHOOD_INVITE_RESPONSE`, `CANCEL_NEIGHBORHOOD_INVITE_RESPONSE` and `PENDING_NEIGHBORHOOD_INVITES_RECIEVED` after the call. VERIFIED: the events and their payloads (stock documentation). INFERRED: the service accepts each request; a second invitation of the same player adds no row.
- [ ] VERIFIED (clean-room answer 576): `C_HousingNeighborhood.TryPurchasePlot` and `TryMoveHouse` only send a request. Without the housing service they report `ERR_HOUSING_ACTION_UNAVAILABLE`; without a neighborhood they do nothing. A purchase also needs a player. INFERRED: the open cornerstone at the time of the call is the plot, also for a move.
- [ ] VERIFIED: an account value below 11 gives `PURCHASE_PLOT_RESULT(0)` without a purchase request. INFERRED: it is the owned expansion.
- [ ] INFERRED: the reply comes after the call. On success the player owns the plot, pays the plot cost (a move: the move price, a refund when negative, and the old plot becomes free), and gets `PLAYER_MONEY`, `PURCHASE_PLOT_RESULT(1)` and, with the cornerstone still open, `CLOSE_PLOT_CORNERSTONE`. A refusal or too little money gives only `PURCHASE_PLOT_RESULT(0)`. VERIFIED: the stock window reads 0 as an error. UNKNOWN: the other result values and the order.
- [ ] VERIFIED (clean-room answer 577): `TryEvictPlayer(plotID)`, `PromoteToManager`, `DemoteToResident` and `TransferNeighborhoodOwnership(playerGUID)` read their argument, also with a closed bulletin board, and then need the open board to send a request. They report no permission error; a GUID that is no player becomes empty. `OnBulletinBoardClosed` closes only the board, without a request or roster event.
- [ ] INFERRED: the roster changes with the reply. An eviction removes the resident, frees the plot and gives `UPDATE_BULLETIN_BOARD_ROSTER`; a new type gives `UPDATE_BULLETIN_BOARD_MEMBER_TYPE`; a transfer gives `UPDATE_BULLETIN_BOARD_ROSTER_STATUSES`, and the other player accepts it at once. The old owner becomes a manager (VERIFIED: stock dialog text). An unknown resident or a refusal gives no event. UNKNOWN: the native reply to a refusal.
- [ ] VERIFIED: a neighborhood search is false for an unknown Battle.net friend.
- [ ] VERIFIED: `RotateDecor` and `RotateHouseExterior` turn a selected target by 15 degrees for each unit.
- [ ] VERIFIED: `SelectNextRotationAxis` selects X, Y, Z and then X again.
- [ ] VERIFIED (Retail): `SetPrecisionIncrementingActive` holds an increment type; the release of the last one resets the axes; the exterior has no scale.
- [ ] VERIFIED (Retail): `ConfirmStairChoice` places the stairs with a door and a floorplan selected, and ends the selections. Nil only ends them.
- [ ] VERIFIED: `ZoomLayoutCamera` moves by 5 between 30 and 120 and gives false without a change. UNKNOWN: the first distance.
- [ ] VERIFIED: `ApplyDyeToSelectedDecor` needs the customize mode and a selected decor. INFERRED: `HOUSING_DECOR_CUSTOMIZATION_CHANGED` follows, and a slot without a color shows as 0.
- [ ] VERIFIED (clean-room answer 573): `CommitDyesForSelectedDecor` is true when a preview has a color, also the present one. A removal alone gives false. The call tests no dye items, fires no event and keeps the previews. INFERRED: the service accepts each save. Its reply puts the dyes on the decor, ends the previews and fires `HOUSING_DECOR_CUSTOMIZATION_CHANGED`.
- [ ] VERIFIED (clean-room answer 572): `PromotePreviewDecor` is true only for a preview piece whose decor the house chest has. `DeletePreviewCartDecor` fires `HOUSING_DECOR_PREVIEW_LIST_REMOVE_FROM_WORLD` and then removes the preview; another piece stays. `StartPlacingPreviewDecor` selects a new placement and fires `HOUSING_BASIC_MODE_SELECTED_TARGET_CHANGED` with `isPreview` true.
- [ ] INFERRED: a promoted piece keeps its GUID and takes one instance from the chest; `HOUSING_NUM_DECOR_PLACED_CHANGED` and `HOUSING_STORAGE_ENTRY_UPDATED` follow later. The end of the preview state removes the previews.
- [ ] VERIFIED (clean-room answer 572, API documentation): `StartPlacingPreviewDecor` first fires `HOUSING_DECOR_ADD_TO_PREVIEW_LIST` with one `HousingPreviewItemData`. INFERRED from the stock shopping cart: `id` is the item ID; a discounted product has `price` = original price and `salePrice` = price; a bundle child has the bundle ID and price 0.
- [ ] INFERRED: the preview piece exists from the start of the placement. `CancelActiveEditing` or a second placement removes it and fires `HOUSING_DECOR_PREVIEW_LIST_REMOVE_FROM_WORLD`. A decor without a catalog item, a catalog presentation or a shop offer starts nothing.
- [ ] Gap: the limit of placed decor does not stop a preview.
- [ ] VERIFIED (clean-room answer 566): `HasHousingExpansionAccess` is true from account expansion level 11. Simulator seed: the account owns the highest expansion of its client, thus Forever starts at level 0 without access; `A_Admin.SetAccountExpansionLevel(11)` gives it.
- [ ] VERIFIED (clean-room answer 569; Retail, PTR and Forever): `GetSelectedDecorInfo` and `IsDecorSelected` of the basic, expert and customize modes read one selection, in each editor mode. `IsHouseExteriorSelected` of the basic and expert modes reads one value.
- [ ] `CancelActiveEditing` of `C_HousingCustomizeMode`, `C_HousingDecor` and `C_HousingExpertMode` drops the unsaved changes and the selection, as their documentation says (Retail, PTR and Forever). INFERRED: it sends the event of a lost selection.
- [ ] VERIFIED (clean-room answer 567): `GetVisitCooldownInfo` answers the cooldown row of spell 1233637 ("Teleport Home"), without a check of the house. A client without the spell gives no value.
- [ ] VERIFIED (clean-room answer 579): `ResetPrecisionChanges(activeSubmodeOnly)` needs a value, and each value but nil and false counts as true. Outside the expert mode or without a selected decor nothing changes. INFERRED: it drops the unsaved rotation, the only unsaved movement of the model, without an event.
- [ ] VERIFIED (clean-room answer 579): `CancelActiveExteriorEditing()` ends the selection of a fixture point in the exterior mode and sends `HOUSING_FIXTURE_POINT_SELECTION_CHANGED(false)`; else it does nothing.
- [ ] VERIFIED (API documentation): `ClearDyesForSelectedDecor` clears only unsaved dyes. `RemoveSelectedDecor` returns the decor to the house chest; the save functions keep the movement.

## Host

The simulator has no housing server. `HousingState::service.requests` and `editing_input.layout_requests` hold what the client sent. `A_Admin.SetHousingServiceResult(result)` takes an `Enum.HousingResult` for the replies to plot, roster and room requests; 0, the start value, accepts them.
