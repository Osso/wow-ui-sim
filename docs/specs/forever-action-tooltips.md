# Forever placed action tooltips

- VERIFIED: Forever `Blizzard_ActionBar/Shared/ActionButton.lua:1114–1128,1441–1452,1575–1585` uses normal placement and `GameTooltip:SetAction`. The template binds the original hover and receive callbacks (`Mainline/ActionButtonTemplate.xml:180–182`). `TooltipInfoDocumentation.lua:27` declares GetAction, and `TooltipInfoSharedDocumentation.lua:121` declares the Macro tooltip data type.
- INFERRED: Direct spell and existing mount lookup retain their behavior. A placed macro with an explicit `#showtooltip` spell name resolves that spell from the active catalogue; a plain macro displays its supplied name. A placed companion resolves its GUID through the existing companion tooltip producer.
- UNKNOWN: Native macro conditionals, empty directives, and exact plain macro/companion tooltip lines.
