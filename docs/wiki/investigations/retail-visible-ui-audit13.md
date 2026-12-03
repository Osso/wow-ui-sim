# Retail visible UI audit 13

Five missing Retail producer registrations in selected 12.1.5.70783 Blizzard UI panels. R88h160 compared pinned 70783 Lua/documentation with 70688 native behavior; no live service requests were made.

## Producer boundaries

| Route | Evidence and model |
| --- | --- |
| Raid Finder | **VERIFIED:** The original selected wing is passed to `JoinSingleLFG`; the native wrapper excludes unknown/category-mismatched IDs and checks category 1–8. **INFERRED:** the local catalog admits eligible selected wings, then reuses the queue and notification model. The separate `LeaveSingleLFG` gap is out of scope. |
| Backpack | **VERIFIED:** the original cleanup button calls documented `C_Container.SortBags()` without arguments or a result. **INFERRED:** the existing carried bag sort plan compacts within each eligible bag and preserves stack metadata; native ordering and completion remain UNKNOWN. |
| Add Friend | **VERIFIED:** the connected dialog passes a recipient and empty note to `BNSendFriendInvite`. **INFERRED:** a separate outgoing request vector records submitted identities without creating incoming or accepted friend rows. Native response and state representation remain UNKNOWN. |
| Edit Mode | **VERIFIED:** the original menu copies an exported string and the import dialog parses pasted strings; the documented import may return no values. **INFERRED:** versioned compressed layout serialization preserves the complete simulator table and fits the original import field. Native wire grammar remains UNKNOWN. |
| Who | **VERIFIED:** Refresh sends Social origin, the visible column header calls `SortWho`, and `WHO_LIST_UPDATE` refreshes the provider. **INFERRED:** local stock-row filtering and sorting use a later timer boundary; event synchrony does not establish native arrival timing. |

## Sources

- [Raid Finder single queue](../../specs/raid-finder-single-queue.md)
- [Retail bag cleanup](../../specs/retail-bag-sort.md)
- [Outgoing friend requests](../../specs/bnet-outgoing-friend-request.md)
- [Layout sharing](../../specs/edit-mode-layout-sharing.md)
- [Retail Who search](../../specs/retail-who-search.md)

## See Also

- [[consumer-selection-and-red-proof]] — original-consumer qualification.
- [[retail-visible-ui-audit10]] — earlier producer defects.
