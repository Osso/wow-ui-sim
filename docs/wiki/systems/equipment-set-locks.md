# Equipment-set locks

The [contract](../../specs/equipment-set-locks.md) derives the lock of each saved item from the inventory models. A supplied item-ID observation replaces the derived state.

## Derived state

`crates/sim-items/src/c_api/equipment_set_locks.rs` finds the saved set and asks for each stored item outside the ignored slots:

1. An observation in `EquipmentManagerState.item_lock_observations` decides, if one exists.
2. The item is locked while the cursor (from a bag or an equipment slot), the mail draft or the trade offer holds it.
3. With a saved instance (Retail, Forever), the lock of its current slot counts too (`item_equip::is_locked_at`, the state behind `isLocked`).

The lock test, the ignored slots and the missing items follow the native rule (VERIFIED on Mists, INFERRED on the other clients; clean room request 118). INFERRED: an unknown set gives false. Before 2026-12-23 a missing observation or an unknown set raised a `native-unknown:` error, so the original "Equip Set" button failed for a user.

## Supplied observations

`A_Admin.SetEquipmentItemLock` replaces one observation; `A_Admin.ClearEquipmentItemLock` removes one. All copies of one item ID share it. These methods do not equip gear or send events. Every client has them, and the query. On Era and Anniversary the selected `Blizzard_FrameXML` TOC loads no `EquipmentManager.lua`, so only the API reads the state there.

On R/P/F/M the temporary bootstrap returns without publishing its old default, so there is no fallback. Excluded W/E/A retain their existing workaround unchanged. Admin input reads require an actual Lua boolean: the general `bool::from_stack` helper accepts nil as false and other values as true, which is not an explicit observation.

## Original-consumer proof

The restored `tests/api_shape_equipment_set.rs` authenticates the selected Game TOC and original `EquipmentManager_EquipSet` source before observing actual equipment, last-used-set and swap transitions. Each profile passes six exact GREEN cases; each of three original-consumer selectors independently fails against the byte-identical constant-false producer sibling. Mainline259–266 is selected on R/P/F; Mists selects Wrath307–314. The mixed locked/unlocked set, all-unlocked transition, relock, unrelated-item lock, resave, clear-to-error transitions (removed on 2026-12-23) and independent environments use explicit supplied fixtures.

Retail's actual pre-producer temporary path also failed all three consumer selectors before implementation. A separate preliminary RED caught a missing admin method; another caught generic Lua truthiness accepting nil as an unlocked observation. The latter is input-plumbing proof, not native boolean policy. The old `c_item_api` implicit-unlocked assertion was observed failing under the new contract and replaced with explicit supported-profile errors while preserving excluded-profile behavior.

The [contract proof table](../../specs/equipment-set-locks.md#bounded-proof--2026-10-26) owns exact per-profile stock and gate results. All four raw stock maps are unchanged; unrelated startup residuals remain. No loader errors were cleared, no vendor source was patched and no whole-client or native-policy parity is claimed.

## Sources

- [Equipment-set lock contract](../../specs/equipment-set-locks.md) — declarations, selected consumers and exclusions.
- [Equipment-set slash command](../../specs/equipment-set-command.md) — existing saved-set/equip transitions.
- [API-shape restoration](../../specs/api-shape-contracts.md) — historical deferred coverage.

## See Also

- [[consumer-selection-and-red-proof]] — selected-consumer proof requirements.
