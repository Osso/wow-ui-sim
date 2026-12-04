# Group Finder service denials

VERIFIED: Retail and Forever `LFGInfoDocumentation.lua:26–43` declare separate Boolean eligibility and non-nilable string reason results for Group Finder and Dungeon Finder. Retail `Blizzard_GroupFinder_Mainline.toc:6–10` selects `Mainline/PVEFrame.lua`, which gates panel opening and shows a separate Dungeon Finder button denial.

## What it must do

- [ ] INFERRED: Group Finder and Dungeon Finder read independent localized service denials. A supplied reason disables the corresponding service; nil clears the denial.
- [ ] INFERRED: The Dungeon Finder button displays the supplied denial. Changing one service does not change active queues.

INFERRED: `A_Admin.SetGroupFinderDenials(groupFinderReason, dungeonFinderReason)` supplies two independent localized observations. A string denies that service and supplies its reason; nil permits it and clears the reason. Initial state keeps both services available. This input does not change active queues or compute server policy.

## Implementation and tests

- `src/c_api/c_lfg_info.rs` owns the Lua-facing query and simulator input.
- `tests/lfg_queue_consumers.rs` drives the original Blizzard consumer.

UNKNOWN: Native rule ordering and sources of denial strings.
