# Premade listing requirements

Retail and Forever expose the activity-dependent auto-accept and rating-validation queries. `A_Admin.SetLfgListingRequirements(json)` replaces the host's policy observation: `autoAcceptActivities` is the list of activity IDs supporting auto-accept, `dungeonScoreCap` is the player's supplied score limit, and `pvpRatingCaps` maps activity IDs to the player's supplied rating limit. An active listing supports auto-accept when all its activities support it. Rating checks reject negative, fractional and nonfinite values, and positive requirements above the corresponding cap or without a known cap; zero means no requirement. No season-specific rating limits are invented.

Retail also reports whether at least one application is pending or invited. Listing removal and cancellation preserve unrelated applications. The existing Forever creation-field and activity-request behavior applies on Retail: clearing and copying operate on original registered creation fields, while catalog requests deliver the existing deferred availability update.

INFERRED best-guess semantics from [LFGList API](https://warcraft.wiki.gg/wiki/Category:API_systems/LFGList), pinned `LFGListInfoDocumentation.lua` and original `Blizzard_GroupFinder/Mainline/LFGList.lua` (validation and auto-accept), plus the existing Forever selected VanillaStyle consumer.
