# Store Glue

## `A_Admin.GetStoreVisibilityObservation()`

Returns the last `(shown, contextKey)` pair delivered by the original store inbound interface to `C_StorePublic.EventStoreUISetShown`. `contextKey` is a string or nil. Before any notification the simulator returns false and nil. This observation does not control the UI, authorize purchases or contact a server. See the [visibility notification contract](../specs/store-public-eligibility.md#visibility-notifications-inferred).

## `A_Admin.SetStoreGluePurchaseState(guid, productID, state, errors)`

Supply or replace one simulator host record for `C_StoreGlue.GetVASPurchaseStateInfo`. This setter changes simulator state only. It does not connect to a store service or invent a response.

- `guid`: string in a GUID form recognized by the Store Glue model. An unrecognized GUID is rejected.
- `productID`: signed 32-bit product identifier.
- `state`: signed 32-bit purchase state.
- `errors`: dense array of signed 32-bit error values. The order is preserved by this setter.

Call the setter once for each record. The original CharacterSelect consumer reads distinct supplied records and the API returns `(productID, state, errors)`. Retail behavior is native-evidenced; Forever applicability is inferred from the selected original consumer, not from a Forever API declaration. See [Store Glue VAS state](../specs/store-glue-r88q.md) for the evidence boundary.

```lua
A_Admin.SetStoreGluePurchaseState("Player-1-a1", 2003, 3, {17, 0, -4})
A_Admin.SetStoreGluePurchaseState("Player-2-b2", 189, 4, {0, 29})
```

## Retail character undelete status

`A_Admin.SetCharacterUndeleteStatus(enabled, onCooldown, cooldownSeconds, remainingSeconds)` supplies the account observation and dispatches `CHARACTER_UNDELETE_STATUS_CHANGED`. **INFERRED** from `Blizzard_GlueXML/Mainline/CharacterSelect.lua:509–519`: the four query values use that order, and the original button handles availability and cooldown display. Native storage and delivery timing are UNKNOWN.
