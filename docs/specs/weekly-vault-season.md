# Weekly Vault season data

Retail and Forever publish the Weekly Rewards season and interaction queries. These are INFERRED best-guess semantics from the pinned `WeeklyRewardsDocumentation.lua`, the original `Blizzard_WeeklyRewards` and `Blizzard_WeeklyRewardsUtil` consumers, and [Great Vault](https://warcraft.wiki.gg/wiki/Great_Vault).

`A_Admin.SetVaultSeason(json)` replaces the current server observation. It accepts optional `currentPeriod`, `rewardPeriod`, `vaultAccess`, `retirement` (`none`, `warning`, `finalWeek`), `dungeonRuns` (`heroic`, `mythic`, `mythicPlus`), `tiers` (ordered rows `{id,difficultyId,levels:[{level,itemLevel}]}`), `encounters` (rows `{activityType,index,encounters:[{encounterId,bestDifficulty,uiOrder,instanceId}]}`), and `examples` (`{id,hyperlink,upgradeHyperlink}`). Missing observations represent no known reward period, no active interaction, no pending retirement notice, an empty completion history, and no associated catalog records. Numerical season-specific thresholds and levels are supplied, not simulated as constant native values. The three dungeon counts are nonnegative signed integers, consistent with the INFERRED Retail 70688 local projection; exact reset scope and final native publication remain unknown. Forever uses the declared shape and best-guess behavior only.

A current reward period requires both supplied period identifiers to match. Opening the Vault UI enables interaction if the host supplied access; closing it ends that interaction. Retirement notices distinguish warning and final-week phases. The next increase selects the first higher item level after the indicated tier and level in supplied progression order. Unknown tiers/levels return no season data; the highest known level reports season data but no increase. Example links and encounters are keyed by supplied activity identity. `GetItemHyperlink` uses the same readiness and lossless database ID as the existing weekly reward tooltip entry; it returns the host-supplied descriptor-bearing link.

Live reward generation and claim execution are outside this contract.

## Raid captions

`WeeklyRewardActivityInfo.raidString` is optional (`WeeklyRewardsDocumentation.lua:323`). INFERRED: the shipped Retail activities supply the exact [DisplaySeason 37 raid format](../../data/blizzard/db2/retail-12.1.5.70688/vault-raid-caption-provenance.json) for their distinct thresholds. Omitted input remains nil; the original consumer owns the fallback and formatting.

VERIFIED: Forever `WeeklyRewardsDocumentation.lua:180` declares `GetSortedProgressForActivity`. The LoD `Blizzard_WeeklyRewards.toc` selects the XML which includes `Blizzard_WeeklyRewards.lua`; its original world runs tooltip reads the sorted/combined tiers at lines 842–870. INFERRED: `A_Admin.SetWeeklyRewardProgress(activityType, rowsJSON)` replaces supplied tier progress for an activity.

- [x] The original tooltip combines equal difficulty and displays highest difficulty first for two supplied snapshots (`tests/forever_visible_ui_16_shared.rs`).
