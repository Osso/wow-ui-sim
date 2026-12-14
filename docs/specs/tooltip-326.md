# Tooltip lane 326 — Retail / Forever / PTR

Base `origin/master` `2fa4542b95`. Three tooltip defects not covered by
recent lanes (`tooltip-forever-317`, `tooltip-forever-322`, tooltip-324).
Each fix is backed by modeled state; no fallback or invented default is
added. No getter is added; one undeclared getter registration is removed.

## Defect 1 — `GetAchievementByID` published the wrong payload on Forever/PTR

- VERIFIED (caches): Retail, PTR and Forever
  `TooltipInfoDocumentation.lua:11` declare `GetAchievementByID` with a
  `number` argument (`achievementID`, `Nilable = false`), and
  `TooltipDataHandler.lua:573` maps `SetAchievementByID` to it in all
  three caches (byte-identical file, sha256 prefix `a6d45718804b`).
- VERIFIED (consumer, Retail only): Retail
  `Shared/Blizzard_PetCollection.lua:750-753`
  `PetJournalRequirement_ShowRequirementToolTip` calls
  `GameTooltip:SetAchievementByID(self.achievementID)`, with digit-string
  ids stored at `:9-10` (`"7433"`, `"6566"`).
- VERIFIED (selection): Forever loads Classic PetCollection, not Shared.
  `Blizzard_Collections.toc` (forever/ptr caches) lines read
  `Classic\Blizzard_PetCollection.lua [AllowLoadGameType wrath, cata, camelot]`
  and `Shared\Blizzard_PetCollection.lua [AllowLoadGameType mists, mainline] [ExcludeLoadGameType camelot]`.
  Forever active game types are `camelot, mainline`
  (`src/toc/mod.rs::active_game_types`), so the Shared opener (and its
  digit-string ids) is excluded on Forever; the Classic file has no
  `SetAchievementByID` caller. On PTR (`mainline, standard`) the Shared
  line is TOC-allowed, but this lane's fixture does not load
  Blizzard_Collections, so no PTR opener is proven here. The remaining
  Forever/PTR by-ID payload is therefore accessor-level
  (`TooltipDataHandler` dispatch) with no selected opener claimed,
  unless a runtime-selected opener is separately proven.
- VERIFIED (base): the probe gated the type-12 payload to Retail only;
  Forever/PTR published a spell-type tooltip with only the achievement
  name (type 1, one line). The hyperlink route `catalog::achievement`
  appended status/description rows only on Retail|Ptr (title-only on
  Forever).
- Fix: `c_tooltip_get_achievement_by_id` uses the type-12 catalog
  payload on Retail, PTR and Forever (numeric path only);
  `achievement_id_from_stack` keeps the pure-ASCII-digit string parse
  on Retail only and the strict error elsewhere (no selected consumer
  passes strings on Forever/PTR; all three declaration sets say
  `number`). The type-12 row change is limited to the by-ID path
  (`catalog::achievement_by_id`): `catalog::achievement` (hyperlink
  route) keeps its base Retail|Ptr gate, so Forever achievement
  hyperlinks stay title-only and never publish the Retail status
  writer's fabricated completion (local GUID + fixed 1/1/15/2025 from
  `GetAchievementLink` on non-Retail). Unknown ids still return nil.
- UNKNOWN (native): exact `GetAchievementByID` line shape still follows
  the hyperlink route by inference (tooltip-320); no native capture.

## Defect 2 — `GetLFGDungeonReward` / `GetLFGDungeonShortageReward` returned nothing on Forever/PTR

- VERIFIED (docs): all three profiles declare both getters
  (Retail `TooltipInfoDocumentation.lua` dungeonID/lootIndex and
  dungeonID/shortageSeverity/lootIndex blocks).
- VERIFIED (consumer): Retail/PTR
  `Blizzard_GroupFinder/Shared/LFGFrame.lua`
  `LFGDungeonReadyDialogReward_OnEnter` calls
  `GameTooltip:SetLFGDungeonReward` / `SetLFGDungeonShortageReward`;
  the XML shortage button does the same. `TooltipDataHandler.lua:549-550`
  maps both accessors in every cache.
- VERIFIED (base): Round7 registration skipped PTR entirely (`is_ptr`
  gate) and both getters returned no values unless ACTIVE == Retail,
  so a hover with modeled reward state published nothing.
- Fix: `register_lfg_rewards` registers both getters on every
  declaring profile; `lfg_reward_profile_enabled` admits Retail, PTR
  and Forever. Modeled misses (unready input, unknown dungeon, bad
  tier/index) still return no values.
- VERIFIED (selection): Forever excludes `Blizzard_GroupFinder`
  (`## ExcludeLoadGameType: camelot`), so the LFGFrame hover itself is
  not runtime-selected on Forever; the Forever test therefore drives
  the shared `TooltipDataHandler` accessor directly and the spec does
  not claim the Forever LFGFrame panel hover.

## Defect 3 — undeclared `C_TooltipInfo.GetLFGDungeon` was registered everywhere

- VERIFIED: no profile declares `GetLFGDungeon` in
  `TooltipInfoDocumentation.lua` (retail, wowforever, ptr checked);
  no `SetLFGDungeon` accessor exists in `TooltipDataHandler.lua` and
  no original consumer calls it (GroupFinder uses
  `GetLFGDungeonInfo` / `SetLFGDungeon` queue globals, distinct names).
- VERIFIED (base): the registration published a nil-returning probe on
  all profiles — the same defect class as the tooltip-317 `GetAura`
  removal.
- Fix: registration and probe deleted. Nothing else changes.

## Tests

`tests/tooltip_326_consumers.rs` (Retail, Forever, PTR):

- `achievement_by_id_publishes_achievement_payload_on_all_declaring_profiles`
  — two distinct seeded achievement records (name, description, type,
  id) through `GameTooltip:SetAchievementByID`, unknown-id nil, and the
  string policy (digit-string resolves on Retail only; errors on
  Forever/PTR). RED on Forever/PTR at base (type 1, name only);
  GREEN at head.
- `forever_hyperlink_achievement_does_not_fabricate_completion`
  (blocker-1 regression) — `GetHyperlink(GetAchievementLink(776))`
  after `SetAchievementEarned(776,false)` must stay title-only on
  Forever (no fabricated completed row); non-Forever keeps the
  description row. Regression guard, not a base RED: base
  `2fa4542b95` already keeps Forever hyperlinks title-only
  (`catalog::achievement` Retail|Ptr gate), so this test passes at
  base on Forever/PTR/Retail. GREEN at final head.
- `lfg_reward_consumers_publish_supplied_rewards_on_all_declaring_profiles`
  — distinct item rewards at indexes 1/2 and shortage tiers 1/3
  through the original `LFGDungeonReadyDialogReward_OnEnter` opener
  (accessor on Forever, see selection note), plus miss no-values
  controls. RED on Forever/PTR at base (no values); GREEN at head.
- `undeclared_lfg_dungeon_getter_is_absent` — `GetLFGDungeon` nil while
  the declared reward getters stay functions. RED at base on all
  profiles; GREEN at head.

RED evidence (proper): final test file copied onto base `2fa4542b95`
source (tests only), built per profile, each run bound to its test
binary sha256 (`red-<profile>-binary.sha256`); logs
(`red-<profile>-<selector>.log`) in handoff `tooltip-326c/`. Exact
outcomes at base: Retail — achievement, LFG and hyperlink tests
pass (base already publishes the numeric by-ID payload, LFG
rewards and Retail digit-string parse on Retail), absence fails;
Forever — achievement fails at the getter (`type=1`, not TOC
selection), LFG fails, absence fails, hyperlink passes (base
title-only, regression guard); PTR — achievement fails at the
getter (`type=1`), LFG fails, absence fails, hyperlink passes.
Forever/PTR digit-string off-Retail error asserts run only at
head: the base achievement test fails earlier at the type assert,
so no base RED is claimed for the digit-string policy alone.
