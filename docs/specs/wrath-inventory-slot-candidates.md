# Wrath inventory slot candidates

`GetInventoryItemsForSlot` supplies the original Wrath paper-doll flyout with
location-keyed item IDs. The selected `FrameXML/PaperDollFrame.lua:1793` calls
it, and `FrameXML/EquipmentManager.lua:132` decodes its locations. The location
flags and bag shift are defined in `FrameXML/Constants.lua:182–186` of the
profile-scoped Wrath cache. Historical 3.3.5a build 12340 laptop evidence (#7
and 2026-10-26 inventory answer) establishes ring candidates in both finger
slots and carried bags, duplicate item IDs at distinct locations, closed-bank
exclusion, and no results for numeric slots outside 1–19. Exact Wrath Classic
3.4.x behavior remains unknown.

Mists, Era and Anniversary have the same function; the character window of
Mists has the flyout. INFERRED: every slot from 1 to 19 lists the worn and
carried items whose type the slot takes, by the rule that also equips an item.
Bank-open enumeration is not modeled. Equip-bypass, Titan's Grip, ammo,
transmogrify mode, and third-argument stack behavior are **unknown**.
Argument behavior outside the exercised numeric-slot and table cases is not
established.

`tests/wrath_inventory_slot_candidates.rs` exercises the selected original
consumer and observes candidate locations before and after removing one carried
item. It rejects a constant or no-op producer. Equipment-set locking and complete
native equipment eligibility are outside this contract. `tests/equip_moves_item.rs`
wears a weapon from the Mists flyout.

`GetInventoryItemGems` (and `C_Container.GetContainerItemGems` for a bag item on
Mists, Era and Anniversary) projects equipped item `gem_ids` for the original
`FrameXML/EquipmentManager.lua:280` consumer. As a scenario default, zero gem
IDs are empty sockets, trailing empty sockets return no values, and an empty
slot returns no values. Exact native return behavior is unknown.

For carried items, the legacy cooldown query uses the existing item cooldown
model. Durability is an optional current/max pair on the bag item; an absent
pair returns no values. Gem IDs come from the item hyperlink. These supplied
observations support the same original equipment-location consumer; absent
fields are scenario defaults, not established native policy.
