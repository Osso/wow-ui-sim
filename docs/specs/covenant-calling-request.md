# Covenant calling request

VERIFIED: Retail `Blizzard_APIDocumentationGenerated/CovenantCallingsDocumentation.lua:20–34` declares the request and synchronous `BountyInfo` array event. `Blizzard_ObjectAPI_Mainline.toc` selects the original `Mainline/CovenantCalling.lua` updater. Forever's ObjectAPI TOC excludes that file on Camelot.

- [x] INFERRED: `A_Admin.SetCovenantCallings(json)` replaces the supplied ordered bounty rows, independently of the unlock flag and quest log membership. An empty array clears them.
- [x] INFERRED: the request publishes those rows as a fresh `COVENANT_CALLINGS_UPDATED` payload, including the documented `questID`, `factionID`, `icon`, `numObjectives` and optional `turninRequirementText` fields.

Test: `retail_namespace_consumers::original_callings_updater_reads_supplied_bounty_rows`.

UNKNOWN: native acquisition, expiration and request delivery timing beyond the documented synchronous event.
