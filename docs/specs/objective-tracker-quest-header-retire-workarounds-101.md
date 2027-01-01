# Objective Tracker quest header — retire temporary workaround (101/101b/101c)

## Goal

Retire `src/lua_api/workarounds/temporary/objective_tracker_quest_header.rs`
entirely. Shipped Blizzard Lua already owns the quest module header on every
profile that has one; legacy profiles have no modern header at all. No item
is kept: no modeled replacement and no kept workaround is needed.

Evidence is split below into (a) selected Lua/XML and simulator facts,
(b) native findings from the clean-room session, and (c) test selectors.
The clean-room findings are limited to their stated scope and labels.

## (a) Selected Lua/XML and simulator facts (VERIFIED by file:line)

1. **Contents predicate** (`GetContentsHeight() > 0` or `usedBlocks`
   non-empty). Profiles affected: all (active everywhere except Retail,
   inert where absent). Original consumer: shipped
   `ObjectiveTrackerModuleMixin:IsDisplayable/GetContentsHeight`
   (`Blizzard_ObjectiveTrackerModule.lua:101-119,467-473`, retail/ptr/
   wowforever caches). Shipped Lua defines it: yes. Missing backing system:
   none — the predicate duplicated shipped state logic.
2. **Header resolution** (`QuestObjectiveTracker.Header`, legacy
   `ObjectiveTrackerBlocksFrame.QuestHeader` fallback). Profiles: modern
   profiles use the first branch; the legacy fallback never resolves (no such
   shipped symbol in the PTR/Forever caches checked; **UNKNOWN** for caches
   not checked). Shipped Lua/XML defines the header
   (`Blizzard_QuestObjectiveTracker.xml:26`,
   `Blizzard_ObjectiveTrackerModule.xml` header template).
3. **Terminal-alpha forcing + `AddAnim:Stop()`** (header/Background/
   MinimizeButton = 1, Shine/Glow = 0 when expanded with contents).
   Profiles: PTR/Forever actively contradicted shipped
   `PlayAddAnimation = self.AddAnim:Restart()`
   (`Blizzard_ObjectiveTrackerModule.lua:779-781`); inert on legacy.
   Shipped XML defines the animation and its finals
   (`Blizzard_ObjectiveTrackerModule.xml:63-70`: `setToFinalAlpha="true"`
   group; Background/MinimizeButton → 1, Glow/Shine → 0).
   The module template starts `hidden="true"` (`Module.xml:78`);
   `EndLayout` Shows a displayable module under an expanded container
   and Hides others (`Module.lua:201-217`), and calls
   `Header:PlayAddAnimation()` only on the not-displayed → displayed
   transition (`wasDisplayedLastLayout`, `Module.lua:173,210-211`).
   `EndLayout` shows the module; it does not independently show an
   independently hidden header. Missing backing system: generic
   AnimationGroup ticking/completion only.
4. **Header text source in the simulator.** Shipped text path:
   `Blizzard_QuestObjectiveTracker.lua:2`
   (`headerText = TRACKER_HEADER_QUESTS`) → `OnLoad`/`SetHeader`
   (`Blizzard_ObjectiveTrackerModule.lua:47-52,121-123`). The simulator's
   shipped-profile string table supplies `TRACKER_HEADER_QUESTS = "Quests"`
   (`crates/sim-system/src/lua_api/globals/strings/string_data/more_strings.rs:531`).
   This proves the simulator's value, not its native source (see Q29).
   Shipped Lua does not repair externally corrupted text on `UpdateAll`
   (VERIFIED at Lua level); the retired repair was invented behaviour.
5. **Text colour.** Colour comes from shipped font XML
   (`ObjectiveTrackerHeaderFont` → `NORMAL_FONT_COLOR`,
   `Blizzard_ObjectiveTrackerFonts.xml:210-218`).
6. **Three mixin wrappers** (`ObjectiveTrackerContainerMixin.Update`,
   `ObjectiveTrackerModuleHeaderMixin.PlayAddAnimation`,
   `ObjectiveTrackerModuleMixin.EndLayout`) + install-time `ensure` call.
   Methods are shipped-defined; wrappers were workaround-only. The collapsed
   guard read the non-native `module.collapsed` field; shipped state is
   `isCollapsed`/`IsCollapsed()` (`Module.lua:30,479-492`).

## (b) Native findings (clean-room session, limited scope)

- **Q28 (AnimationGroup, Retail 70688 and Forever 70707, VERIFIED unless
  marked):** on forward play the completing tick writes the final alpha
  (`Apply(1.0)` → `toAlpha`); `setToFinalAlpha` gating the write is
  **INFERRED** absent in the traced code, and whether something above it
  suppresses the final write when `setToFinalAlpha=false` is **UNKNOWN**.
  Restart = Stop + Play, with no synchronous alpha write; Stop leaves the
  current alpha and never restores a pre-group alpha. Whether an `OnHide`
  dispatcher outside the traced code calls Stop is **UNKNOWN**.
- **Q29 (`TRACKER_HEADER_QUESTS`):** VERIFIED absent natively in the four
  searched images (Retail 70688, Forever 70707, PTR, Mists 5.5.4). Its
  origin in Lua or GlobalStrings data is **INFERRED**. Its native enUS
  value is **UNKNOWN** from the binaries; take it from shipped Lua or
  GlobalStrings source.
- **Q30 (native header handling):** VERIFIED **within the searched scope**
  that no native C code writes the ObjectiveTracker header's alpha, Show
  state or text. vtable-only or computed paths beyond that scope are
  **UNKNOWN**.
- **Q31 (classic builds):** Mists 5.5.4 has the same native shape (no
  `QuestObjectiveTracker`, no `TRACKER_HEADER_QUESTS`; it references
  `EditModeObjectiveTrackerSetting`, **INFERRED** as a descriptor). Other
  classic builds are **UNKNOWN**.

## (c) Test selectors exercised

- `tests/objective_tracker_quest_header_retire.rs` (optional-tests,
  Retail/PTR/Forever): normal Game startup with seeded watched quests.
  `quest_header_settles_visible_after_normal_startup` samples the XML
  group before the startup events (AddAnim stopped, not done, progress 0;
  the module is attached to `ObjectiveTrackerFrame` only after the events),
  then after the startup events and one layout tick, before settlement,
  requires `AddAnim` playing, at least one `usedBlocks` entry with
  `block:IsVisible()`, and Background/MinimizeButton/Shine/Glow alphas
  differing from their settled endpoints (1/1/0/0), so a no-op alpha
  writer fails while playback still advances, then after the startup
  settle requires the group finished (not playing,
  done, progress 1 — a stopped group keeps progress 0, so completion is
  distinguished from `Stop()`), the settled block still visible, header and
  text visibility, `Header:GetAlpha() == 1` and readable effective text
  alpha (`Text:GetEffectiveAlpha() > 0`, which includes every ancestor),
  and Background/MinimizeButton = 1
  and Shine/Glow = 0. Constant `IsPlaying()`/`IsDone()`/`GetProgress()`
  answers fail the stopped/playing/finished observations. `collapsed_quest_module_hides_contents_after_layout`
  clicks the shipped MinimizeButton `OnClick` and checks `IsCollapsed()`,
  hidden contents and shown module/header after layout (preservation).
  `empty_quest_module_hides_after_layout` removes every quest watch
  through `C_QuestLog` and checks the module/header hide after layout
  (INFERRED: stops at `EndLayout`; no independent RED for the empty case).
- `tests/objective_tracker_tree.rs`
  `objective_tracker_quest_module_header_recovers_after_runtime_corruption`
  (registered as a libtest on PTR/Forever only, the profiles where the
  deleted repair was enabled; Retail also selects `QuestObjectiveTracker`
  but had the repair disabled):
  asserts shipped no-repair behaviour after a required manager `UpdateAll`
  (preservation). Retail keeps the prefork case, which returns early.
- Animation primitive regression checks (`animation_*`, vertex-color)
  run at this head; no primitive change was made. Earlier receipts at
  `156a7abe00` (`rw101-retail-anim-regress{1,2}`, slot 0) are superseded by
  the head runs cited in the 101c report.

## Per-profile verdict

| Profile | Verdict |
|---|---|
| Retail | Already disabled pre-lane; file deleted. |
| PTR | Delete patch; shipped Lua owns header (camelot Override defines only `CanShowTimerBar`/`GetQuestTagText`). |
| Forever (wowforever) | Same as PTR. |
| Mists / Wrath / Era / Anniversary | No `Blizzard_ObjectiveTracker`/`QuestObjectiveTracker` in the checked caches (legacy WatchFrame/QuestWatchFrame instead); patch was inert, deleted. Era/Anniversary keep base behaviour. |

## Supersedes

`docs/specs/retail-objective-tracker-animation.md` ("other profiles retain
their existing workaround") — superseded by this spec for PTR/Forever and
legacy deletion.
