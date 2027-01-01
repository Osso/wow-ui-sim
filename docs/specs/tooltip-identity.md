# Tooltip payload identity

`C_TooltipInfo` payloads preserve the identity supplied by modeled action, spell and item sources. Existing builders live in `src/lua_api/globals/missing_surface/tooltip_info/`; native `TooltipUtil.GetDisplayedSpell` reads the primary payload's `id` before calling `C_Spell.GetSpellName`.

## What it must do

- [x] Preserve spell ID 45524 through action slot 5 and direct/link spell getters even when local spell metadata is absent; retain known spell 19750 identity and existing empty-action behavior.
- [x] Preserve item 6948, modeled toy 166779 and mount spell 23338 identities without changing their existing text.
- [x] Run an actual ActionButton5 `OnEnter` through Blizzard TooltipDataHandler and a Clicked-style spell postcall: `GetSpell()` returns ID 45524, the callback appends its binding line, and no callback error is recorded.
- [ ] Unit-link lookup and malformed-link result shapes follow the [R82 hyperlink boundary](tooltip-hyperlink.md): do not invent rows for native-UNKNOWN lookup paths. Known item/spell links retain their typed payloads.

- [x] Resolve active raid aliases with the same modeled roster order as `UnitGUID`. For the local player alias and peer aliases, `GetUnit` must preserve the name, identity and existing tooltip lines. Inactive or out-of-range raid aliases must not invent a tooltip. Shared Retail/Forever behavior is INFERRED from the modeled group aliases. Both pins declare `GetUnit` in `TooltipInfoDocumentation.lua:1181`.
- [ ] On Retail, PTR and Forever, the name line of `GetUnit` data has `unitToken`, the token of the request, so the stock `TooltipDataRules.UnitName` gives the name the color of `GameTooltip_UnitColor`. INFERRED from that stock rule.
- [ ] On Retail, PTR and Forever, `GetUnit` data has `healthGUID`, the GUID of the unit, so the stock `TooltipDataRules.HealthBar` shows `GameTooltipStatusBar` with the health of the unit until the tooltip hides. **VERIFIED** (clean room answer 339): each existing unit has it, dead or alive, with the value of `guid`.
- [ ] On Mists (**VERIFIED**, clean room answer 339), Era, Anniversary and Wrath (**INFERRED**), the client drives the global StatusBar `<tooltip name>StatusBar`. It looks the bar up once, when it makes the tooltip; a tooltip without that bar gives no error. `SetUnit` clears the lines, sets the bar to 0..maximum health and then to the health (raw values), shows it, adds the lines, runs `OnTooltipSetUnit` and shows the tooltip. A dead unit has an empty, shown bar.
- [ ] The bar follows the unit of `SetUnit`: a change of its health sets range and value and neither shows nor hides the bar. `ClearLines` ends this and hides the bar, and so do `SetOwner`, `Hide` (not on Wrath) and each setter that clears. A visible bar runs `OnHide` before `OnTooltipCleared`; a clear without a unit leaves the bar. A new maximum and the health run the scripts of [StatusBar](statusbar-value-callback.md). **VERIFIED** on Mists (clean room answer 343, part 3), **INFERRED** on the others.
- [ ] `SetOwner` leaves no unit on every client. On Mists it clears the tooltip (**VERIFIED**, clean room answer 339). On Retail, PTR and Forever this is **INFERRED**, and no stock file reads the unit between `SetOwner` and the next setter: there `GameTooltipDataMixin:GetUnit` (`Blizzard_GameTooltip/Mainline/GameTooltip.lua:1035`) hides the native method and reads the Lua tooltip data, which `ClearHandlerInfo` removes in `OnTooltipCleared` (`GameTooltip.xml:139`). The one stock caller, `Blizzard_PTRFeedback_Tooltips.lua:105`, runs in the post call of the unit setter (`:120`); the PTR file `GameTooltipWoWHackAuras.lua:26` reads the same Lua data.
- [ ] `GameTooltip:IsUnit(unit)` on Wrath, Mists, Era and Anniversary is true while the tooltip shows the unit of the token, false for another unit, an unknown token and a tooltip without a unit. INFERRED: the stock `OnTooltipSetUnit` handler (`Classic/GameTooltip.lua:499`, Wrath `GameTooltip.xml:16`) asks it for `mouseover`. The wowless lists of Retail, PTR and Forever do not have it.

## How it works

- [Lua API architecture](../lua-api.md)
- [Lua error reporting](lua-error-reporting.md)

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/builders.rs` — construct identified payloads and populate known items.
- `src/lua_api/globals/missing_surface/tooltip_info/spell.rs` — retain spell identity independently of metadata; identify modeled toy and mount payloads.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs` — action/direct getters; hyperlink parsing delegates to the [R82 dispatcher](tooltip-hyperlink.md).
- `src/lua_api/frame/methods/widgets/tooltip/health_bar.rs` — health bar of the Classic clients.
- `src/lua_api/globals/missing_surface/tooltip_info/unit.rs` — direct unit tooltip lines, not hyperlink GUID lookup.

## Tests asserting this spec

- `tests/tooltip_item_sources.rs` — supplied spell identity, known item/toy/mount identity, aliases and no-fabricated-row preservation for unmodelled links.
- `tests/forever_visible_ui_16.rs` — original compact raid frame hover for two distinct member identities.
- `tests/tooltip_hover.rs` — native ActionButton OnEnter and TooltipDataHandler postcall boundary; health bar of a unit tooltip.
- `tests/tooltip_is_unit.rs` — `IsUnit` and a hook after the stock unit handler.
- `tests/tooltip_health_bar.rs` — native health bar of the Classic clients.

## Known gaps (current cycle)

Targeted RED at `4f62f6f93` reproduced all three new cases, including `TooltipUtil.lua:29` calling `GetSpellName(nil)` during ActionButton5 OnEnter (`/tmp/pi-tooltip-identity-red.*`). At `ec95f51f2`, the native hover/postcall and item/toy/mount cases passed; the combined run failed because the direct-source fixture passed a bare string where the hyperlink getter expected hyperlink syntax. The corrected fixture at `b5ee0a180` passes separately (`/tmp/pi-tooltip-identity-links-green.*`). Together these retained runs prove three cases; the first combined run is not an all-green result. Independent checks and full-scene verification remain with the parent integration task.

## Out of scope

This correction does not populate missing spell metadata, change strict spell API validation, change unknown item existence behavior, infer unmodeled NPC names or GUIDs, patch addon/vendor handlers, or correct unit-frame ordering. Spell 45524's name/icon coverage remains a separate data-model concern.
