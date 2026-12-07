# LFG party slot

The Retail active party association is separate from both queue entries and the player's current instance. The [contract](../../specs/lfg-party-slot.md) defines the host inputs and native evidence limits.

## Content

- **VERIFIED (simulator source):** `SimState.party_lfg_slot` is an optional slot/category pair. `C_LFGInfo`'s backing module registers the legacy reads and the host writer. Group roster cleanup clears the pair and the related host observations. The active original menu also reads independent teleport, completion and backfill flags.
- **INFERRED:** the active association takes precedence over unique category observations in the already existing queue catalog. Ambiguous or absent data is not assigned a category.
- **VERIFIED (selected Retail consumer source):** the original Queue Status menu uses `IsLFGModeActive` to select its green title and party actions. Other profiles retain their previous implementation.

## Sources

- [LFG party slot contract](../../specs/lfg-party-slot.md)
- [Backfill read and request](../../specs/lfg-backfill-eligibility.md)
- [C_LFGInfo model](../../../src/c_api/c_lfg_info.rs)
- [Original consumer test](../../../tests/lfg_queue_consumers.rs)

## See Also

- [[lfg-ready-check]] — separate ready-check state.
