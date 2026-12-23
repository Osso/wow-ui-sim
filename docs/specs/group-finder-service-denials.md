# Group Finder service denials

VERIFIED: Retail and Forever `LFGInfoDocumentation.lua:26–43` declare separate Boolean eligibility and non-nilable string reason results for Group Finder and Dungeon Finder. Retail `Blizzard_GroupFinder_Mainline.toc:6–10` selects `Mainline/PVEFrame.lua`, which gates panel opening and shows a separate Dungeon Finder button denial.

## What it must do

- [ ] INFERRED: Group Finder and Dungeon Finder read independent localized service denials. Each response carries a Boolean and a string.
- [ ] INFERRED: The Dungeon Finder button displays the supplied denial. Changing one service does not change active queues.
- [ ] INFERRED: PTR starts with the Mainline premade Group Finder style, because PTR `Blizzard_Game/Shared/Game.lua:75–88` opens no Group Finder for the Disabled style.

INFERRED: `A_Admin.SetFinderAccess(groupAllowed, groupReason, dungeonAllowed, dungeonReason)` supplies both decisions. Initial Retail and Forever state uses `true, ""` as the simulator stock response, not a native observation. This input does not change active queues or compute server policy.

## Implementation and tests

- `src/c_api/c_lfg_info.rs` owns the Lua-facing query and simulator input.
- `tests/lfg_queue_consumers.rs` drives the original Blizzard consumer.

VERIFIED R88h167: the native callbacks publish a Boolean and a string after asking the player service separate questions. UNKNOWN: Exact success text, native rule ordering, and sources of denial strings.
