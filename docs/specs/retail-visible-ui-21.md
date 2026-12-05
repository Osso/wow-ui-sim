# Retail visible UI 21

## Raid target and assignment

VERIFIED consumer: Retail Blizzard_UnitFrame Mainline TOC selects CompactRaidGroup/CompactUnitFrame, and SecureTemplates.lua:509–522 calls TargetUnit. SlashCommands.lua:526–538 and :600–611 handle raid cycling and assignment. TargetScriptDocumentation.lua:157 declares TargetNearestRaidMember.

INFERRED: Select the same roster identity for raid aliases and party aliases. Cycle connected raid peers in stable name order. Reuse Forever's leader-only main-tank and main-assist assignment model and roster update. UNKNOWN: native range, self inclusion, distance, multiplicity and settlement rules.

## Arena surrender

VERIFIED consumer: GameDialogDefs.lua:2976–2989 accepts the original queue status confirmation via SurrenderArena. INFERRED: accepted, allowed, active arena requests are recorded separately from host settlement; Cancel does not submit. UNKNOWN: acknowledgement, votes, events and penalties.

## Talent reset

VERIFIED: SharedTraitsDocumentation.lua:640 declares ResetTreeByCurrency(configID, treeID, traitCurrencyID); Blizzard_ClassTalentsFrame.lua:820–834 calls it twice for All, excluding Hero Talents. INFERRED: refund purchased ranks of the currency in the active tree and clear their selections in staged state, with existing node and currency notifications. UNKNOWN: native dependency and error ordering.

## Stable and collection drag

VERIFIED: StableInfoDocumentation.lua:123 declares PickupStablePet, and StableUI.lua:521–534 consumes source slots; CursorConstDocumentation.lua:136 declares Pet mode 9. INFERRED: an occupied stable slot supplies a pet cursor that clears normally. VERIFIED: PetCollection.lua:377,381 calls the random pet summon and pickup, and MountCollection.lua:997–1003 supplies index 0 for the random mount. INFERRED: summon uses the eligible owned/favorite set and the normal companion update; drag supplies the command's spell cursor using the original XML spell IDs (PetCollection.xml:845 and MountCollection.xml:222), not an owned pet or mount. UNKNOWN: native random cursor tuple and placement semantics, distribution and repeat behavior.
