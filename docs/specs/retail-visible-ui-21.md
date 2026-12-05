# Retail visible UI 21

## Raid target and assignment

VERIFIED consumer: Retail Blizzard_UnitFrame Mainline TOC selects CompactRaidGroup/CompactUnitFrame, and SecureTemplates.lua:509–522 calls TargetUnit. SlashCommands.lua:526–538 and :600–611 handle raid cycling and assignment. TargetScriptDocumentation.lua:157 declares TargetNearestRaidMember.

INFERRED: Select the same roster identity for raid aliases and party aliases. Cycle connected raid peers in stable name order. Reuse Forever's leader-only main-tank and main-assist assignment model and roster update. UNKNOWN: native range, self inclusion, distance, multiplicity and settlement rules.
