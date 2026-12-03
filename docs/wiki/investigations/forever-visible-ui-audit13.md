# Forever visible UI audit 13

VERIFIED: the pinned 70707 original consumers expose five independent simulator failures. VERIFIED: the five exact simulator consumer tests pass on code SHA `42166774ef6c5298c517d3e4a278bd4d876f4593`; native server behavior remains UNKNOWN.

## Consumer boundaries

| Original consumer | Producer finding |
|---|---|
| `Blizzard_MailFrame/MailFrame.lua:1526–1699` | VERIFIED: the original Open All mixin registers the documented cancellation event and waits for the command query, which were not published. INFERRED: retrieval pending state lasts through synchronous command notifications. |
| `Blizzard_UIPanels_Game/Mainline/ContainerFrame.lua:1781–1812` | VERIFIED: the pre-fix modifier query ignored button components and the socket entry was Retail-only. INFERRED: callback button context determines `SHIFT-BUTTON1` versus `SHIFT-BUTTON2`; chat link consumption precedes split. VERIFIED: the right-button route exposed the missing `GetSkillLineForGear`; a modeled profession item query repairs that path. |
| `Blizzard_UIPanels_Game/Mainline/GroupLootFrame.lua:45–48,149–167` | VERIFIED: refresh clears the original roll cards and uses the documented duration for replacement timer maxima. INFERRED: this is the supplied original duration, not the current remaining time. |
| `Blizzard_FrameXML/Mainline/NavigationBar.lua:77–130,288–312` | VERIFIED: public runtime frame creation previously omitted initial OnShow except with explicit options. The original navigation template installs the menu generator in OnShow. INFERRED: visible public instances require initial OnShow after template initialization. VERIFIED: the original public `OpenMenu()` shows and selects two distinct zone rows; `Button:Click` does not execute the intrinsic mouse-down route. |
| `Blizzard_UnitPopup/Mainline/UnitPopupButtons.lua:632–815` | VERIFIED: the original selector reads the party method and threshold; Forever returned a constant Group method and omitted the threshold and opt-out globals. INFERRED: the shared loot method state should be used instead. VERIFIED: the complete menu also requires `C_PvP.IsWarModeActive`, now reading the supplied active state. |

## Sources

- [Forever Open All contract](../../specs/forever-mail-open-all.md)
- [Forever bag modified clicks](../../specs/forever-bag-modified-click.md)
- [Forever loot roll refresh](../../specs/forever-loot-roll-refresh.md)
- [Forever dynamic template initial visibility](../../specs/forever-dynamic-template-onshow.md)
- [Forever party loot popup](../../specs/forever-party-loot-popup.md)

## See Also

- [[xml-template-system]] — runtime initialization and XML lifecycle.
- [[consumer-selection-and-red-proof]] — selected original consumer evidence.
