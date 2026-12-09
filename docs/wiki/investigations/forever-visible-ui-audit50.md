# Forever mail, currency selection, and unit-frame refresh

Audit 50 exercised the original UI. The simulator changes are **INFERRED** from the stock consumers and the simulator state transitions. Native answers are pending under R88h248.

## Original routes

| Route | VERIFIED consumer | INFERRED simulator boundary |
| --- | --- | --- |
| Send Mail Cancel | `Blizzard_MailFrame.toc:5–8` selects Game/Mainline. `MailFrame.xml:812–821,890–894` closes the panel and binds its hide handler. `MailFrame.lua:49–57,1290–1310` closes mail and reads draft items. | Remove attachments from outgoing escrow at close. Return them to the carried bags, or keep them separate from outgoing mail until a later mailbox opening can return them. Switching tabs does not close the mailbox. |
| Currency header | `Blizzard_TokenUI.toc:4–7` selects the Camelot implementation. `Camelot/Blizzard_TokenUI.lua:22–38,65–67,136–161,394–405,496–537` uses name for highlight and display index for details. | Rebase the panel selection by list row key as the header mutates the displayed projection. Do not change how other consumers resolve list indices. |
| Party promotion | `Blizzard_ChatFrameBase.toc:14,19,32,39` selects the shared command and edit box. `Shared/SlashCommands.lua:878–880` calls `C_PartyInfo.PromoteToLeader`. `Blizzard_UnitFrame.toc:38–45` selects the Mainline family handler at `Mainline/PartyMemberFrame.lua:386,522–537,650–656`. | Dispatch `PARTY_LEADER_CHANGED` after a changed leader is visible to group queries. The native order relative to other events is **UNKNOWN**. |
| Target portrait | `Blizzard_UnitFrame.toc:46–57` selects the Mainline family handler at `Mainline/TargetFrame.lua:104–107,218–221,385–430`. | Dispatch `UNIT_CLASSIFICATION_CHANGED` for `target` after the host supplies a different classification, without changing the target identity. Natural native triggers are **UNKNOWN**. |

**VERIFIED declarations:** Forever `Blizzard_APIDocumentationGenerated/CurrencyInfoDocumentation.lua:52,297`, `PartyInfoDocumentation.lua:507,782`, and `UnitDocumentation.lua:4159`. The lane changes existing behavior; it does not publish API names.

## Sources

- [Exact original-consumer cases](../../../tests/fixtures/forever_ui_50/cases.rs) — two fixtures per route.
- [Mail contract](../../specs/mail-draft-attachment-swap.md) and [currency contract](../../specs/currency-displayed-indices.md).

## See Also

- [[consumer-selection-and-red-proof]] — how to distinguish original consumers from simulator producer and native evidence.
