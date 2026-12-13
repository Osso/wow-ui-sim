# Tooltip lane 326 — Retail / Forever / PTR

Base `origin/master` `2fa4542b95`. Three tooltip defects not covered by
recent lanes (`tooltip-forever-317`, `tooltip-forever-322`, tooltip-324).
Each fix is backed by modeled state; no fallback or invented default is
added. No getter is added; one undeclared getter registration is removed.

## Defect 1 — `GetAchievementByID` published the wrong payload on Forever/PTR

- VERIFIED (caches): Retail, PTR and Forever
  `TooltipInfoDocumentation.lua:11` declare `GetAchievementByID`
  identically, and `TooltipDataHandler.lua:573` maps
  `SetAchievementByID` to it in all three caches (byte-identical file).
- VERIFIED (consumer): Forever and Retail
  `Blizzard_PetCollection.lua:750-753`
  `PetJournalRequirement_ShowRequirementToolTip` calls
  `GameTooltip:SetAchievementByID(self.achievementID)`, with digit-string
  ids stored at `:9-10` (`"7433"`, `"6566"`).
- VERIFIED (base): the probe gated the type-12 payload to Retail only;
  Forever/PTR published a spell-type tooltip with only the achievement
  name (type 1, one line). `catalog::achievement` already states
  "Retail and Forever declare Achievement type 12" but appended the
  status/description rows only on Retail|Ptr.
- Fix: `c_tooltip_get_achievement_by_id` and
  `achievement_id_from_stack` use the type-12 catalog payload and the
  pure-ASCII-digit string parse on Retail, PTR and Forever;
  `catalog::achievement` appends the rows on all three. Unknown ids
  still return nil; non-digit strings keep the strict error.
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
  id), digit-string id, unknown-id nil. RED on Forever/PTR at base
  (type 1, name only); GREEN at head.
- `lfg_reward_consumers_publish_supplied_rewards_on_all_declaring_profiles`
  — distinct item rewards at indexes 1/2 and shortage tiers 1/3
  through the original `LFGDungeonReadyDialogReward_OnEnter` opener
  (accessor on Forever, see selection note), plus miss no-values
  controls. RED on Forever/PTR at base (no values); GREEN at head.
- `undeclared_lfg_dungeon_getter_is_absent` — `GetLFGDungeon` nil while
  the declared reward getters stay functions. RED at base on all
  profiles; GREEN at head.

RED was recorded on the base build before the fix (Retail control:
achievement and LFG pass, absence fails; Forever: all three fail).
