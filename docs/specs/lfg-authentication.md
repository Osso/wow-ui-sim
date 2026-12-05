# LFG authentication

VERIFIED: both pinned clients declare `C_LFGList.IsPlayerAuthenticatedForLFG` in `LFGListInfoDocumentation.lua:489–502`: optional category ID, boolean result. Retail `Blizzard_GroupFinder_Mainline.toc:20` selects `Mainline/LFGList.lua:4665–4711`; Forever `Blizzard_GroupFinder_VanillaStyle.toc` selects `Blizzard_LFGVanilla_Listing.lua:884–919`.

INFERRED: `A_Admin.SetLfgAuthentication(authenticated[, activityCategoryID])` supplies the general or category-specific authentication state. A supplied category overrides the general value; unsupplied state retains the earlier false default. Authentication is separate from the existing endgame edit level policy. The original fields show the authenticator restriction only when the applicable authentication state is false.

UNKNOWN: the native source of authentication eligibility and the relationship between category policy and the account-level query.
