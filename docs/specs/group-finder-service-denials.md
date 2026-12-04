# Group Finder service denials

VERIFIED: Retail and Forever `LFGInfoDocumentation.lua:26–43` declare separate Boolean eligibility and non-nilable string reason results for Group Finder and Dungeon Finder. Retail `Blizzard_GroupFinder_Mainline.toc:6–10` selects `Mainline/PVEFrame.lua`, which gates panel opening and shows a separate Dungeon Finder button denial.

INFERRED: `A_Admin.SetGroupFinderDenials(groupFinderReason, dungeonFinderReason)` supplies two independent localized observations. A string denies that service and supplies its reason; nil permits it and clears the reason. Initial state keeps both services available. This input does not change active queues or compute server policy.

UNKNOWN: Native rule ordering and sources of denial strings.
