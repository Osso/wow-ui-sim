# Objective Tracker quest header — retire temporary workaround (101)

## Goal

Retire `src/lua_api/workarounds/temporary/objective_tracker_quest_header.rs`
entirely. Shipped Blizzard Lua already owns the quest module header on every
profile that has one; legacy profiles have no modern header at all. No item
is kept: native behaviour is VERIFIED for each retired behaviour (shipped
Lua + clean-room Q28–Q31), so no modeled replacement and no kept workaround
is needed.

## Inventory (per item)

1. **Contents predicate** (`GetContentsHeight() > 0` or `usedBlocks`
   non-empty). Profiles affected: all (active everywhere except Retail,
   inert where absent). Original consumer: shipped
   `ObjectiveTrackerModuleMixin:IsDisplayable/GetContentsHeight`
   (`Blizzard_ObjectiveTrackerModule.lua:101-119,467-473`, retail/ptr/
   wowforever caches). Shipped Lua defines it: yes. Missing backing system:
   none — the predicate duplicated shipped state logic. Native: VERIFIED.
2. **Header resolution** (`QuestObjectiveTracker.Header`, legacy
   `ObjectiveTrackerBlocksFrame.QuestHeader` fallback). Profiles: modern
   profiles use the first branch; legacy fallback never resolves (no such
   shipped symbol in any cache). Shipped Lua/XML defines the header
   (`Blizzard_QuestObjectiveTracker.xml:26`,
   `Blizzard_ObjectiveTrackerModule.xml` header template). Missing backing
   system: none. Native: VERIFIED (legacy symbol ABSENT).
3. **Terminal-alpha forcing + `AddAnim:Stop()`** (header/Background/
   MinimizeButton = 1, Shine/Glow = 0 when expanded with contents).
   Profiles: PTR/Forever actively contradicted shipped
   `PlayAddAnimation = self.AddAnim:Restart()`
   (`Blizzard_ObjectiveTrackerModule.lua:779-781`); inert on legacy.
   Shipped Lua defines the animation and its finals via XML
   (`setToFinalAlpha` group, Background/MinimizeButton → 1, Glow/Shine → 0;
   ptr/wowforever `Blizzard_ObjectiveTrackerModule.xml:63-70`). Missing
   backing system: generic AnimationGroup ticking/completion only.
   Native: VERIFIED (clean-room Q28: completing tick writes `toAlpha`;
   Stop leaves current alpha; Restart has no synchronous alpha write).
4. **Forced header `Show()`**. Shipped `EndLayout`
   (`Blizzard_ObjectiveTrackerModule.lua:201-217`) already Shows displayable
   modules and Hides others. Missing backing system: none. Native: VERIFIED.
5. **Empty-text fallback** (`TRACKER_HEADER_QUESTS`/`QUESTS`/`"Quests"`).
   Shipped text path: `Blizzard_QuestObjectiveTracker.lua:2`
   (`headerText = TRACKER_HEADER_QUESTS`) → `OnLoad`/`SetHeader`
   (`Blizzard_ObjectiveTrackerModule.lua:47-52,121-123`). The global is
   Lua/GlobalStrings data, not native C (clean-room Q29, VERIFIED); the
   simulator's shipped-profile string `TRACKER_HEADER_QUESTS = "Quests"`
   (`src/lua_api/globals/strings/string_data/more_strings.rs`) already
   supplies it. Missing backing system: quest-log/content state reaching
   displayable through the normal opener, not a text repair. Native:
   VERIFIED for source; corruption recovery: shipped Lua does not repair
   externally corrupted text (VERIFIED at Lua level) and no native repair
   exists (Q30) — repair was invented behaviour, deleted.
6. **Text alpha/colour repair**. Colour comes from shipped font XML
   (`ObjectiveTrackerHeaderFont` → `NORMAL_FONT_COLOR`,
   `Blizzard_ObjectiveTrackerFonts.xml:210-218`). No native repair (Q30).
   Missing backing system: XML font application (already modeled). Native:
   VERIFIED.
7. **Three mixin wrappers** (`ObjectiveTrackerContainerMixin.Update`,
   `ObjectiveTrackerModuleHeaderMixin.PlayAddAnimation`,
   `ObjectiveTrackerModuleMixin.EndLayout`) + install-time `ensure` call.
   Methods are shipped-defined (Container `Update` retail:49,
   ptr/wowforever:65); wrappers were workaround-only. Collapsed guard read
   the non-native `module.collapsed` field; shipped state is
   `isCollapsed`/`IsCollapsed()` (`Module.lua:30,479-492`). Native: VERIFIED.

## Per-profile verdict

| Profile | Verdict |
|---|---|
| Retail | Already disabled pre-lane; file deleted. |
| PTR | Delete patch; shipped Lua owns header (camelot Override defines only `CanShowTimerBar`/`GetQuestTagText`). |
| Forever (wowforever) | Same as PTR. |
| Mists / Wrath / Era / Anniversary | No `Blizzard_ObjectiveTracker`/`QuestObjectiveTracker` in cache (legacy WatchFrame/QuestWatchFrame instead); patch was inert, deleted. Era/Anniversary keep base behaviour. |

Clean-room basis: Q28 AnimationGroup semantics (Retail/Forever identical,
VERIFIED), Q29 `TRACKER_HEADER_QUESTS` is Lua/GlobalStrings data, Q30 no
native code writes header alpha/show/text, Q31 classic builds have no
modern tracker. Shipped-Lua evidence: `lua-evidence-q2-q4.md` in the lane
handoff.

## Tests

- `tests/objective_tracker_quest_header_retire.rs` (optional-tests,
  Retail/PTR/Forever): original-consumer selectors. RED on base
  `9c0ec3a2e7` for PTR and Forever
  (`original_header_animation_survives_post_event_on_modern_profiles`:
  0 passed / 1 failed — post-event workaround stopped the XML AddAnim);
  collapsed selector uses native `SetCollapsed(true)` (base workaround read
  the wrong `collapsed` field); settled-surface test is preservation
  (asserts terminal alphas after the animation clock advances — Q6).
- `tests/objective_tracker_tree.rs`
  `objective_tracker_quest_module_header_recovers_after_runtime_corruption`
  asserted invented corruption-repair behaviour; rewritten as a
  preservation test asserting shipped behaviour (no repair after
  `UpdateAll`).
- Animation primitive regression checks (`animation_*`, vertex-color)
  run at head; no primitive change was needed unless Q6 failed.

## Supersedes

`docs/specs/retail-objective-tracker-animation.md` (“other profiles retain
their existing workaround”) — superseded by this spec for PTR/Forever and
legacy deletion.
