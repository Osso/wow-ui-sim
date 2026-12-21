# Lua API

The Lua API layer bridges Lua addon code with the Rust simulation engine. It provides WoW-compatible globals, 300+ frame methods, C_* namespaces, and a timer system — all backed by `WowLuaEnv` and `SimState`.



## Tooltip data and merchant cursor presentation

The [Retail PerformanceBar query system](performance-bar-queries.md) records the native `GetAvailableBandwidth` and `GetProtocolTypes` contracts, the **INFERRED (simulator mapping)** empty-default input, and the unknown live-state boundary.

### GameTooltip minimum width and FontString pairs

[GameTooltip methods](../../specs/game-tooltip-methods.md) records R88n.7 for Retail 12.1.5.70688. **VERIFIED (R88n.7):** Retail `GetMinimumWidth` uses `Usage: local width, forced = self:GetMinimumWidth()` and returns the stored width number followed by the stored forced boolean; constructor defaults are `0` and `false`. **VERIFIED (simulator source):** `SetMinimumWidth` stores both fields, and `TooltipData::row_wraps`, `double_column_reservation` and `select_content_width` already read the forced flag.

**VERIFIED (simulator history, `b6a107994`):** `ACTIVE` selects the new Retail path; PTR, Forever, Mists and Wrath keep their pre-lane getter and `AddFontStrings` behavior. This preserves simulator behavior and does not claim native parity for those profiles. The API test module is optional, Retail 12.1.5-only, and requires `forbidden-aspects`.

**VERIFIED (R88n.7):** Retail `AddFontStrings` uses `Usage: self:AddFontStrings(leftFontString, rightFontString)`, returns zero values, validates two FontStrings, appends a pair, resizes line-state and numeric storage, zeroes new numeric entries, clears the new marker and resets the progress count. **VERIFIED (simulator source):** the pair is stored separately from `NumLines`; the simulator represents native pointers as widget IDs, line markers as booleans and numeric slots as `f64`. **INFERRED (simulator retention):** `ClearLines`/Hide retain these fields and `CopyTooltip` copies them. R88n.7 does not establish later pointer lifetime or copy behavior.

**VERIFIED (R88n.7 and simulator permission model):** the Retail path checks `ChangeParent`, the six listed inherited aspects and `RemoveSecretAspects` before storage. **UNKNOWN (simulator parity):** the saved-call secret-state transition is not represented. **VERIFIED (R88n.7), UNKNOWN (simulator parity):** getter conditional result secrecy and diagnostic/access-state effects remain unmodeled. R88n.7 does not identify the checked secret-aspect name or ordinary-call state predicate, and the Lua VM's taint/access state is not evidence for that predicate.

**VERIFIED (Retail cache and TOC):** `Blizzard_SharedXML.toc:154` selects `SharedTooltipTemplates.lua`; `GameTooltip_InsertFrame` compares `GetMinimumWidth()` in scalar context at line 213. It observes only the first return, so the selector is PRESERVATION, not a RED test for getter arity. **VERIFIED (Retail AddOns cache search):** `AddFontStrings` appears only in the generated API declaration at `Blizzard_APIDocumentationGenerated/FrameAPITooltipDocumentation.lua:10`; no original Lua caller was found. The direct API test remains the producer proof.

The [PvP talent tooltip contract](../../specs/tooltip-pvp-talent.md) owns the `GetPvpTalent` catalog inputs and native UNKNOWNs. **VERIFIED:** the [generated catalog provenance](../../../data/pvp-talents/retail-12.1.5.70783/provenance.json) records installed Retail build 12.1.5.70783; this does not establish parity with the selected 12.1.5.70575 runtime pin. VERIFIED: R73 annotation tests drive the original slot hover for level-lock/selection and original list-template hover for unselected candidates; the panel harness opens the list but does not realize virtualized rows. Slot records take documented fields and supplied values; selected IDs share the active group. Permission and opaque eligibility/grant outcomes remain host-supplied; absent inputs preserve neutral output. UNKNOWN: progression, talent/GUID restriction, indirect Flags reads, final player-state helper and inspect internals remain unmodelled.

**VERIFIED (Forever 1.60.1.70707, R88n.8):** `GetPvpTalent` is declared at `TooltipInfoDocumentation.lua:726-743`; its required signed-32 ID and optional truthy `isInspect` input are accepted, and a missing `PvpTalent` record returns zero values. The simulator does not publish Retail catalog rows on Forever. **INFERRED:** the native indexed block is current local-player PvP selection; no populated Forever player-state mapping is implemented.

The [R80 item tooltip contract](../../specs/tooltip-item-r80.md) separates VERIFIED native helper evidence from the UNKNOWN ordinary item-mod amount producer. Item builders omit unsupplied stats and use ordered final amounts from `SimState.item_tooltip_inputs`, keyed by item ID and resolved level. Optional identity/status fields remain top-level. The old level/slot/class estimate is removed; native line ordering and retained stat type/color are not claimed as verified.

[Spell tooltip composition](../../specs/tooltip-spell-composition.md) owns the R81 outer-row contract. VERIFIED by source inspection: host inputs in `src/c_api/spell_tooltip.rs` replace the fixed cooldown, aura-duration and slot-key recipes; cost and cast inputs no longer come from guessed spell tables. The shared producer keeps the existing title/description behavior, resolves direct overrides, and gives spell links their own cast context without suppressing cost/range. Native evidence is partial Retail 70688; selected Retail 70575 and other profiles are not native-output certifications. UNKNOWN helper formulas, Azerite gates and later rows stay host-supplied or unmodelled. Tests and source citations are recorded in the private lane report.

[Retail currency tooltips](../../specs/tooltip-currency.md) own the R84/R84b row and input contract. Retail by-ID, quest, loot and currency-link consumers share `c_api::c_tooltip_info_currency::build_currency_tooltip`; quest-source results and display inputs are supplied rather than inferred. The shared line builder can remap a verified type-0 row to 41 when placeholder colors collide, so the currency producer restores the verified row type. Resolver misses, conditional error rows, balance formulas and runtime number-format mode remain UNKNOWN.

[Bag-child tooltips](../../specs/tooltip-bag-child.md) compose bag state with
source-derived child-equipment rows and the existing item builder on
Retail/PTR/Forever. The item generator includes child IDs automatically; absent
pinned ItemSparse rows remain explicit catalog misses. Native selector parity
and miss arity are not claimed.
[Modified-appearance tooltips](../../specs/tooltip-appearance-item.md) reuse the
existing Retail/PTR source model and shared item-link parser. **VERIFIED (Forever
1.60.1.70707, R88n.8):** the getter is registered, accepts the signed-32 numeric
reader, and returns zero values on a missing `ItemModifiedAppearance` record.
Forever lacks that source model, so populated appearance selection is
**PRESERVATION**, not producer RED.

[Outfit tooltips](../../specs/tooltip-outfit.md) register `GetOutfit` on Forever
and reuse the title builder. **VERIFIED (R88n.8):** ID zero returns no values;
a nonzero ID with no saved-name record returns one TooltipData table with an
empty name. **VERIFIED (selected consumer):** the Forever Camelot
`Blizzard_PlayerSpells.toc:31-34` selects the SpellBook template and item XML;
`Blizzard_SpellBookItem.lua:877-888` calls `SetOutfit`, and
`TooltipDataHandler.lua:603` maps it to `GetOutfit`. The optional test loads this
profile-selected closure and invokes the original method. This consumer result is
**PRESERVATION** because only the missing-name path is modeled. **INFERRED:** the producer maps the native saved-name record to the existing
shared `SimState.transmog_outfit_catalog` entries. No test asserts a populated tooltip; native
player association, writers and update events remain UNKNOWN.

[Merchant-cost tooltips](../../specs/tooltip-merchant-cost-item.md) reuse the
Retail extended-cost producer on Forever. **VERIFIED (R88n.8):** missing offer,
`ItemExtendedCost`, or eligible cost returns zero values; selection scans
`ItemSparse`/`Item` data. The simulator does not model separate merchant
availability/filter inputs, so that selection gate remains **UNKNOWN**.
[Totem tooltips](../../specs/tooltip-totem.md) use stored names and the WM94
wrapping-clock/rate pipeline, with one named nearest-even emulation seam and
native-duration unit thresholds. They do not use spell tooltip composition.


[Round 7 tooltip getters](../../specs/tooltip-r7-getters.md) record Retail 70688 and Forever 70707 registration for all eleven names, with PTR 70668 registration only for the two Azerite Essence getters. **VERIFIED (Retail 12.1.5.70688, R88n.1):** `GetQuestLogSpecialItem` and `GetQuestPartyProgress` return exactly zero Lua values on missing-source and failed-producer paths. Their argument readers retain the Round 7 signed, optional flag, byte-slot, GUID, and secret-input rules. **VERIFIED (simulator code):** Retail `GetQuestPartyProgress` serializes only explicit host snapshots through the shared tooltip builder; the input is empty by default and does not derive party or objective state. **UNKNOWN:** the native progress-tree writer, active-player classification, getter-specific shared-serializer parity, and native return arity for a successful query that produces no rows. The simulator returns zero values when its supplied snapshot emits no rows. **VERIFIED (simulator code):** Retail `GetQuestLogSpecialItem` uses separate empty-by-default inputs for quest-index request context, cache-record primary/candidate IDs, and the selected inventory object. It checks the selected object against those IDs and the current bag slot before using the shared item builder. **UNKNOWN:** native cache/inventory writers, candidate predicates, owner-GUID context, and getter-specific item-line parity.



**VERIFIED (simulator):** Azerite selection uses supplied current-rank and active-slot state. An owned bag-item GUID without runeforge power/modifier arguments reaches the shared item builder and publishes its supplied displayed level. The rank-to-spell catalogue, LFG reward-group input, and recipe-rank chains remain unavailable.

**VERIFIED (Retail 12.1.5.70688; R88n.1/.4/.4a and R88o.2 q1):** a missing or unresolved item-interaction selection returns zero values; a resolved unsupported kind returns one table containing only an empty `lines` field; kinds 2 and 4 select cleansing and conversion producers; cleansing uses TooltipData type 20 and ID 0. For conversion output ID 0, q1 establishes one table with `lines` and incremented `dataInstanceID`, no top-level `id` or `type`, and a conditional type-41 retrieving-item line. Its color uses the named `ERROR_COLOR` or magenta default and publishes normalized RGB without alpha. **INFERRED (simulator input):** the empty-by-default `item_interaction_tooltip_input` holds the selected object, kind, and host-supplied predicate/output values. The q4 local lifecycle updates the selected object read here. **UNKNOWN:** complete external selection routes, successful kind-2/4 payloads, and predicate backing. The original Retail ItemInteraction UI dispatches through `GameTooltip:SetItemInteractionItem` and the selected TooltipDataHandler; pinned PTR and Forever files declare the API, but q4 semantics are proved only for Retail. The current counter value, localized words, and named color are not fixed by this branch.

### Pending item lifecycle (R88o.2 q4)

**VERIFIED (Retail 12.1.5.70688):** `SetPendingItem` treats missing or nil as an absent replacement, parses a present `ItemLocation` before mutation, raises on a parse error, and returns one Boolean on the proved normal path. The same-object pointer path returns true before lock release, predicates, events, or cursor clear. Other paths release and clear the old selection first; acceptance stores and locks the new object, requests `ITEM_INTERACTION_ITEM_SELECTION_UPDATED` with it, then clears the cursor. Rejection and absence request the event with nil and do not clear the cursor. `ClearPendingItem` uses the absent path without resetting IDs; `InitializeFrame` clears only the selected object; `Reset` also sets the selection ID to -1 and clears the record ID. `CloseUI` uses selector 44 and does not directly clear selection or request the item event.

**VERIFIED (Retail R88o.2 q4; PlayerInteractionManagerDocumentation.lua:95–103):** an active matching close requests `PLAYER_INTERACTION_MANAGER_FRAME_HIDE` with type 44 after any installed primary close callback. Whether another callback clears selection is UNKNOWN. **VERIFIED (simulator source):** the local methods update the same `item_interaction_tooltip_input` read by `GetItemInteractionItem`; present invalid or unresolved locations raise the Usage error without changing selection.

**VERIFIED (Retail 12.1.5.70688, R88s.s1; simulator source):** pending parsing accepts ordinary ItemLocation-shaped tables without checking mixin identity. It accepts numeric-like number/string fields, truncates toward zero after finite signed-32 validation, and selects numeric-like `equipmentSlotIndex` before bag fields. Bag IDs 0 and 1–16 use backpack/container bounds; -2/-3 map slots 1–5 to equipment 101–105; -4 through -2147483647 map positive slots directly to player-inventory entries; and 6–11 map slots 1–5 to container slots 101–105. Bag -1 and `i32::MIN` do not resolve. **VERIFIED (simulator source):** the same R88s reader serves `C_ItemInteraction` and `C_ItemUpgrade`; reuse by item-upgrade APIs is simulator policy, not separate native proof. Malformed upgrade locations keep their argument error, while well-formed unavailable locations return `false` from `CanUpgradeItem`.

**INFERRED (simulator representation):** equipment and negative player-inventory forms use `PlayerState.present` as a proxy for native inventory-object availability. R88s.s1 verifies that equipment resolution needs a player, but it does not establish this field's identity with the native object; no equivalent presence gate is inferred for backpack ID 0. **VERIFIED (simulator tests of the INFERRED policy):** one equipment case and one negative-bag case set `PlayerState.present=false` and check the Usage error and unchanged selection, lock, event, and cursor state; these checks do not establish native field identity.

**SIMULATOR UNKNOWN INPUT POLICY:** `R88sInventoryInputs` carries the optional inventory count, inventory mode, and special equipment-slot availability. No producer supplies them. A missing required value stays UNKNOWN and rejects the dependent location; the shared reader applies supplied availability to mapped special slots 64–69 and 101–105 when mode is active. Equipment map presence is not proof of native count or availability. Backpack resolution checks both `BagInfo.num_slots` and the supplied inventory count; positive containers use `BagInfo.num_slots`. The parser does not reuse `purchase_inputs.inventory_count`, which belongs to another `C_Container` contract. Predicate observations remain explicit host inputs and reject by default when absent.

**INFERRED (registration flags):** q4 does not state publication flags, so the code keeps the existing static registration pattern. **VERIFIED (pinned PTR/Forever cache):** both generated API docs declare the lifecycle methods and their shared bare LoadOnDemand UI contains the original callers. **INFERRED (PTR/Forever behavior):** the selected consumer supports separate `ACTIVE` gates; q4 native lifecycle behavior is not proved on those profiles.

**VERIFIED (R88n.4b, R88o.2 q2/q3):** a native active-player item-update path reaches separate item-interaction and keystone writers, but complete external routes remain UNKNOWN. `SlotKeystone` reads the shared cursor item, skips cursor clear on a failed first item lookup, clears before deeper validation, stores selected state before the item-data query, requests the slotted event on a terminal no-row callback, and returns zero Lua values on the proved normal paths. `RemoveKeystone` returns one Boolean and clears selected state for a nonempty selected GUID regardless of cursor-stage success; its cursor helper has a zero/nonzero GUID-category guard and no explicit selection unlock. These local traces do not prove external triggers or full cursor/resource effects.

**VERIFIED (simulator source):** the selected GUID, final cleansing rows, conversion output, and object kind use one empty-by-default host input; the possession spell ID starts empty and the Retail local writer updates it through host/admin entry points; external triggers remain UNKNOWN (R88o.2-q5). `HasSlottedKeystone` checks only `KeystoneState.selected_guid`; `GetSlottedKeystone` uses that same GUID. `SlotKeystone` checks the supplied item class/subclass, modifier kind 17, static challenge-map record and supplied current-map selector before storing selection or requesting the slotted event. A missing modifier uses key zero; a missing record or map mismatch rejects the candidate and clears its selection-lock reason. The first item-record miss leaves the cursor alone; after a first hit, the cursor clears before context and map validation. Context/map rejection returns no Lua values and publishes no slotted event. **INFERRED (q2 cursor-input projection, commit `15751ad33`):** bag cursor fields stand for native owned-item GUID, source-container GUID and source slot. **INFERRED (selected-object cache, commit `4807a3a49`):** `selected_item_id` retains the resolved item for tooltip lookup after cursor clear. **INFERRED (R88o.2 q2/q3):** `PlayerState::present` proxies availability of the opaque native context; it does not establish that context's identity. **SIMULATOR GAP:** native error code 1013 is known, but its publication route and exact text are unknown; no error event or message is synthesized.

**VERIFIED (simulator source):** `RemoveKeystone` checks the optional host-supplied cursor permission result and context before clearing the previous cursor. Its guard flow uses a zero/nonzero category result, then the Boolean result and selected-state clear follow the staging attempt. **INFERRED (simulator representation):** three separate helpers interpret the textual GUID prefix (`"0-…"` means category zero), project a selected bag location to cursor origin, and choose a one-item stack count. These projections do not claim native GUID string formatting, associated-GUID identity, cursor source mode or stack count. A zero category clears the previous cursor but does not stage an item; a nonzero category can stage the selected bag item through the existing `CursorInfo::Item` model. The native associated GUID, item-data/resource notifications, complete permission writers and later lock effects remain unmodeled; `RemoveKeystone` does not call the simulator's explicit-unlock `ClearKeystone` helper.

**VERIFIED (Retail 12.1.5.70688, R88n.4/.4a):** `GetSlottedKeystone` reads the selected GUID also used by `HasSlottedKeystone`, attempts an item-object lookup, then passes the resolved item ID and instance GUID to the shared item producer. Selection writes precede the item-data callback that requests `CHALLENGE_MODE_KEYSTONE_SLOTTED`; the notification callback is not the selected-GUID writer. **VERIFIED (simulator source):** the getter uses the shared item builder, publishes the GUID, and returns no tooltip when the selected item cannot resolve. **VERIFIED (selected original consumer test):** ChallengesUI shows the selected item tooltip with its ID and GUID, then shows no tooltip after selection clears. **VERIFIED (simulator event-probe test):** the slotting notification callback sees the selected item data.

**VERIFIED (Retail 12.1.5.70688, R88z.z1):** `GetSlottedKeystone` adds type-0 rows in this keystone-relative order: title, power, optional resilient level, optional modifier heading, then available affix names by modifier slot. The title has `leftText`, `leftColor`, and `quality`, with no right-side fields. Modifier 17 selects the map record; if type 17 is absent, the lookup key is zero. A found record (including an empty name) uses `CHALLENGE_MODE_KEYSTONE_NAME`, while a confirmed missing record uses literal `%s` with `WEEKLY_REWARDS_MYTHIC_KEYSTONE`. Modifier 18 supplies power, with zero when absent. The resilient row requires matching active-player and item-associated GUIDs, follows the selected display-season floor rows, and appears only for a nonzero passing floor. Modifier types 19–22 use their first values; zero IDs are skipped, and the heading appears only when any ID is nonzero. Missing affix records omit only their name row; empty names and duplicate IDs remain in slot order. The name format is literal `  %s`. **VERIFIED (simulator source):** `KeystoneState.slotted_tooltip_input` starts empty. It accepts only host-supplied item class/subclass, map names or confirmed misses, player GUIDs, display-season floor rows, PlayerCondition results, and affix names. Existing selected-item modifier state supplies the modifier list. **VERIFIED (simulator source and selected consumer):** when type 17 is absent, a supplied key-zero map record selects its title, a confirmed miss uses the generic title, and an unsupplied key zero remains neutral. The selected title preserves `ItemInfo.quality`. **INFERRED (simulator color mapping):** qualities 4 and 7 yield different `leftColor` values. The simulator does not seed these values or model their native writers. **INFERRED (simulator):** it appends these rows after common item rows and reuses the shared item-name quality-color mapping; R88z proves only the relative keystone-row order and not the numeric quality-to-RGB mapping. **VERIFIED (Retail integration executable SHA `2b63b54928c6a545e8fba95e07e0193de77e212c28c31d161c4193c98443c2e4`):** nine contract cases pass through original `ChallengesKeystoneSlotMixin.OnEnter`; one separate test checks the INFERRED quality-color distinction. **VERIFIED (selector-specific RED):** eight single-defect producer mutations fail at their matching original-consumer assertions, including separate generic-title formatter and found-empty-name filter mutations; test source bytes match GREEN.

**VERIFIED (Retail 12.1.5.70688, R88n.4a):** `FOR_SPECIALIZATION`, `REQUIRES_SPECIALIZATION`, `FOR_OR_SPECIALIZATIONS`, and `REQUIRES_OR_SPECIALIZATIONS` belong to Azerite requirement formatting. R88n.4a does not connect them to `GetRecipeRankInfo`; the contract records the exact unresolved question. **VERIFIED (simulator source):** the recipe cache keeps an existing duplicate key and makes a new key queryable; it does not reproduce native cache nodes or display-vector counts.

**VERIFIED (pinned Retail source):** `Blizzard_APIDocumentationGenerated/TooltipInfoDocumentation.lua:976-983` declares `GetSlottedKeystone`; `Blizzard_ChallengesUI/Mainline/Blizzard_ChallengesUI.lua:747-752` calls `GameTooltip:SetSlottedKeystone` from the original hover, and `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua:599` maps that method to the getter. The optional selected test drives this original ChallengesUI method.

**VERIFIED (R88n.4a/.4 and R88o.2 q5):** possession output reads one shared spell ID, cooldown timing, and a number-display setting. The simulator does not supply the cooldown or number-display inputs. It models q4's local pending-item lifecycle; external triggers and any separate `CloseUI` cleanup remain UNKNOWN.

### Possession state writer (R88o.2-q5)

**VERIFIED (Retail 12.1.5.70688, R88o.2-q5):** the setter and accepted rescan paths write the shared possession spell ID before requesting `UPDATE_POSSESS_BAR`, and request it only when old and new IDs differ. An active-player update with either identity part nonzero resolves the object before rescanning; failed resolution preserves the current ID. Two zero identity parts write zero and request the event only when the old ID was nonzero. The rescan keeps the old ID when the object or candidate collection is absent, or when no candidate is accepted. It skips tested candidates, missing spells and empty effect lists; effects 2 and 6 accept directly, effect 236 requires a present identity type and both identity parts to match, and effects 28 or 51 require the classification record field to equal 3. The first accepted candidate wins.

**VERIFIED (simulator source):** Retail-only `A_Admin.SetPossessionObject`, `A_Admin.SetPossessionSpellID`, and `A_Admin.UpdatePossessionPlayer` are host/admin entry points. The object and ordered candidate inputs start absent; effect values, tested flags, candidate identity parts and classification fields are host-supplied. The spell catalog supplies only the spell-presence check. The public `C_TooltipInfo.GetPossession` getter continues to read the shared spell ID.

**INFERRED (R88o.2-q5:13009–13010, 13016; R88n.4a:12570–12571):** the native candidate collection belongs to current-player state and the active-player path resolves an object before rescanning. The simulator projects this with exact equality on both host-supplied identity parts. This does not prove native ownership metadata or object schema.

**UNKNOWN (R88o.2-q5):** external events, messages, packet names, candidate acquisition, and every upstream possession-update route remain untraced. The simulator does not invent them. Possession cooldown and number-display inputs remain unmodeled.

**VERIFIED (pinned Retail source):** `TooltipInfoDocumentation.lua:694` declares `GetPossession`; `PossessActionBar.lua:104` calls `GameTooltip:SetPossession`, which `TooltipDataHandler.lua:572` maps to `GetPossession`. `ActionBarController.lua:33,85-87` registers and consumes `UPDATE_POSSESS_BAR`. **VERIFIED (optional test source):** the test invokes the original `PossessButtonMixin.OnEnter` path and checks distinct backed spell IDs. **VERIFIED (optional Retail integration tests):** each of the five possession effect selectors asserts an absent input and distinguishes spell IDs 116 and 133; the event probe reads updated state through the original tooltip consumer.

### Selected keystone info

**VERIFIED (pinned Retail source):** `ChallengeModeInfoDocumentation.lua:264` declares `HasSlottedKeystone`; `SlotKeystone` and `RemoveKeystone` are declared at lines 314 and 291. `Blizzard_ChallengesUI.lua:747-751` checks the predicate before `GameTooltip:SetSlottedKeystone`. Its separate `OnKeystoneSlotted` handler calls `GetSlottedKeystoneInfo` at line 685. **VERIFIED (R88n.4c-q1):** `HasSlottedKeystone` checks only selected-GUID presence, ignores arguments, and returns one Boolean; true does not prove the separate item lookup succeeds.

**VERIFIED (R88o.2 q2/q3):** `SlotKeystone` clears the cursor before deeper validation, stores native mode/selected GUID/associated GUID in that order before the item-data query, and its callback requests `CHALLENGE_MODE_KEYSTONE_SLOTTED` even after terminal no-row. `RemoveKeystone` uses selected-GUID category zero/nonzero for its cursor-stage guard, then returns false for an empty GUID or true and clears the selected/associated GUID and mode for a nonempty GUID; it does not explicitly unlock the selection. **VERIFIED (simulator code):** `SlotKeystone` and `RemoveKeystone` update the state read by both selected tooltip and predicate; `CloseKeystoneFrame` only clears separate receptacle state. **INFERRED (simulator representation):** a selected item-ID cache keeps the resolved tooltip object available after the cursor clear.

**VERIFIED (optional Retail integration tests):** original consumers cover cleansing, conversion, possession-bar, ChallengesUI hover, and the complete `CHALLENGE_MODE_KEYSTONE_SLOTTED` event path for two selected keystones. The original frame shows each supplied map name, level, and affix IDs; level-four fixtures also assert visible supplied damage/health percentages. `RemoveKeystone` clears the selected state and the getter returns zero values. **VERIFIED (pinned declaration, Retail/PTR/Forever, `ChallengeModeInfoDocumentation.lua:194-208`):** `GetPowerLevelDamageHealthMod` takes a power level and may return two numbers; **VERIFIED (simulator test):** it returns only explicitly supplied rows and returns zero values for an unprovided level. **INFERRED (R88g9 (native evidence pending)):** its native calculation is represented only by host-supplied level-to-modifier pairs, with no guessed defaults. The Retail, PTR and Forever admin setter stores or clears those pairs. **INFERRED (R88g9 (native evidence pending)):** `GetSlottedKeystoneInfo` derives map, level and affix outputs from selected-item modifier IDs 17, 18 and 19–22, per its three-value pinned signature; the original event consumer now observes them. The selection tests do not assert q3 textual GUID category, staged count, or output cursor-origin projections. Native error code 1013 publication/text, associated GUID/mode, item-data/resource notifications, later lock effects, and complete external update/close/clear routes remain unmodeled or UNKNOWN.

### Azerite Essence tooltip selection (R88n.2)

**VERIFIED (Retail 12.1.5.70688, R88n.2):** `GetAzeriteEssence` requires the essence row plus exact selected-rank and rank-one rows, raises rank zero to one, and publishes TooltipData type 8 with the essence ID. An explicit rank bypasses current-rank selection. `GetAzeriteEssenceSlot` uses zero-based slots; slot zero keeps main and passive powers, while the other slots keep only passive power. The original Retail selectors are `Blizzard_AzeriteEssenceUI.lua:866-869,1256-1265` through `TooltipDataHandler.lua:564-565`.

**VERIFIED (Retail 12.1.5.70688, R88n.2):** the main block uses its rank-one description only when the essence is active in the major slot; otherwise it uses selected-rank actual text. The passive block uses its rank-one description whenever the essence is active in any slot; otherwise it uses selected-rank actual text.

**VERIFIED (Retail 12.1.5.70688, R88n.4):** a negative essence ID misses before builder construction. Omitted-rank essence/player/player-state checks and essence population failures occur after construction. Slot player/player-state misses occur before construction; slot population failures occur after it. The simulator follows these boundaries. Tests assert zero-result arity only; they do not assert counter values or native counter sequencing.

**VERIFIED (Retail 12.1.5.70688, R88p.p4):** the source-stage next rank is the original requested rank plus one using unsigned 32-bit arithmetic. Next rank four disables the stage; every other next rank requires an exact essence-and-rank row. At next rank one, an empty selected source omits `SOURCE` and its row; a nonempty source follows `SOURCE` and wraps. At other next ranks, the next-rank heading and source row remain, even when the source is empty; that empty row has type 0, empty `leftText`, and `wrapText=true`.

**VERIFIED (Retail 12.1.5.70688, R88p.p4):** higher-rank output order is the next-rank heading, source row, major-or-gray row when available, then minor row when allowed and available. The inline rows use type 5, wrap, and carry their `powerState`; gray omits the major inline heading. **VERIFIED (simulator source):** the producer uses its existing spell-description data and Azerite essence `unlocked` state. The slot getter omits this stage.

**VERIFIED (Retail 12.1.5.70688, R88p.p4):** no player or an empty second source field selects the first field; otherwise selector result zero selects the second field, and every nonzero result selects the first. **VERIFIED (simulator source):** the simulator accepts an explicit selector-result host input and uses the first field when it is absent. **INFERRED (70391 export):** the generated fields correspond to `SourceAlliance_lang` and `SourceHorde_lang`; the race-to-selector mapping is not implemented. **VERIFIED (repository data):** `RACE_DATA` stores faction labels, while the available 70783 `ChrRaces.csv` has only screen-data columns and is not the 70575 runtime pin.

**VERIFIED (generated catalog):** the 12.1.5.70391 catalog has 28 essence rows and 112 power rows, with no power rank above four. The gray branch needs a rank above four because next rank four disables the stage, so current catalog data cannot reach gray. No row is fabricated. **UNKNOWN (R88p.p4):** requirement-row expansion. See the [Round 7 contract](../../specs/tooltip-r7-getters.md#what-it-must-do) for test coverage and the remaining race-mapping limit.

See the [Round 7 contract](../../specs/tooltip-r7-getters.md#what-it-must-do) and the [consumer investigation](../investigations/consumer-selection-and-red-proof.md#retail-azerite-essence-tooltip-consumers) for the test scope and evidence boundaries.

### Other Round 7 getter notes

VERIFIED within simulator coverage: an owned bag-item GUID with no runeforge power/modifier arguments uses the shared item builder and publishes its supplied displayed level. LFG reward stores remain unavailable.

**VERIFIED (Retail 12.1.5.70688, R88n.4):** `GetRecipeRankInfo` follows supplied parent/successor records, checks spell-store presence, applies the qualitative rank threshold to description colors, and publishes top-level TooltipData type 17 with the requested recipe ID; 17 is not a line type. **INFERRED (simulator):** it passes text-line type 0 to the shared builder. **VERIFIED (R88n.4a):** native rebuild retains duplicate cache keys, inserts new keys, appends/counts/grows the display vector, and projects favorite/crafting-order flags before row copy. **VERIFIED (simulator):** the empty-by-default host cache models first-key retention and lookup only; it does not model the native vector or flags. **VERIFIED (R88n.4b):** the native clear routine has direct callers for trade-skill initialization and rebuild, and dirty state can reach rebuild. **INFERRED (simulator routes):** `OpenTradeSkill` and profession-spell redirection share an initialization helper that clears the host cache; changed recipe filters drain on `begin_tick`, which clears before `TRADE_SKILL_LIST_UPDATE` but does not rebuild rows. **INFERRED (presentation):** color globals and packed RGB, one-based ranks and comparison boundary, the `": "` label delimiter, `TRADESKILL_RANK_HEADER` and `TRADESKILL_NEXT_RANK_HEADER`, blank separators, source placement, `wrapText=true`, cycle handling, and missing-input failure predicates. **PRESERVATION:** zero-arity miss coverage does not establish producer selection; R88n.1 verifies failed-producer arity. Missing-parent/base-spell/color-global predicates are INFERRED. **UNKNOWN:** complete row semantics, upstream data acquisition, all external clear triggers, learned-status meaning and player/faction source lookup. See the [Round 7 tooltip contract](../../specs/tooltip-r7-getters.md).

For `C_Item.GetItemNumSockets`, VERIFIED: Retail/PTR/Forever reject a secret input from tainted execution and can read it from an untainted caller. UNKNOWN: the native publication helper's enable byte and mode do not establish whether the returned count receives a secret tag; the simulator does not claim that policy.

Retail/PTR supplied loot and buyback slots feed the existing item tooltip builder.
[The getter contract](../../specs/tooltip-loot-buyback.md) records the emulated
missing-slot seam and strict-index limitation.
Populated builder results receive per-Lua-state `dataInstanceID` counters;
zero-line misses retain their previous shape because WM82 leaves miss publication
unknown. Cross-call payload tests compare all content but not instance numbers.
[D56 serialization](../../specs/tooltip-data-serialization.md) copies markup without
synthetic segment arrays, publishes packed RGB without alpha and omits populated
zero IDs. The generic second-identity builder appends type-19 rows; no new
getter-specific eligibility is invented. `src/c_api/tooltip_data.rs` owns the
publication rules; widget presentation parses copied markup into internal runs.
Float-to-byte scenario conversion is explicitly emulated, while native miss
publication and complete ColorMixin contents remain unknown.

`CursorStorage` holds separate base/display selectors alongside held-content
storage. [Merchant presentation](../../specs/merchant-cursor-presentation.md) owns
the WM86 contract and unknown native gates, custom assets and listener timing.
Supplied repair capability is shared across profiles with its false scenario
default unchanged; the new presentation operations register only on Retail/PTR.
Original MerchantFrame buyback hover and the three presentation tests pass on
both profiles. The full PTR tooltip/library runs retain the same failures as
the source-matched master baseline; this is not a clean PTR startup claim.

### Retail TooltipData field boundary (R88n.4b)

**VERIFIED (Retail 12.1.5.70688, R88n.4b):** `repairCost` and battle-pet
fields are TooltipData-level; `price` and `maxPrice` belong on a type-11
`SellPrice` line. See the [serialization contract](../../specs/tooltip-data-serialization.md).
**VERIFIED (simulator):** the item catalog supplies `ItemInfo.sell_price` and generated optional item-flag and Item.csv classification fields. **INFERRED (simulator mapping):** stored catalog prices are used on the evidenced stored-price branches; calculated prices use an explicit host input and remain absent by default. Repair cost and battle-pet tooltip fields stay absent because those inputs are not modeled. See the [consumer investigation](../investigations/consumer-selection-and-red-proof.md#retail-tooltip-serializer-field-consumers)
for TOC selection, tests and the quest-cache/LFG seam boundaries.

### Retail SellPrice line (R88p.p1)

**VERIFIED (Retail 12.1.5.70688, R88aw):** supported item-ID, item/keystone hyperlink, ordinary bag-item, loot-roll, and merchant-offer requests pass mode 0. Only ordinary bag-item supplies an item-instance identity for status processing. Merchant offers set preview; item-link preview follows `hideVendorPrice`. Item-record masks 4096 (`Flags_1`), 524288 (`Flags_3`), and preview exception 32768 (`Flags_3`) gate the row; the names are **INFERRED** from the 70391 export. An emitted type-11 row requires a nonzero initial unit price and carries empty `leftText`, default `leftColor`, `price`, and `maxPrice`.

**INFERRED (simulator mapping):** generated `ItemInfo` carries optional `Flags_0`, `Flags_1`, `Flags_3`, and Item.csv classification. Those records drive the known masks. Empty-default host inputs supply only bag-instance status snapshots, calculated unit prices, or prepared quantities that the simulator does not model. Missing status or calculated-price input does not assert that the native gate passed. Prepared quantity is not inferred from `Stackable`; without an item instance, the prepared maximum applies only when greater than current quantity, with 32-bit wrapping. With an item instance, `maxPrice` remains -1.
See the [SellPrice contract](../../specs/tooltip-data-serialization.md#retail-sellprice-behavior-r88pp1).

## Cursor modes and ActionBar transitions

The [cursor model contract](../../specs/cursor-model.md) is the behavioral
source of truth for Retail's shared modes and PTR's R29/R37 surface. Producer
and consumer dispatch is in `inventory_verbs.rs`; shared mode mapping, cursor
storage and transition notifications are in `real/cursor_model.rs`.

## Group member counts

The [group-count contract](../../specs/group-member-role-counts.md) distinguishes native build 70688 evidence from simulator coverage. Solo and class counts have selected Retail PartyUtil RED/GREEN proof; the native role bytes, skip flag, and separate raid container remain unmodeled.

## Wrath relic class capability

`real::wrath_relic_slot` publishes `UnitHasRelicSlot` from shared registration
only under a runtime `ACTIVE == Wrath` predicate. It does not alter Forever's
separate, native-unverified implementation. This is a modeled non-C_* global,
not a C API namespace or a compatibility stub.

`SimState.wrath_relic_slot.class_flags` holds explicit class DB flags keyed by
class index. The producer reads the resolved player's current class and bit 8,
never gear. Missing records return one nil; present capability returns numeric
1. No class mask is seeded because the accepted native Q1 leaves that mapping
unknown. GREEN's original-panel fixture supplies its two flag records explicitly.

The native vocabulary is filtered before shared player/target/focus/party
resolution. `units` holds supplied lowercase token or complete-chain snapshots
for identities not represented there; GUID lookup uses known snapshots and the
player/party identities. No token establishes presence on its own, and no new
unit relationship graph is inferred. Numbers pass argument validation and yield
nil: their numeric text cannot name a modeled unit token or GUID. Native
argument/return requirements and evidence limits live in the
[owning spec](../../specs/wrath-unit-has-relic-slot.md).

Edit-only staging: original consumer plus three contract tests authored, none
compiled or run. S49 also reached this missing API at PaperDollFrame.lua:1094;
its original empty-error oracle is unchanged. Private handoff owns pending
RED/GREEN, checks and exact stock-preservation receipts.

## Wrath tracked achievements

`SimState.tracked_achievements` stores unique IDs in insertion order. Existing shared setters retain membership behavior; only the existing Wrath registration module publishes native add/remove/count/membership functions. Mutations release the state borrow before synchronous event dispatch, so original AchievementUI handlers see the updated list and refresh their private cache. The [12340 contract](../../specs/wrath-tracked-achievements.md) owns argument/event rules, evidence limits and bounded proof; persistence is excluded.

## Factory-removal world inputs — 2026-10-21

[The M4 contract](../../specs/c-factory-m4-world-inputs.md) separates shared throttle/match/objective/CVar/identity state from named missing world services. `c_api::private_aura_callbacks` now owns strong environment-local registrations, per-unit removal, replacement and authored dispatch; temporary aura-content storage no longer owns callback lifecycle. All original cached update/raid-message consumers use FunctionContainers; dispatch uses only their Invoke contract, with updateInfo first. Unsupported plain-function dispatch was removed after exact Retail regressions reproduced it. The [combined bounded proof](../../specs/c-factory-m4-world-inputs.md#bounded-proof--2026-10-21) records all seven integrated targeted profiles and one stock matrix: assigned rows disappear and Wrath remains clean, but unlisted cascades and other-batch failures remain.

## Factory-removal social inputs — 2026-10-21

[The M3 contract](../../specs/c-factory-m3-social-inputs.md) owns profile scope and simulator policies. `c_api::c_guild_info` projects supplied numeric metadata plus existing guild-logo colors into independent DTOs; changing the legacy filename invalidates metadata rather than guessing a file ID. Named temporary social-service defaults cover capability systems that roster, listing and friend data do not model. Unknown members remain nil. Frozen original-consumer and fresh Retail RED precede integrated seven-profile GREEN. The [social contract](../../specs/c-factory-m3-social-inputs.md#bounded-proof--2026-10-21) links final proof and distinguishes newly reached residual queries from this batch.

## Recorded widget secrecy

The [secret-aura contract](../../specs/secret-auras.md#verified-contradiction-audit-at-e29763f8e) owns native evidence labels and remaining gaps. VERIFIED locally for Retail WM61 S6: recorded aspect queries, prevention and anchoring use distinct state. Retail/PTR `Frame.explicit_secret_aspects` feeds aspect queries without deriving bits from prevention, protected or forbidden flags. `Frame.is_anchoring_secret` is a separate host input; no native writer or second-set propagation is invented. Forever retains its separate compatibility behavior. API-level tests check independent state; original `CompactUnitFrame_UpdateName` supplies the positive Text-aspect consumer. Complete native Lua publication, clearing and event taint remain UNKNOWN.

## Secure delegate global

`CreateSecureDelegate` is published on all profiles except Wrath, while `securecopy` is limited to Retail, PTR and WoWForever, matching the pinned API declarations. **VERIFIED from S4s7b emulation:** construction rejects a nonempty execution source before dispatch and returns zero values if the reporting helper returns; the first argument is required and accessible. Invocation applies the captured source shallowly to arguments and the inner call, wraps every function-valued argument when wrapping is enabled, and restores the saved source after a normal return. Reporter effects, target security and complete result publication remain UNKNOWN. **VERIFIED locally:** exact construction, publication and passthrough tests pass on all six applicable profiles; the original Mixin consumer and securecopy tests pass on Retail, PTR and WoWForever. **INFERRED simulator choices:** numeric targets are accepted, and the simulator adds no second report. The focused Mixin test loads the original file directly; it does not establish a startup-selected consumer. The optional Retail `patch_12_0_1_tainted_secret_duration_object` case still fails at `Cooldown:SetCooldownFromDurationObject` with `secret-origin widget readout requires an untainted caller`; that test does not invoke `CreateSecureDelegate`.

The [secure-helper contract](../../specs/secure-helpers.md) owns the evidence boundary and remaining gaps.

## C API numeric-secret selector boundaries

Classification endpoints in `src/c_api/c_spell_classification.rs` inspect authentic numeric-secret selectors only inside their modeled host lookup. The shared public spell reader and VM unwrap permissions remain unchanged; ExternalDefensive keeps VM authentication. [Classification contract](../../specs/secret-selector-classification.md) owns endpoint scope, inferred output policy and revision-scoped proof. Original-consumer wrapper injection is not evidence of natural secret-ID production at startup.

Count/max endpoints in `src/c_api/c_spell_counts.rs` validate numeric-secret IDs locally before existing alias-first lookup, then retain independent quantity/restriction snapshots. Usability in `c_spell.rs` keeps its separate strict-u32 known-membership lookup. [Count/usability contract](../../specs/secret-selector-count-usability.md) owns output policies and bounded original-viewer proof; display authentication is unchanged.

Aura duration getters in `aura_duration.rs` admit numeric-secret instance selectors locally while retaining public unit/optional-spell domains, existing aura-access checks and ordinary outputs; [duration contract](../../specs/secret-selector-aura-duration.md) records original PTR pandemic proof and Retail controls. Caster lookup in `c_unit_auras.rs` preserves public f64→i32 conversion and emits a secret GUID only for a numeric-secret selector, with one ordinary nil on miss; [caster contract](../../specs/secret-selector-aura-caster.md) owns the approved identity policy and original-consumer proof. Native aura-output restrictions and Retail CarryOver remain held.

## Container, message history and transform producers — 2026-10-16

Producer `269ed6f17` replaces passive label scaffolds. The C API models remain first-class under `src/c_api/`: `container_inventory.rs` shares split/use transitions with legacy globals, `container_actions.rs` owns environment-local eligibility/request records, and `container_quest.rs` queries current slot item identity plus supplied item metadata and rich quest-log membership. Wrath legacy quest publication projects the same result as three positional values. [Split/use](../../specs/container-split-use.md) and [quest metadata](../../specs/container-item-quest-metadata.md) own policies, historical RED and bounded GREEN receipts; these are not native gameplay/catalog claims.

Message history stores access ID, line ID and extraData separately. Wrath ScrollingMessageFrame count/info/removal uses those fields; unfiltered info returns the same four metadata values as filtered info. Wrath plain MessageFrame excludes the scrolling-only methods (including HasMessageByID and ResetMessageFadeByID), while Retail's existing surface and color tuple are preserved. [Message-frame access history](../../specs/message-frame-access-history.md) owns authenticated 12340 scope, the unknown-build baseline conflict, actual cached transfer-fixture coverage and proof limits. See [[widget-system]] for storage and method-index context.

Animation transform attachment before template application stores independent Translation/Scale/origin configuration and one degree/radian Rotation angle. Shared motion application/restoration resolves the target and applies Translation through existing presentation offsets, alongside existing Path handling. [Animation transforms](../../specs/animation-transforms.md) owns XML, lifecycle, interpolation/restoration policy and proof limits; Scale/Rotation visual effects remain unmodeled. Existing Path/VertexColor proof is not new transform credit. See [[layout-system]] and [[xml-template-system]].

### Remaining container default shapes

At `269ed6f17`, `src/lua_api/workarounds/temporary/container_default_shapes.rs` retains only absent-member defaults for `GetContainerItemPurchaseInfo` (nil), `IsContainerFiltered` (false), and `IsBattlePayItem` (false). Purchase/refund, bag filtering and battle-pay systems are still missing; retire each default when its owning model supplies that query. Pickup, split, use and quest metadata no longer belong to this workaround. Its default-shape/callability tests are preservation controls, not proof of supplied-state behavior. The owning [split/use](../../specs/container-split-use.md), [quest metadata](../../specs/container-item-quest-metadata.md), and [cursor transfer](../../specs/cursor-item-transfer.md) contracts own their separate evidence.

## Supplied query models and NONE Path — source only

The [integrated checkpoint](../investigations/integrated-source-and-factory-proof-2026-10-09.md#executed-staged-queries-and-new-producers) owns executed baseline and current verification status. C API contracts: [availability/reason](../../specs/cooldown-viewer-availability.md), [transfer activity](../../specs/currency-transfer-activity.md), [catalog icon](../../specs/zone-ability-icon.md), [complete ButtonHeader snapshots](../../specs/ui-widget-button-header.md), [independent assisted identity/slots](../../specs/assisted-action-input.md), [modeled frequency](../../specs/profiler-clock-frequency.md), [global transcription](../../specs/voice-transcribing-input.md), and [supplied ping kits](../../specs/ping-texture-kit-input.md). Their implementations live under `src/c_api/`; specs distinguish explicit inputs, catalog lookup and simulator policies from native evidence.

[Path/ControlPoint](../../specs/path-control-point.md) belongs to the animation/XML subsystem, using existing target offsets and layout axes. The [owning Path proof ledger](../../specs/path-control-point.md#tests-asserting-this-spec) records recovered historical per-test GREEN; fresh startup/profile acceptance remains separately pending. Neither source inventory nor historical controls establish native or whole-handoff acceptance.

## Wrath action callback projections

The [native callback fixture](../../../tests/fixtures/wrath-action-callbacks.md) reuses the profile FrameXML TOC loader and original named regions/free functions; one shared selector keeps Wrath-only fixture inputs out of other profiles. Modern-only API assertions have explicit source-backed gates, not root-name heuristics.

`ActionSpellRange` now lives separately from Retail namespace registration under `c_api/`; a shared lookup reads supplied spell/target GUID snapshots. `globals/real/wrath_legacy/action_bar.rs` exposes legacy range and possession readers without adding modern range publishers. Pet and stance producers project existing records differently only on Wrath; obsolete constant/nil compatibility functions are removed. The [owning contract](../../specs/wrath-action-callback-queries.md) owns authenticated 12340 shapes, bounded proof and unmodeled coercion/aura/geometry limits.

## Wrath casting and aura projections

The [owning contract](../../specs/wrath-casting-aura-contracts.md) separates authenticated 12340 shapes, inferred metadata policies and unmodeled transport/filter inputs. Cast snapshots read shared spell subtext and their existing clock; outgoing events project the same catalog independently after cast removal. Legacy aura calls rewrite only their local tuple table over supplied aura state, leaving C_UnitAuras and other profiles' projections unchanged. The obsolete nil-rank workaround is removed; absent consolidation remains isolated as a temporary policy.

Original CastingBarFrame and TargetFrame consumers establish pre-producer RED. Fixture controls bind event ownership to MainMenuBarArtFrame and compare stored alpha with float tolerance. Seven producer contracts pass at20f35943a, with paired Retail37 preservation and empty stock arrays. The original BuffFrame consumer exposed an introduced filename-versus-file-ID getter mismatch; its explicit type RED at19c9a906b precedes a runtime Wrath-only Texture:GetTexture projection returning the stored path. Case/separators are not normalized; cache/alias behavior is not synthesized. At final producer14aed640c, native21 plus seven contracts pass; only the sixteen unchanged modern-only rows fail. Retail37 statuses remain all PASS, both stock captures stay empty, and Wrath check/formatter pass. One mandatory Retail prefork setup timeout passed on one exact retry without harness changes. The owning contract retains static-source limits and unexercised branches; bounded simulator proof is not native parity.

## Wrath selected quest legacy surface

`quest_surface/wrath_quest_log.rs` adapts selected rich rows through a Wrath-only legacy registration table; shared reward-item serialization remains in `handlers.rs`. Supplied spell/point/faction fields live on `QuestLogEntry`. Wrath-only `QuestLogState.daily_quest_ids` stores fixed player daily fields independently of active rows and lifetime history; reset/population/refresh producers remain outside this read adapter. Quest green range uses compiled client level bands driven by the engine player's level; source provenance and bounded original-color-consumer proof stay in the owning contract. `QuestLogState::process_reward_factions` copies the selected row's faction pairs into `processed_reward_factions`, the separate shared prepared output read by faction getters; selection/dialog clearing does not implicitly rebuild that output. The [owning contract](../../specs/wrath-quest-abandon.md) records source-derived cache lifetime, empty values, pending dialog-producer coverage and exact proof status.

Wrath `quest_verbs.rs` separates marking from its server-response simulation and reuses `QuestLogState::abandon`; other profiles keep their existing branch. [Contract limits](../../specs/wrath-quest-abandon.md#consumer-grounding-and-source-limits) distinguish original UI compatibility from native request/event sequencing. No whole W1 acceptance is implied.

`quest_surface/wrath_objectives.rs` projects the existing `c_api::quest_objectives` snapshots through Wrath-only registrations. It resolves displayed rich-row positions separately from identity-keyed storage; the shared Retail/Forever capability gate is unchanged. Numeric strings use C number parsing, and objective values are rooted before subsequent Lua allocations. [Objective contract](../../specs/wrath-quest-objectives.md) owns the `1`/nil tuple, asymmetric selector rules, authored summary policy and native metadata gaps. Its bounded proof records original-consumer RED→GREEN, existing Wrath controls, startup and warning-free full-feature checking; combined parent integration remains separate.

### Wrath manual watch seam

`QuestLogState.manual_watch_ids` is an initially empty ordered vector, separate from rich rows and Forever metadata. `quest_surface/wrath_quest_watch.rs` binds five legacy calls; each row lookup scans current rich entries by identity without visibility filtering. Mutation is bounded to 25 IDs, so a single ordered vector preserves append/removal order without a second membership index. `env_events.rs` prunes missing IDs before `QUEST_LOG_UPDATE` listeners, not during immediate abandonment; the existing unit-change/deferred-log notifier is unchanged. [Contract and proof status](../../specs/wrath-manual-watch.md) owns the input/return/event rules, original-consumer tests and explicit gaps.

### Wrath dialog request/response plumbing

`globals/real/wrath_quest_dialog.rs` separates pending detail offers from the active dialog's `(quest ID, Progress/Rewards)` tuple. Native dialog readers use that identity, not unrelated log selection. Offer and acceptance adapters consume pending requests; accepted choices are simulator receipts, not inventory grants. `GossipState.giver_guid` is the sole concrete giver input. Native request eligibility uses supplied player presence, dialog phase and response latch before choice handling. CloseQuest preserves dialog/latch/current snapshot and pending requests. The authenticated 12340 finish boundary is NPC-zero no-op; otherwise clear NPC/inform identities, then the quest interact target, then emit synchronous FINISHED. Original Hide → OnHide → CloseQuest reentry sees zero and emits nothing. Quest interaction identity is separate from soft-interact targeting. Accepted responses use the abandon notifier and a separate supplied-cache-hit completion path. [Owning contract](../../specs/wrath-quest-turn-in.md) owns historical A/B proof, W1b verification status, native feedback requirements, and remaining inference/model gaps. Clear-before-emit is now laptop-authenticated source evidence, not native capture.

`finish_wrath_quest_dialog` owns the current-NPC guard and ordered clearing; accept/close/completion callers no longer pass pre-cleared giver tokens. Real `QuestChooseRewardError` in the Wrath dialog module replaces the temporary no-op: VM global-string lookup, last-message recording before synchronous one-string UI_ERROR_MESSAGE, and the existing first-class `c_api::c_sound` name-only request. Empty text records without emission. W1b proves all37 turn-in cases (seven new regressions included) plus41 Wrath-specific preservation cases; generic controls and final gates are pending. Unsupported localization policy, sound mapping/audio gaps and current proof remain in the [contract](../../specs/wrath-quest-turn-in.md#w1b-authenticated-facts-reconciliation--2026-10-19).

## Forever supplied quest difficulty

[Owning contract and proof status](../../specs/forever-quest-difficulty.md) owns the Forever-only live rich-row difficulty getter and bounded simulator policies, not native parity. Historical [source40a receipt](../../baselines/README.md#current-watchtalent-execution--2026-10-15) records **28 PASS** (difficulty3 + watch-projection4 + finite21), separate positive normal watch/global-alias/voice checks and startup **10 records / 14 occurrences FAIL**. Its read-only projection passes and separate add/remove/type/event RED do not establish current membership behavior.

[Explicit-membership contract](../../specs/forever-quest-difficulty.md#ordinary-watch-membership-follow-up--bounded-model-execution) owns the per-environment metadata policy. [Current sourcef91 receipt](../../baselines/README.md#current-watch-membership-model-execution--2026-10-15) records 39 bounded model PASS, including three whole cached header-consumer cases with explicit fixtures and refresh-tail substitution. Independent saved model-runtime reconciliation PASS; actual normal original/header bounded GREEN; independent saved normal-runtime reconciliation PASS. Fresh startup FAIL10/14 exit1; baseline bytes unchanged. Central receipt owns stream-only checker correction and consumer limits. POI/tracker, actual UI lifecycle, default-check, other-profile/native/full-parent acceptance remain open. Historical source40a and source704 outcomes stay separate.

### Public offer rich-log state split

Bounded abandonment now has independently accepted Forever removal/watch/history preservation and existing event/no-selection controls. The [owning contract](../../specs/quest-offer-rich-log-coherence.md#later-scoped-abandonment-execution--2026-10-16) owns source/profile receipts, remaining default-check gate and broader exclusions.

Historical sourcef94 public acceptance of offer80002 completed lightweight state changes but left rich membership absent: `confirm_accept_quest` appended only to `quest_log`, while Forever queries/watch eligibility read `quest_log_entries.entries`. The [central receipt](../../baselines/README.md#public-offer-rich-log-coherence-red--2026-10-15) retains that final Rust assertion RED and13 separate passing controls, plus the new source `d59551d61` baseline: **3 executed, 1 negative control PASS / 2 `MISSING RICH ROW` FAIL, exit101**, independently reconciled in private `quest-enrich-next/runtime-red-report.md` and `build-seal-report.md`. Metadata/watch assertions after the missing-row boundary were unreached; the earlier E0603 fixture compile failure is not behavioral RED.

Producer `ccd9e2d01` changes `pending_quest_offer` to own a full existing `QuestLogEntry` snapshot. The shared builder in `sim_substates/quest_log.rs` runs at selection through both legacy and `C_GossipInfo` paths, preserving supplied fields and known same-quest metadata across gossip close/reopen or replacement. Newly authored ordinary Supply Run uses exact-ID map37 from `data/quest_poi_blobs.rs`; unknown custom maps and unsupported metadata remain absent, with no scenario rewards. These are simulator-authored data, not native values; the [owning contract](../../specs/quest-offer-rich-log-coherence.md) remains policy/field SSOT.

`quest_verbs.rs` confirmation consumes that snapshot, deduplicates rich/light membership, preserves already represented rows and the existing queued acceptance event; no automatic-watch policy is added. `admin_quests.rs` extracts the snapshot ID for the existing Retail prompt path. Test-control `8802fa400` adds the existing-row metadata/reward/watch preservation case. Main-observed source `53cf24ab0` now executes **43/43 Forever PASS, exit0**: enrichment3 + existing preservation1 + original acceptance1 + verbs13 + gossip13 + watch membership8 + projection4. Selected snapshots across close/replacement, cancellation/isolation/repeat confirmation, represented metadata/reward preservation and explicit watchability are proven at these bounded fixtures, including simulator80002→37/customNone mapping. The [central receipt](../../baselines/README.md#public-offer-rich-log-coherence-red--2026-10-15) owns timing, streams, reused-artifact no-run, UnitRole warning and independent build/seal report. Independent saved-runtime reconciliation PASS confirms43 unique identities, full streams and assertion reachability; the central receipt links that report. Separate source `a56e11267` default-Retail preservation is independently accepted:31 unique PASS, exit0 (confirmation5 + verbs13 + gossip13), harness16.50s. The [Retail receipt](../../baselines/README.md#retail-quest-preservation--2026-10-15) owns actual profile/guard, successful12m13s no-run build, seal and independent build/runtime reports; the [prompt contract](../../specs/quest-accept-confirmation.md#current-retail-preservation--2026-10-15) records real synchronous listener assertions/current pending-payload preservation. First204301Z host-PSI guard SIGTERM abort has no compiler/test verdict; original Forever43/source53cf remains separate. Existing a56 fmt PASS and bounded quest-source check/startup gates are accepted in the [central gate receipt](../../baselines/README.md#quest-source-check-and-startup-gates--2026-10-15). Later4cb/52b DoubleIcon passive/test code is not covered by check/startup/fmt and awaits a new RED build; historical selector RED remains separate. No whole-current-HEAD startup pass or C_UIWidgetManager closure. Old Gamepad10 records/14 occurrences is unchanged, not rerun. Existing watch-model proof remains separate; no broader lifecycle, native or full-parent acceptance.

### Supplied objective snapshots

[QL-1 contract](../../specs/quest-objective-progress.md) owns Retail/Forever per-environment objective snapshots, shared current-rich-index projections and explicit percentage. `c_api::quest_objectives` owns the typed model; catalogs bootstrap known rows or declared unknown cardinality once. The simulator-only [admin producer](../../admin-api/quests.md#setquestobjectives) commits before criteria/watch/log notification and never derives readiness/history/rewards. Both-profile behavioral RED and saved GREEN are recorded in the [execution receipt](../../baselines/quest-lifecycle.md); the later integration gate remains separate. [Cached XML intrinsic-tag proof](../../specs/xml-intrinsic-tags.md) is a separate generic consumer prerequisite, not QL-1 acceptance.

### Supplied readiness and reward-dialog phase

[QL-2 contract](../../specs/quest-readiness-dialog.md) owns separately supplied completion, final-objective readiness, live gossip and once-per-active-lifetime opt-in popup notification. `c_api::quest_readiness` records progress/rewards phase separately from selected quest ID; advancing an eligible progress interaction emits completion without granting or turning in. Its source publication/live behavior is Retail/Forever-only, preserving other profiles' pre-existing stubs/cached flags. Both-profile behavioral RED precedes this producer; the [execution receipt](../../baselines/quest-lifecycle.md) owns saved GREEN and the later integration gate.

### Quest dialog material

[Owning contract](../../specs/quest-background-material.md) records the nilable legacy getter, explicit environment-owned quest material map and original QuestFrame nil-to-Parchment behavior. Passive ingress and its initializer precede two actual Retail behavioral REDs; the separately committed getter/cleanup passed both focused cases and clean Retail startup at saved `9d1430bf3`. [Explicit temporary progress inputs](../../specs/quest-progress-requirements-empty.md) name the missing systems and retirement condition; they do not pretend to model requirements or portraits.

### Original reward currency rows

[Owning contract](../../specs/quest-reward-currency-panel.md) records the new Retail/Forever `C_QuestInfoSystem.GetQuestRewardCurrencies` wrapper and shared C_QuestLog serializer over existing `currency_rewards`. Original empty-panel control PASS and absent populated-row RED precede the bridge. Saved `24a076873` plus corrected exact-display oracle `4f601b63e` passes the populated row/count/context assertions and separate clean Retail startup; owning contract retains the initial oracle correction. Nullable input/selection policy and incomplete metadata scope are explicit; no new reward store or acquisition model.

### Simulator selected quest turn-in

The separately approved [simulator-only contract](../../specs/quest-turn-in-model.md) owns selected-completed turn-in and proof status; [admin usage](../../admin-api/quests.md) does not imply native API publication. Producer integrated after three shared Retail behavioral failures on 2026-10-16; GREEN remains unverified: `QuestLogState::turn_in` removes an eligible existing rich row and inserts the same ID into its existing completion set. `A_Admin.TurnInSelectedQuest` also removes lightweight/Forever watch membership, clears consumed selection/matching pending and gossip rows, then uses original synchronous dispatch after releasing the borrow. No new parallel quest domain or reward grants.

Task availability keeps the existing static seed catalog, filtered by this environment's recorded completion IDs for active/map/time queries. Rich/world/map projections lose the consumed row; task title/location/classification metadata remains catalog-backed, not an active quest. Tests supply completion on existing rich rows, including a rich-only seed; they do not establish objective progression or native repeatable/reacceptance behavior. [Existing accepted offer/watch/abandon coverage](../../specs/quest-offer-rich-log-coherence.md) remains separate. Shared Retail RED is recorded in the owning contract; no passing behavior is claimed before scoped GREEN.

## Retail 12.0.5 spell and spellbook loss-of-control outputs

Producer `cc69ac3c4` covers **EXACT313/326 only**: `C_Spell.GetSpellLossOfControlCooldownInfo` and `C_SpellBook.GetSpellBookItemLossOfControlCooldownInfo`. [Contract, inventory and proof SSOT](../../specs/spell-book-loss-of-control-outputs.md) records authored requirements and inferred policies. Both read the existing typed LoC map; book lookup resolves actual player-book bank0 entries, authenticating both original selectors before parsing/model access. Shared rooted DTO writer copies explicit records into a fresh ordinary five-field table: restricted `startTime`, `duration`, `modRate` are private NUMs under `cooldowns_restricted`; `isActive` and `shouldReplaceNormalCooldown` remain public NeverSecret BOOLs. Existing Action serialization shares the writer without changing its inactive-default policy; spell/book absence remains nil. No new acquisition/state/catalog/time model.

Existing permissive spell parser remains unchanged. Conservative genuine secret-spell input nil behavior does **not** earn native `AllowedWhenTainted` secret-input credit. Snapshot/rooting, numeric-field restriction, book misses/validation precedence and epoch placement are authored/inferred policies, not native verification. Native captures, nominal numeric-type parity, LoC acquisition, pet/future items and UI/full-profile behavior remain gaps.

Actual pre-producer `b324f2159289327cc4b8bd74f6793e7e0422824c` RED selected **27: 5 PASS / 22 FAIL**; compile exit0/zero diagnostics in **103.959996s**, run exit101 in **4.086695s**. Five public spell record/parser/absence controls pass; book payload/selectors and restricted-output assertions fail. Downstream opacity/root/copy/GC mostly remain unreached: no claim of 22 GC failures. Current [independent549+551 bounded acceptance SSOT](../../specs/spell-book-loss-of-control-outputs.md#independent-bounded-acceptance--2026-10-03), accepted after `fae926860`, supersedes pending output claims only. Only313/326 promote: **186 pending/161 bounded/14 partial/1 metadata,362 IDs/76 capabilities**. Linked proof retains current gates, separate Forever controls, historical warning/filter/collision/process evidence and all inferred/native limitations; no broader parity credit. Earlier B68 acceptance `758cdf49c` and docs `e895`/`72df` remain separate: original537 Gate FAIL retained, narrow541 follow-up accepted by main, no unrelated accounting credit. Full source histories and dirty-combined/globalfmt/process limits remain; this inventory grants no source-code-change or globalfmt/process clearance.

## Retail 12.0.5 spell and spellbook cooldown outputs

Producer `11447717f` implements **EXACT305/322**; [contract, inventory and proof SSOT](../../specs/spell-book-cooldown-outputs.md) owns both rows. Existing real `C_Spell.GetSpellCooldown` retains its strict numeric-only u32 parser, conservative actual-secret rejection and latest-ending spell/GCD interval selection. New Retail125/PTR `C_SpellBook.GetSpellBookItemCooldown` resolves actual player-book slots in bank0, projects those same intervals and returns five required fields. Both original book selectors receive VM AllowedWhenUntainted authentication before parsing/model access; public tainted callers remain permitted. Cooldown-only offspec rejection uses the current entry's typed `SkillLineData.off_spec_id`, without API-query callback indirection or skipping meaningful book resolution. Inverse-gated earlier/Forever disabled four-field legacy provider remains.

Shared publisher immediately roots one public table: restricted `startTime`, `duration`, `modRate` are three authentic private NUM wrappers; `isEnabled` and `isActive` remain public BOOLs. Cached function-level SecretWhenCooldownsRestricted metadata does not independently establish field secrecy: shared NUM fields are not marked NeverSecret, while both BOOL NeverSecret annotations are separately grounded in cached shared documentation. Numeric-field, zero/modRate restriction, bounded five-field book placement and selector/miss policies remain explicit inferences. Opaque NUM userdata has a nominal primitive-type gap; no VM type override, generic declassification or callback bypass. No optional fields, new state/catalog/pet/reagents, alternate provider or fallback.

Historical pre-producer `e5d11e497` RED: **27 selected, 5 PASS / 22 FAIL**, exit101; 28 authored includes one inverse-gated earlier/Forever test excluded from this run. Five unrestricted spell interval controls pass. Failures reach book0 versus real312/330/310 intervals, disabled shape, ignored bank/offspec/public parsing, authentic-secret conversion and false secrecy metadata. Positive book payload precedes guard credit; downstream opacity/copy/root/GC is not independently RED-proven. Supplied compilation exited0 in **511.677244s, zero diagnostics**; execution **5.977233s**. At that dated producer checkpoint GREEN/acceptance were pending; the historical 192/155/14/1,362 IDs/73 capabilities totals are not current accounting. Spec authored2026-10-02; observed Git author/committer2026-10-02T19:25:49-05:00 and supplied build/run observations remain separate provenance, not native field dates.

[Independent537+541 bounded acceptance](../../specs/spell-book-cooldown-outputs.md#independent-bounded-acceptance--2026-10-02), recorded by `758cdf49c`, supersedes pending claims for exact305/322 outputs only. Current meaningful intervals, book selector/offspec boundaries, trusted-host NUM payloads and Lua opacity/copy/root/GC behavior pass. Modern/legacy grouping equivalence is proved; scopedfmt/check exit0, 27 refreshed + 135 inherited = 162 unique Retail PASS/one ignored, inherited startup `[]`. Post-grouping Forever compile0/legacy1 PASS refreshes one original identity; original64 PASS/1 FAIL/1 ignored retained without duplicate credit. Mask-quad failure makes the whole filter non-green: no cooldown call, applicability rejected, causal preexistence UNRESOLVED. Acceptance checkpoint188 pending/159 bounded/14 partial/1 metadata,362 IDs/75 capabilities. Inferred policies remain explicit; nominal/native types, SpellIdentifier input, future fixture, pet/full banks/UI remain unproved. Dirty-combined/globalfmt1/historical502 failure retained; broader goal open.

## Retail 12.1.5 spell count, visibility, and ranged-ID routes

The [spell count contract](../../specs/spell-count-outputs.md) records R88k.3–.6 and R88m.1–.3. **VERIFIED (Retail 12.1.5.70688):** `GetSpellCastCount` checks Spell-store membership, returns one number, and uses the first eight eligible reagent limits; `GetSpellDisplayCount` selects cast mode from nonzero reagent IDs with positive quantities, including ID -2, before charge mode. **VERIFIED (Retail 12.1.5.70688):** the ranged-auto-attack query compares one shared ID, the metadata mask is 16,777,216, removal clears only an equal ID, and visibility failure/success publish zero or three values. **INFERRED:** `A_Admin.LearnSpell`/`UnlearnSpell` supply scenario update/removal inputs, and the shared context defaults to the active-player model. **UNKNOWN:** native dispatcher meanings, SpellReagents field mapping, alternate inventory modes/inclusion, visibility data tables, and context lifecycle. **VERIFIED (optional tests at code SHA `438ec83e8`):** the selected Retail SpellSearch, CooldownViewer, SpellFlyout, and AuraUtil consumers and direct API contracts pass; all five profile compile receipts report zero warnings, and Retail `lua-errors` is `[]`. The spec and lane report retain the complete proof matrix.

## Retail 12.0.5 spell cast and display-count outputs

After `84dcf2723`, cast map/initializer, producer/module/registration are Retail1200-onward; display/maximum and secret-output behavior remain Retail125-scoped. Ordinary pre125 cast output is simulator policy, not native proof; older API presence does not establish internal native backing requirements. Authentic exact1200 RED remains historical actual1 FAIL (expected7 got0). [Current bounded receipt SSOT](../../specs/patch-12-0-0-prose-models.md#bounded-count-receipt-pass--2026-10-10) establishes5/5 earlier plus40/40 current-default PASS, code84dcf2723/submission095081101; compile/check/fmt0, not warning-free (10 preexisting headless project warnings + six iced deprecations). BARE21 is absence only; cached successor PASS atc6bc line13804 is separate historical proof, not current84 acceptance. Native secrecy unknown; later AutoHide test963 excluded. [Preparation boundary and fixture scope](../../specs/spell-count-outputs.md#exact1200-model-preparation--2026-10-10-after-3c36b2454).

Producer `c939971f8` covers only **EXACT301/309**, `C_Spell.GetSpellCastCount` / `GetSpellDisplayCount`; [contract, inventory and proof SSOT](../../specs/spell-count-outputs.md) owns requirements. Literal input is empty-default, spell-keyed `SimState.spell_cast_counts: HashMap<u32,u32>`. Cast reads only explicit resolved spell counts, never action-slot counts or charges. Display alone prioritizes valid charge quantity (`max_charges > 0`), then explicit counts. Reads copy a snapshot without changing maps; alias-first identity is preserved through extracted Value-based resolution. The shared pure formatter body is unchanged: default9999, replacement `"*"`, strict > threshold, equality retaining digits. Missing cast0/display empty, explicit zero `"0"`, priority, finite threshold/strict UTF8 CString domains and local u32 width are simulator inferences, not native findings.

Native documentation declares cast argument1 AllowedWhenTainted and display AllowedWhenUntainted, with both outputs SecretWhenCooldownsRestricted. Retail125/PTR cast/max numeric-secret selection now follows the [bounded selector contract](../../specs/secret-selector-count-usability.md); the strict shared public reader is unchanged and non-numeric secrets remain rejected. Display still authenticates all three original VM arguments in order before types/model, allowing secure authenticated identifiers through Value extraction without stack mutation; tainted authentic secret display arguments retain their original denial. Full native argument and selector-driven output-secrecy parity remain unproven.

The existing explicit live cooldown-restriction flag under Retail125/PTR controls scalar host-secret NUM cast / STR display, including zero/empty/replacement results; unrestricted reads return ordinary scalars. Immediate roots, exact trusted-host typed payloads, bounded Lua opacity, read-only snapshots, caller trust, copies/allocation identity through GC and flag-off new-public/old-private lifetimes are proved within [independent bounded acceptance](../../specs/spell-count-outputs.md#independent-bounded-acceptance--2026-10-02), not native scalar-type or global-privacy proof. Real C_Spell entries use the sole existing registration; separate inverse gates preserve cast numeric0 before1200 and display numeric0 before125, including Forever. No new acquisition, reagent inventory, consumption, action sources or datasets; native quantity conditions, exceptions, nominal opaque type, UI/profile/global privacy and coercion/priority remain unknown. Unchanged action formatter reuse earns no neighboring action/base/Maw credit.

Actual pre-producer RED at `23ac1c89d`: **30 tests, 0 PASS / 30 FAIL**, exit101, primarily old cast numeric0 versus explicit7 and old display NUM0 versus STR. Many authentication/GC assertions were not reached. Rust compilation exited0 in **420.460077s, zero diagnostics**. At that historical RED checkpoint, no producer GREEN, independent acceptance, current-profile or counter proof existed. Requester checkpoint after separate batch66 acceptance `3cd7` is **192 pending / 155 bounded / 14 partial / 1 metadata; 362 IDs; 73 capabilities**;301/309 were then uncredited. Current output-only acceptance and accounting supersede that checkpoint in the [spec SSOT](../../specs/spell-count-outputs.md#independent-bounded-acceptance--2026-10-02); cast input parity remains UNMODELED. Spec authored2026-10-01; this local documentation date2026-10-02 and observed producer Git author/committer timestamp2026-10-02T17:53:38-05:00 remain separate provenance.

## Retail 12.0.5 action display and use-count outputs

Producer `b1cb0ee9f` covers **EXACT237/241**: `C_ActionBar.GetActionDisplayCount` and `C_ActionBar.GetActionUseCount`. [Contract, inventory and saved RED SSOT](../../specs/action-count-outputs.md) owns requirements and evidence. Literal host input is empty-default, slot-keyed `SimState.action_use_counts: HashMap<u32, ActionUseCountInfo>`, with `ActionUseCountInfo { spell_id, count }`; a record supplies a count only when its spell matches the slot's current binding. No fake catalog, consumption, inventory link or native acquisition is introduced.

One immutable snapshot independently selects use count and display quantity: use returns only the matching explicit count (inferred absent/stale default0); display prioritizes existing valid `SpellChargeState` quantity when `max_charges>0`, then matching use count. Existing charge-reader semantics remain unchanged. No display source yields empty string; explicit zero yields `"0"`. Concrete source quantities use decimal formatting, replacing only when quantity **> max**, not at equality; defaults are9999 and `"*"`. Threshold accepts finite fractional/negative values; replacement is exact UTF8, NUL-free CString, validated even without a source. These absence, domain, formatting and selection policies are simulator inferences, not native findings.

Full original VM argument authentication precedes parsing/model access: display positions1–3 and use position1. Strict slot parsing follows authentication. Each single scalar result is rooted immediately; existing Retail125/PTR cooldown restriction produces actual host-secret STRING display or NUM use, including empty/zero/replacement outputs. Trusted-host payload and metadata assertions—not a private nominal Lua-type assertion—define secret proof; actual Lua opacity remains required. One existing publication selects epoch125 callbacks, with inverse-gated earlier-epoch/Forever stubs; no alternate namespace publication.

Saved pre-producer RED at `d0c7969641adf566502d840d9651ed54c8fedca5` selected28: **0 PASS / 28 FAIL**. Compilation completed successfully in608.535910s; supported auto-background completion/log recovery required no rerun. Earliest display-nil and use0 versus meaningful scalar failures precede many authentication/GC assertions; they do not prove28 independent privacy failures. Exact parent command/log path was not supplied. Requested authored date is2026-10-01; recorded host Git/build date2026-10-02 remains a distinct observation, not rewritten provenance.

No producer GREEN, acceptance, profile/global privacy, UI or data parity claim. Current checkpoint remains **194 pending / 153 bounded / 14 partial / 1 metadata; 362 IDs; 72 capabilities**. Separate233/239 acceptance `5523335834f0b3ed26d1c1168f2551b82419111a` adds no proof here;237/241 stay uncredited.

## Active loss-of-control state

`C_LossOfControl` reads an empty-default per-unit `SimState.active_loss_of_control` map, not the spell-cooldown `LossOfControlInfo` map. [Contract and pinned declarations](../../specs/active-loss-of-control.md) define the record and `A_Admin` input. The existing registrar omits Wrath, where no pinned declaration or consumer exists; all other registrations remain in place. Input does not synthesize events or infer aura effects. Duration objects require supplied start/duration fields.

Producer `95f8d1350` and test source `958b233d2` pass the original selected Retail `LossOfControlFrame:UpdateDisplay` empty → supplied → removed visibility/count transition. The producer-only RED sibling uses byte-identical tests and fails the fresh-world visibility assertion before any admin input. Seven exact Retail cases pass, including the existing manually fired ADDED overlay with unchanged display assertions. PTR state/query cases and the positive Wrath absence case pass.

All seven stock maps are exactly unchanged against the master producer: Retail 12/14, PTR 232/300, Mists 6/12, Forever 26/26, and Era/Anniversary/Wrath 0/0 (keys/occurrences). Separate canonical all-target receipts pass with zero JSON/plain compiler warnings on every profile. Formatting and manual readability pass. No native acquisition, expiry, secrecy, or automatic event-policy claim is made.

### Restored PTR original-consumer proof (2026-10-26)

The [Edit Mode display-info repair](../investigations/ptr-edit-mode-declarations.md) merged in `eed3f51ef` removes the earlier `EditModeSystemTemplates.lua:27` missing-map abort and `LossOfControlFrame.lua:183` uninitialized-width cascade. New `tests/ptr_loss_of_control_consumer.rs` verifies the original OnLoad width before invoking the original display methods; no fixture initializes widths or replaces a consumer method. Its Game-selected TOC authenticates `Blizzard_FrameXML.toc:135–137`, with XML:4,109–112 binding the original mixin/scripts. The [contract](../../specs/active-loss-of-control.md#consumer-proof) records reauthenticated declarations and consumer lines.

Both exact selectors have byte-identical producer-subtraction RED/GREEN. Each RED fails the empty-state original-consumer expectation at original Lua:229 because PTR LOC registration is omitted; no admin call is reached. GREEN completes empty hide → supplied show/text/icon/spell/priority/time → clear hide, and two loaded environments remain independent when adding/clearing each player's state. Empty checks first show the frame so an inert UpdateDisplay cannot pass. GREEN production code is byte-equivalent to base master; no new producer is needed. The new proof uses the same declared active-index1 fixture as Retail, supplied record input and explicit UpdateDisplay, not native acquisition/event synthesis.

Paired source-bound headless PTR stock captures remain exactly134 keys/154 occurrences, with no added/removed keys or count changes. Existing startup errors remain; runtime exit1 is not a clean-startup claim. Seven separate full-feature canonical all-target checks for this tests-only extension pass with zero JSON/plain compiler warnings. The new module is cfg-excluded outside PTR; all six other profiles compile cleanly. Formatting and changed-line readability pass. These gates are separate from the historical model proof above.

## Retail 12.0.5 action loss-of-control cooldown info

Producer `831aa8553` implements **EXACT239**, `C_ActionBar.GetActionLossOfControlCooldownInfo`, not237 (`GetActionDisplayCount`). [Contract, inventory and corrected RED SSOT](../../specs/action-loss-control-cooldown-info.md) owns requirements and evidence. Read-only selection follows existing action slot → spell → typed `spell_loss_of_control` map; no new state or acquisition. A fresh five-field snapshot copies `startTime`, `duration`, `modRate`, `isActive`, and `shouldReplaceNormalCooldown`. Missing records use inferred inactive `(0,0,1,false,false)`; flags copy verbatim, without activation, GCD selection or expiry calculation.

The sole VM argument is authenticated before strict positive-u32 slot parsing or lookup. The ordinary public DTO is immediately rooted; explicit cooldown restriction produces three authentic secret NUM fields, while both NeverSecret BOOLs stay public. One existing rooted-namespace binding selects the epoch125 callback; the inverse-gated old stub remains for earlier epochs/Forever. No callback rewrite, generic declassification or spell-secrecy change.

Corrected pre-producer `add2d0a84` RED is **1 PASS / 21 FAIL**, including the passing miss/default baseline control. Positive payload, input authentication/domain and output secrecy fail at earliest assertions; downstream GC/copy/recovery is not RED-proven. The opaque-userdata nominal-type fixture was corrected: trusted-host authentication still asserts actual NUM payloads, and actual Lua opacity remains required. **NativePrimitiveTypeGap** remains explicit; no native numeric nominal-type parity or VM override is claimed.

Producer GREEN, independent acceptance and row239 credit remain pending. Current accounting, after separate exact295 acceptance `1f5`, is **196 pending / 151 bounded / 14 partial / 1 metadata; 362 IDs; 70 capabilities**; this producer adds no credit. Default, strict-domain, table/field restriction and flag-copy policies are inferred. No Source233, native, full-profile, UI or LoC-acquisition credit.

## Retail 12.0.5 action cooldown output restriction

Producer `fad6e780f` implements only exact233 output annotation on `C_ActionBar.GetActionCooldown`; [contract, inventory and saved RED SSOT](../../specs/action-cooldown-output-restriction.md) owns requirements and evidence. Existing state-backed spell/GCD intervals and latest-ending selection remain unchanged. The existing `cooldowns_are_restricted` helper reads explicit live `cooldowns_restricted`, gated to Retail125/PTR (`retail-12-0-5` plus Retail/PTR), not combat or unit-stat restriction.

The ordinary public result table is rooted immediately; only `startTime`, `duration` and `modRate` use typed `wrap_host_secret_number` under restriction, retaining actual numeric payloads and numeric Lua types. Unrestricted values remain public numbers; `modRate` remains 1. Existing public BOOLs and fieldset remain unchanged: `isEnabled` true, `isActive` only under `retail-12-1-0`, with no new fields. Numeric-field, zero-interval and ordinary-table policies are simulator inferences, not native findings.

Saved pre-producer RED is **4 unrestricted PASS / 14 genuine FAIL**: all failures reach first secret-field or wrapper observations, not downstream denial/recovery/copy/isolation/GC proof. No producer GREEN, acceptance or source-row credit. Input guards, duration objects, Forever policy, new fields, charge partial231, native exceptions and UI parity are excluded. Current accounting remains **197 pending / 150 bounded / 14 partial / 1 metadata; 362 IDs; 69 capabilities**;233 pending. Row295 artifacts remain pending main acceptance; row239 is tests-only, neither proves233.

## Retail 12.0.5 item tooltip contexts

Producer `23efb40c8` implements `C_TooltipInfo.GetItemByID` exact330/331 through the [contract, inventory and proof SSOT](../../specs/tooltip-item-context.md). Literal host input is environment-local `SimState.item_tooltip_levels: HashMap<ItemTooltipContext, u16>`, empty by default; the key contains `item_id: u32`, `item_context: Option<u32>` and `treasure_context_level: Option<u32>`. Known catalog `ItemInfo` is cloned ephemerally, changing **only `item_level`**; base and selected clones reuse the shared line builder and existing estimated-stat heuristic. No catalog item or production mapping is fabricated.

All four positions undergo native VM `unwrap_secret` AllowedWhenUntainted authentication before any parsing or lookup. Quality is authenticated then ignored; public quality stays ignored without validation or output override. Context and treasure are inferred nil-or-finite-integral-u32 inputs, with nil distinct from zero. Both absent use base catalog unless an explicit nil/nil override exists; any present combination requires an exact map key. Explicit context misses return fresh empty Item DTOs, with **no alternate catalog fallback**; unknown catalog IDs stay empty even with a map entry. Reads preserve inputs/catalog; replacement and clear affect later reads. Single epoch125 (`retail-12-0-5`) registration publishes into the existing rooted namespace; inverse-gated legacy entry preserves earlier epochs without profile execution proof.

Saved compiled **2 PASS / 22 FAIL** is pre-producer RED, not current proof. Parent correction in `/tmp/patch-12.0.5-item-context-red-diagnosis.md` rejects agent490's false shared-setup/seven-line diagnosis: base eight-line setup passes, failures reach test probe line243 on variant/miss/type/authentication boundaries. No fixture correction is justified. Downstream freshness/recovery/GC assertions remain unproved beyond earliest failures. No GREEN, acceptance or row credit. Nil/domain/miss/map policies are inferred; finite catalog/stat estimates do not establish native acquisition, quality semantics, permissions, output secrecy, full variants, profile or UI parity. Accounting unchanged: **199 pending / 148 bounded / 14 partial / 1 metadata; 362 IDs; 68 capabilities**; exact330/331 remain pending.

## Retail 12.0.5 tooltip aura-instance argument security

Producer `6edbe3533` implements literal epoch125 (`retail-12-0-5`) registration of `C_TooltipInfo.GetUnitAuraByAuraInstanceID`, `C_TooltipInfo.GetUnitBuffByAuraInstanceID`, and `C_TooltipInfo.GetUnitDebuffByAuraInstanceID` into the existing rooted namespace. All three documented argument positions pass pinned rilua `unwrap_secret` AllowedWhenUntainted authentication before any type validation or model lookup. Ordinary public arguments remain usable by tainted callers; optional arg3 stays ignored after authentication. Unit parsing uses UTF-8 strings; IDs require finite exact integral i32 values. Inverse-gated old entries preserve earlier epochs, without an active fallback or an earlier-profile execution claim.

The minimal bridge reads existing `SimState.player.buffs:Vec<AuraInfo>` by instance ID for exact `player` only: Aura accepts either polarity, Buff helpful only, Debuff harmful only. Unsupported units, missing IDs and wrong polarity yield fresh line-empty UnitAura DTOs under an **inferred**, not native-verified policy. The lookup snapshot releases the model borrow before VM allocation and the returned value is pushed immediately. The shared builder is unchanged, including its hardcoded `1 hr` limitation; no dynamic duration, filter, unit expansion or acquisition credit.

[Contract, implementation inventory and saved RED SSOT](../../specs/tooltip-aura-instance-security.md) records pre-producer **3 PASS / 21 FAIL** with dirty-combined provenance. Earliest wrapper-conversion, missing-context and provider failures do not prove downstream authentication, recovery or GC assertions past those failures. Implementation is unverified: no producer GREEN, acceptance, native or profile proof. `RequiresUnitAuraAccess` enforcement and restricted-result secrecy remain excluded; all six requested aura rows remain uncredited. Batch60 acceptance `448689a26` remains separate and untouched; no accounting change follows from this implementation.

## Retail 12.0.5 illusion category queries

Implementation `cd6eb9a2f` adds the epoch125 (`retail-12-0-5`) `C_TransmogCollection.GetIllusions(category)` producer. Its literal backing input is an environment-local, empty-default explicit `Vec<IllusionInfo>`: each host row carries `category` plus `visualID`, `sourceID`, `icon`, `isCollected`, `isUsable`, and `isHideVisual`. No production catalog, appearance-derived records or hidden-flag filtering is introduced.

Arg1 passes the existing VM `unwrap_secret` **AllowedWhenUntainted** gate before strict nil/u32 selector validation or model access. Secure callers can authenticate secret payloads; tainted callers hit VM denial before payload validation. Public selectors remain usable while tainted; no caller-taint clearing or security-callback replacement. Nil/all, unknown/empty, source-order selection and strict selector-domain policies are **inferred, not native-verified**. Each query returns one fresh dense public array of fresh six-field rows, excluding the host category. The selected-input snapshot is released before VM allocation; the stack-rooted array owns rows before key allocations. One producer publishes into the already-rooted namespace; the old empty stub is inverse-epoch125-gated, not a duplicate publication or fallback.

[Rows352/353 contract and proof SSOT](../../specs/illusion-category-queries.md) preserves initial **E0603**, which was not behavioral RED, and root export correction `f83e073f9`: corrected compiled RED **2 PASS / 14 genuine FAIL** among16 selected, compilation171.680163353s, execution3.596897289s, exit101. This is pre-producer evidence, not current passing proof. No producer GREEN or acceptance claim. Native category partition, filtering, ordering, errors, acquisition, result secrecy and full taint parity remain unknown. Current accounting stays **208 pending / 139 bounded / 14 partial / 1 metadata; 362 IDs; 65 capabilities**; rows352/353 remain pending.

## Retail 12.0.5 spell-link glyph argument security

Commit `da2ec8cb8` adds only an epoch125 (`retail-12-0-5`) authentic VM-secret check on `C_Spell.GetSpellLink` arg2, before unchanged `numeric_spell_id` and catalog-backed link dispatch. It rejects even for secure callers, without unwrapping payloads or changing taint. Existing public glyph arguments remain ignored; earlier epochs and arg1 policy are unchanged. This is a conservative simulator interpretation of arg2 `NeverSecret`, not native permission proof or glyph-catalog support.

[Row311 contract and saved RED SSOT](../../specs/spell-link-glyph-security.md) records genuine pre-producer **3 PASS / 5 FAIL**, compile **149.032s** and execution **1.0117s**, under `/tmp/patch-12.0.5-batch57-red-*`. Three public controls passed; five secret-boundary tests failed. Dirty-combined RED is not clean-revision proof or evidence that this commit passes. GREEN, independent acceptance and checks remain pending; no arg1, glyph-catalog or native permission credit. Current accounting remains **210 pending / 138 bounded / 14 partial; 64 capabilities**, with row311 pending. See [[patch-12-0-5-api-audit]] for broader coverage.

## Numeric-secret spell presentation selectors

`c_api::c_spell` opts presentation lookups into the existing host-only numeric inspector without widening the shared public reader or action/book selectors. Endpoint-specific numeric conversion stays intact; a rooted Info DTO receives a newly wrapped resolved identity, not the original potentially fractional selector. The [presentation contract](../../specs/spell-secret-presentation.md) owns the user-approved output policy, original meter/reward fixtures, description/link sub-batch limits and native-evidence gaps. Core selector GREEN precedes a distinct original-tooltip description RED. The contract retains final five-case GREEN, two-sided preservation, startup and formatting receipts. The follow-up link producer uses the same bounded numeric inspector, then wraps the entire catalog-backed link string because it embeds identity; misses remain one ordinary nil and the glyph NeverSecret guard is unchanged. Its four public-API cases reproduce Retail/PTR selector RED before implementation, then pass with complete payload checks after GC; the owning contract records profile-specific preservation and stock-startup proof. Downstream link sinks and the casting-producer hold remain separate.

## Retail 12.0.5 tooltip spell and mount identifiers

The [numeric-secret extension](../../specs/tooltip-spell-mount-identifiers.md#numeric-secret-original-consumer-contract) keeps argument admission local to `c_api::c_tooltip_info_spell_mount`: authenticated host numbers feed the existing strict alias resolver; the rooted DTO receives secret identity fields after payload construction. Presentation and public-selector payloads remain unchanged. Original meter OnEnter is installed without its presentation Init, then uses actual TooltipDataHandler; native field secrecy is not inferred from argument permissions. The contract retains original-consumer RED→GREEN, two-sided preservation and clean stock startup; native output/grammar parity remains INFERRED.

[Batch56 saved proof SSOT](../../specs/tooltip-spell-mount-identifiers.md#reconciled-batch56-saved-parent-green--2026-10-02) owns22 new +133 actual substring-selected controls =155 uniquePASS, startup0 `[]`, dirty provenance and inferred policies. Sole epoch125 C API handlers reuse existing payloads; public flags ignored, GetSpell alias/mount-title gaps retained. Independent acceptance and four source rows pending; no native/profile/whole-page credit.

## Retail 12.0.5 tertiary stat inputs

[Tertiary contract and proof SSOT](../../specs/tertiary-stat-inputs.md#reconciled-batch55-saved-parent-green--2026-10-02) owns shared existing-rating lookup, inferred conversion, snapshot replacement and callback security evidence. Independent acceptance/accounting and native/profile gaps remain pending.

## Retail 12.0.5 BreakUpLargeNumbers

[Formatter proof SSOT](../../specs/break-up-large-numbers.md#reconciled-batch53-saved-parent-green--2026-10-02) owns inferred decimal/natural behavior, corrected secret-wrapper identity and callback failure/GC evidence, saved commands/hashes and dirty-scope limits. Historical failures preserved; source411 and verifier443 acceptance pending. Native errors, permissions and result secrecy unknown.

## WowLuaEnv (`src/lua_api/env.rs`)

```rust
pub struct WowLuaEnv {
    pub(crate) lua: Lua,
    pub(crate) state: Rc<RefCell<SimState>>,
    on_update_errors: RefCell<HashSet<u64>>,
}
```

Initializes with full Lua stdlib, creates UIParent/WorldFrame via `create_builtin_frames`, then calls `register_globals`. Execution entry points: `exec()`, `exec_public()`, `exec_named()`, `exec_with_varargs()` (addon loading with `addonName, addonTable` varargs), `eval()`.

Enum initialization seeds known `Enum.*` values into existing child tables rather than replacing those tables. This matters after Blizzard Lua extends an enum during addon loading: later runtime-surface restoration reseeds required values without deleting Blizzard-added members such as CooldownViewer categories.

### Loader Environment Boundaries

`LoaderEnv::exec()` runs dynamic loader code in the currently loading addon's environment, including secure-environment and loading-scoped fenv state. `LoaderEnv::exec_public()` deliberately skips that loading fenv state while preserving the addon's secure file execution. Use it only for an addon-specific bridge that must publish a narrow compatibility surface to `_G`; it is not a generic secure-to-public mirroring mechanism. Secure Lua assignments and Rust secure frame exports are tracked in a secure-only publication ledger, so same-addon nil-symbol reconciliation checks the environment in which the name was read. The AuthChallenge workaround uses this boundary to restore five exported callbacks publicly while the `Blizzard_AuthChallengeUI` addon remains secure (`src/lua_api/loader_env.rs`, `src/lua_api/workarounds/temporary/auth_challenge_frame_parent.rs`).

Retail 12.1 removes public `_G.GetInventorySlotInfo`; current `Blizzard_TransmogShared` calls `C_PaperDollInfo.GetInventorySlotInfo` directly. No loader-scoped legacy-global compatibility remains. See [[transmog-inventory-slot-scope]] for the retired stale-source workaround.

### Native widget argument and parent-key rules

- **CLEANROOM-VERIFIED (items 1–3, Retail 70688 / Forever 70707):** `CreateFrame` formats a numeric name with `%.14g`. `GetAttribute` returns one nil when it finds no live reference (`0x14382d170` / `0x143875880`); native nil sentinels do not stop wildcard lookup. `ClearAttribute` and `ExecuteAttribute` treat that sentinel as absence. The simulator removes the entry, which gives the same observed results on these routes. Omitting the `SetDrawLayer` sublevel resets it to zero, even for an unchanged layer.
- **CLEANROOM-VERIFIED (item 4):** `GetParentKey` scans the current parent's live Lua table and compares values by pointer identity. It returns the first matching string with an initial ASCII `A`–`Z`, or the first matching string otherwise. The simulator compares each entry with the child's public table even if the caller supplies a forbidden view. It uses rilua `next` order; its physical hash order can differ from the client. Do not infer a stable winner between equally preferred aliases across the two VMs.

### PTR 12.1.5 Lua math extensions

`retail-12-1-5` registers native `math.clamp`, `isfinite`, `isinf`, `isnan`, `lerp`, `normalize`, `remap`, `round`, `saturate`, `sign`, and `wrap` before `Blizzard_SharedXMLBase/MathUtil.lua` assigns compatibility aliases. The grouped PTR audit covers ordinary numeric behavior, extrapolation, half-away-from-zero `round`, and `[minimum, maximum)` `wrap`, including equal endpoints. `LuaMathExtensionsDocumentation.lua` establishes signatures and stated transformations. Reversed/other degenerate ranges and secret-value propagation lack live-client evidence.

### PTR 12.1.5 runtime identity

Under `client-ptr`, `GetBuildInfo()` derives its reported version and build from the pinned PTR build metadata and returns `12.1.5`, `69594`, and interface `120105`. The date and remaining return slots are temporary simulator defaults, so this documents identity selection rather than a fully live-client-proven `GetBuildInfo()` contract. Retail remains `12.1.0` / `120100`.

### Addon-message prefix registration

`c_api::addon_message_prefixes` owns the environment-local subscription registry
for `C_ChatInfo.RegisterAddonMessagePrefix`, `IsAddonMessagePrefixRegistered` and
`GetRegisteredAddonMessagePrefixes`. All profiles except Wrath publish these
functions. Prefixes retain case-sensitive byte identity; snapshots are fresh
arrays, and duplicate/invalid/full outcomes preserve state. The
[prefix contract](../../specs/addon-message-prefixes.md) records historical limits,
inferred embedded-NUL handling, source pins and focused regression coverage.
Registration does not change outbound logging or deliver incoming events.

### Forever outbound addon messages

`client-wowforever` publishes chat senders from `c_api::registration` and the BattleNet sender from its existing namespace registrar. `c_api::addon_messages` checks types/secrets before consulting current group/guild or nested online game-account state, then appends accepted intent to the existing `SimState.message_log`. No inbound event or legacy-global replacement occurs. See [outbound message contract](../../specs/addon-messages.md) for inferred limits/result mappings, binary-string boundary, independently confirmed bounded 36/36 GREEN and single default fmt/check-offline passes at `255adcbde` (`verify-green.json`). No broader profile or inventory acceptance follows.

### Retail 12.0.5 action spell slot and stat annotation observations

[Action contract and saved combined proof SSOT](../../specs/action-spell-slot-identifiers.md#reconciled-combined-batch5152-parent-green--2026-10-02) records bounded direct-assignment queries for rows229/243; [exact-five stat annotation scope](../../specs/unit-stat-output-restriction.md#batch52-saved-parent-observed-proof--2026-10-02) records unchanged-provider observations for514/500/424/438/498. Native/security/model limits and independent acceptance remain open. See [[patch-12-0-5-api-audit]] for the broader investigation; no audit accounting promotion follows these saved observations.

### Retail 12.0.5 aura spell queries

`c_api::c_unit_aura_spell_queries` owns epoch-gated player/unit spell lookups, independently of aura-instance enumeration. `c_spell::read_spell_identifier_at` shares existing alias-first semantics; aura code exposes only a resolved-ID lookup/DTO helper. Legacy numeric global remains unchanged on every profile, and earlier epochs retain the numeric C player provider. Unit lookup visits existing helpful then harmful records (inferred), with built-in target fixtures only. Public strict validation and conservative secret rejection occur before absent-unit results, without taint mutation/declassification. [Aura spell contract](../../specs/aura-spell-identifier.md) owns exact twelve fixtures, saved pre-producer RED (3 PASS / 9 FAIL), inferred limits and pending parent GREEN/acceptance. No refresh, native visibility or audit credit.

### Retail 12.0.5 cooldown aura spell identifiers

`c_api::c_unit_aura_cooldown_spells` owns the sole `GetCooldownAuraBySpellID` getter under `retail-12-0-5`, registered after aura namespace/state initialization. Actual VM `is_secret_value` rejects all real wrappers even for secure callers; no unwrap, private-payload read or taint mutation occurs. Required actual UTF-8 STRING or finite integral u32 NUMBER (inclusive0/MAX) validation precedes shared `c_spell::read_spell_identifier_at` alias-first resolution. The resolved query key reads only `cooldown_aura_associations.cooldown_spell_ids.get(key).copied()`; output is exactly one public number or nil without recursive resolution. Existing per-environment empty default, aliases and generic records remain unchanged; names/full colored links require explicit lowercase aliases, not a native catalog. Association direction, representations and conservative security are **INFERRED** host-input policy. [Cooldown association contract](../../specs/cooldown-aura-spell-identifiers.md#corrected-compiled-red-and-producer-boundary--2026-10-02) owns corrected saved parent RED3PASS/11genuineFAIL and proof limits; three nil controls are not producer proof. [Saved parent GREEN](../../specs/cooldown-aura-spell-identifiers.md#reconciled-batch47-parent-green--2026-10-02) owns the capability matrix and dirty-source-bound development proof; [Independent373 bounded acceptance](../../specs/cooldown-aura-spell-identifiers.md#independent-bounded-acceptance--2026-10-02) credits exact387 only, with saved210 uniquePASS/startup0[] and dirty provenance. Native acquisition/direction/catalog/AllowedWhenTainted/access/result secrecy remain unknown; not final page/goal/native acceptance.

### Retail 12.0.5 private aura sound removal

`c_api::private_aura_sounds` registers one canonical removal callback after existing aura surfaces: legacy `RemovePrivateAuraAppliedSound` at `retail-12-0-5`, modern `RemoveAuraSound` only at `retail-12-1-0`. Modern registration preserves the actual cached Deprecated chunk's legacy-to-modern alias; no new fallback is installed. Actual VM `is_secret_value` rejects wrappers before type/key access, even for secure callers, without unwrap/private-payload inspection/declassification. Required public finite integral inclusive-u32 NUMBER validation precedes a mutable borrow of the current environment's unchanged `live_ids` set and `.remove`; valid unknown/repeated IDs also return exactly zero values. No alias resolution, caller/combat gate or taint mutation occurs. Both names deliberately use legacy contextual error text; native wording is not claimed. [Sound removal contract](../../specs/private-aura-sound-removal.md#saved-parent-compiled-red-and-producer-boundary--2026-10-02) owns actual saved parent RED0PASS/13FAIL and limits. Fixtures/defaults remain unchanged; [combined batch49/50 saved GREEN SSOT](../../specs/private-aura-sound-removal.md#reconciled-combined-batch4950-parent-green--2026-10-02) owns exact artifacts, dirty provenance and bounded capability matrix. Independent389/acceptance pending; no row promotion. [Space-limit row328](../../specs/string-util-space-limit-security.md) already passes on unchanged raw-NUMBER validation, rejecting opaque secret limits without payload authentication or native permission credit. Representation, no-op behavior and secret rejection are inferred; Add/acquisition, native permissions/results/errors/context parity and playback remain unknown or excluded.

### Retail 12.0.5 aura spell classifications

`c_api::c_unit_aura_classification` owns the defensive getter under `aura-spell-classifications` (Retail12.0.5+, Forever, Era and Anniversary; [Classic proof status](../../specs/aura-spell-classification-identifiers.md#eraanniversary-publication--2026-10-25)); `AuraIsPrivate` remains Retail12.0.5+ only. Both register after aura namespace/state initialization. [Forever publication and original-consumer proof](../../specs/c-namespace-nil-members.md#forever-original-opaque-timer-pair--2026-10-22) closes the original T6 attribution gap. Each reads only a copied resolved-ID record from the unchanged empty-default `aura_spell_classifications.spells` map (or default false flags) and returns exactly one corresponding public boolean. Generic buffs, private instances and cooldown associations supply no classifications. The three classification/cooldown callbacks now share `c_spell::read_public_spell_identifier_at`, extracted from the cooldown getter: actual VM secret rejection without unwrap/payload inspection, then strict public UTF-8 STRING or finite integral inclusive-u32 NUMBER validation before unchanged alias-first resolution. Other resolver callers and cooldown number/nil output remain unchanged; errors name the calling API. No taint mutation, parser, catalog, acquisition or state changes. [Classification contract](../../specs/aura-spell-classification-identifiers.md#saved-parent-compiled-red-and-producer-boundary--2026-10-02) owns saved parent RED0PASS/16genuineFAIL, including private-instance setup reaching the boolean assertion. Fixtures unchanged; [saved batch48 parent GREEN](../../specs/aura-spell-classification-identifiers.md#reconciled-batch48-parent-green--2026-10-02) owns244 unique PASS/startup0 `[]`, dirty provenance and capability limits. [Independent381 bounded acceptance](../../specs/aura-spell-classification-identifiers.md#independent-bounded-acceptance--2026-10-02) accepts exact361/363; [ordinary-public tainted Add359](../../specs/private-aura-anchors.md#exact-add359-bounded-acceptance--2026-10-02) is separate. Representation, empty/miss/public-result and conservative-security policies are inferred; native `AllowedWhenTainted`, acquisition and result secrecy remain unknown. Only those exact rows gain bounded credit; no native or whole-page acceptance.

### Retail 12.0.5 aura dispel color arguments

`c_api::c_unit_aura_dispel_color` owns the sole `GetAuraDispelTypeColor` producer under `retail-12-0-5`; registration follows existing aura namespace initialization. Earlier epochs retain only the cfg-separated original getter, not a fallback. Actual VM `unwrap_secret` authenticates all three documented positions before type/identity validation or lookup, including mixed wrong public types/missing IDs with secret inputs. Actual UTF-8 STRING unit, finite integral signed-i32 NUMBER ID and private-registry `LuaColorCurveObject` identity precede unchanged blocked-inclusive `find_aura_by_instance_id`. Typed `Option<String>` maps None0/Magic1/Curse2/Disease3/Poison4/Enrage9; missing records and unknown strings error. The existing `c_curve_util::evaluate_curve_value` evaluates numeric x and returns real ColorMixin output, propagating helper errors without palette substitution. Authenticated values are explicit stack roots through helper allocations/calls; evaluated color is rooted through actual VM `wrap_secret`, and wrapper rooted immediately. Temporary roots restore on success/error without an intervening GC safe point before returning the result. Existing VM marking traverses generic secret payloads. Only an authentic secret curve wrapper triggers secret-wrapped output; secret unit/ID alone do not. Mapping, representations, miss/errors and wrapper-output policy are **INFERRED**. Curve/DTO/store/block/provider behavior is unchanged; no taint clearing or generic declassification. [Dispel-color contract](../../specs/aura-dispel-color-arguments.md) owns exact row378, sixteen corrected mutation fixtures and historical saved parent compiled RED0PASS/16FAIL at `9a2f15ac878a5b2c804d63867d7ddd92f7d6313a`: all fail shared custom-curve/recovery RGBA, not sixteen independent security boundaries. [Combined saved GREEN](../../specs/aura-dispel-color-arguments.md#reconciled-combined-batch4546-parent-green--2026-10-02): all16 corrected color +12 enumeration +168 controls =196 unique PASS/all13 exits0, startup0 `[]`. Direct RGBA-field correction preserves mutation assertions; original RED and14PASS/2FAIL incidental SetRGBA attempt are historical. Dirty-source-bound proof, not clean revision; independent Rust/security/readability/acceptance pending. Rows378/382 uncredited;241/107/14 unchanged. Native aura access/valid-instance/restricted-output and secret-POINTS propagation remain unmodeled; no full native `SecretWhenCurveSecret`, profile-wide or accounting credit.

### Retail 12.0.5 aura application display count

`c_api::c_unit_aura_display_count` owns the sole `GetAuraApplicationDisplayCount` producer under `retail-12-0-5`, registered after existing aura namespace/state initialization. VM `unwrap_secret` authenticates unit/ID without taint or input mutation; actual UTF-8 STRING and finite integral signed-i32 validation precede lookup. VM `is_secret_value` independently denies NeverSecret minimum/maximum even for secure callers; thresholds require actual finite numbers, omitted minimum defaults2, explicit nil minimum rejects, omitted/nil maximum is unbounded. Existing blocked-inclusive `find_aura_by_instance_id` supplies ordinary typed `applications`; missing/below-minimum yields empty string, strictly above maximum yields `*`, otherwise decimal integer. Representation, min-first/miss/public-output policies are inferred. Model/DTO/block/provider state is unchanged. [Display-count contract](../../specs/aura-application-display-count.md) owns exact rows367–369, fourteen fixtures and saved parent compiled RED14FAIL/0PASS; [reconciled batch43 GREEN](../../specs/aura-application-display-count.md#reconciled-batch43-parent-green--2026-10-01) records 14 display + 80 controls = 94 unique PASS, compile0/336.675s and startup0 `[]`/17.512s. Proof binds producer plus preserved unowned dirty aura-duration diff, not a clean revision; exact hashes/artifacts live in the contract. Independent Rust/security/readability gates and parent acceptance remain pending. Native unit access/valid-instance and conditional output secrecy remain unmodeled; no row/accounting credit.

### Retail 12.0.5 indexed aura arguments

`c_api::c_unit_aura_index_queries` owns `GetAuraDataByIndex`, `GetBuffDataByIndex` and `GetDebuffDataByIndex` under `retail-12-0-5`, registered after existing aura namespace/state initialization. Earlier epochs retain only their cfg-separated original providers, not an alternate runtime fallback. All three documented positions pass VM `unwrap_secret`, then required UTF-8 STRING unit, finite integral signed-i32 index and optional STRING-or-nil filter validation before lookup, including unknown units. Wrappers authenticate/validate filter despite forcing helpful/harmful polarity. Existing `AuraFilter`, parser and `push_aura_at_filtered_index` are exposed without behavioral changes: blocked exclusion, one-based selection, helpful default, polarity-only PLAYER behavior and DTO normalization remain intact. No store/provider state or instance-ID lookup changes. [Indexed argument contract](../../specs/unit-aura-index-secret-arguments.md) owns exact inventory, corrected saved batch42 RED (six controls PASS, six genuine boundary/secret FAIL) and [saved parent GREEN](../../specs/unit-aura-index-secret-arguments.md#reconciled-batch42-parent-green--2026-10-01): 12 fixtures + 68 controls = 80 unique PASS, startup0 `[]`; zero-test admin selector excluded, corrected admin18 included. Independent gates/parent acceptance and six-row accounting remain pending. Strict representations/error policy are inferred; native aura access, restriction state and conditional secret outputs remain unmodeled.

### Retail 12.0.5 aura slot enumeration arguments

[`c_api::c_unit_aura_slot_enumeration`](../../../src/c_api/c_unit_aura_slot_enumeration.rs) owns sole epoch-gated `GetAuraSlots`; earlier epochs retain their original provider without fallback. All four positions pass VM `unwrap_secret` before strict UTF-8 strings/nullable finite f64 validation, store access or token termination, including unused maxSlots. Stack-rooted original wrappers and caller taint are preserved. Existing visible collector/filter and nil-plus-all-instance-IDs output remain unchanged; any valid nonnil token returns zero values. [Row382 contract](../../specs/unit-aura-slot-enumeration-arguments.md) owns historical RED4PASS/8FAIL from the first-attempt color compilation (no extra RED build), [saved combined GREEN](../../specs/unit-aura-slot-enumeration-arguments.md#reconciled-combined-batch4546-parent-green--2026-10-02) with all12 enumeration fixtures PASS, concrete capability matrix and inference/native/pagination gaps; independent acceptance pending. No accounting credit.

### Retail 12.0.5 aura slot arguments

[`c_api::c_unit_aura_slot_query`](../../../src/c_api/c_unit_aura_slot_query.rs) owns the sole `GetAuraDataBySlot` producer under `retail-12-0-5`, registered after existing aura namespace/state initialization. Earlier epochs retain the cfg-separated original provider, not a fallback. Unit retains NeverSecret: VM `is_secret_value` rejects authentic secret wrappers even for secure callers, then strict UTF-8 STRING decoding rejects defaults/coercion. Slot passes VM `unwrap_secret` then finite integral signed-i32 validation before lookup; caller taint and original secret input remain unchanged. Signed representation/no-positive-cap policy is inferred. The existing `push_aura_by_instance_id` gains only crate visibility: blocked-inclusive lookup, helpful-then-harmful order, DTO serialization, store and provider behavior are unchanged. [Slot contract](../../specs/unit-aura-slot-secret-arguments.md) owns exact row376, twelve unchanged fixtures and saved parent RED5PASS/7FAIL; [reconciled batch44 parent GREEN](../../specs/unit-aura-slot-secret-arguments.md#reconciled-batch44-parent-green--2026-10-02) records compile0/270.583s, twelve slot fixtures plus94 controls =106 unique PASS/all exit0 and startup0 `[]`/13.061s on October 2, 2026. Exact commands/hashes/artifacts live in the contract; proof binds producer plus preserved unowned dirty duration diff, not clean revision. Independent verifier/gates and parent acceptance remain pending; row376 pending and totals242 pending/106 bounded/14 partial unchanged. Native access permissions, restricted-output secrecy, validation ordering/errors and all-profile execution remain unproved; no accounting credit.

### Retail 12.0.5 aura instance filter query

`c_api::c_unit_aura_filter_query` owns the sole `IsAuraFilteredOutByInstanceID` producer at `retail-12-0-5`; the former 12.1 globals registration/function is removed. All three required arguments pass VM `unwrap_secret` and strict string/signed-i32 validation before lookup, preserving caller taint and input wrapper secrecy. It reuses unchanged `find_aura_by_instance_id` and `aura_matches_filter_string`, so blocked records remain resolvable and existing polarity/source/filter classification is retained. One public boolean, absent-instance true and representation errors are bounded inferred policies; no state/events change. [Filter query contract](../../specs/unit-aura-filter-query.md) owns corrected parent RED, inventory and subsequent parent GREEN: 14 filter + 47 controls = 61 unique PASS, startup exit0 `[]` at `a881d04`. [Independent bounded acceptance](../../specs/unit-aura-filter-query.md#independent-bounded-acceptance--2026-10-01) records independent335 fresh Rust/security/readability proof and exact rows398–399 credit. `RequiresUnitAuraAccess`, native output/error/missing-instance policy, complete filter vocabulary and cached consumer closure remain gaps; no permission bypass/native parity claim.

### Retail 12.0.5 altered-form query

`c_api::c_unit_aura_altered_form` registers `WantsAlteredForm` into the existing `C_UnitAuras` namespace under `retail-12-0-5`. VM `unwrap_secret` authenticates only the documented unit argument without clearing caller taint; strict UTF-8 string decoding rejects nil and numeric coercion. The unchanged `existing_guid_for_unit` resolver compares the supplied identity with the actual player identity, then reads `PlayerState.wants_altered_form` through an immutable borrow and pushes exactly one public boolean. Defaults/misses and representation errors are inferred simulator policy, not native evidence. No race/stance/legacy-form derivation, dispatch or per-unit store exists. No explicit same-function default was present; the real slot supersedes generic namespace missing-method synthesis without modifying that mechanism. [Altered-form contract](../../specs/unit-aura-altered-form.md) owns the [reconciled batch39 parent proof](../../specs/unit-aura-altered-form.md#reconciled-batch39-parent-proof--2026-10-01), fixture coverage and native gaps. [Independent bounded acceptance](../../specs/unit-aura-altered-form.md#independent-bounded-acceptance--2026-10-01) reconciles controls, startup, Rust gates and exact row407 accounting. Cached UnitUtil consumer remains unmodified; no native or 3D/model-scene closure credit.

### Retail 12.0.5 aura refresh duration

`c_api::aura_duration` registers both duration getters after the existing stub/aura surface at `retail-12-0-5`. Queries select existing public unblocked helpful/harmful collector records by exact unit/instance; they do not use the unfiltered `find_aura_by_instance_id`. Explicit arg3 reuses the C_Spell alias-first resolver; omission uses the matched aura spell directly. Empty environment-local metadata stays unknown, with no current-duration fallback or seeded production data. Both fields are validated before base/refresh output; refresh uses elapsed time, explicit carryover cap and finite-sum rejection. Secret guards precede conversion and unknown shortcuts without declassification/taint changes. [Duration contract](../../specs/aura-refresh-duration.md) owns inferred formula/eligibility/security policies, [saved batch38 parent proof](../../specs/aura-refresh-duration.md#reconciled-batch38-parent-proof--2026-10-01): RED **1 PASS / 17 FAIL**, GREEN **18 duration + 73 controls = 91 distinct PASS**, startup exit0 `[]`. [Independent bounded acceptance](../../specs/aura-refresh-duration.md#independent-bounded-acceptance--2026-10-01) accepted row394 only, including consumer base prerequisite and unknown metadata; two nonblocking LENGTH/COMPLEX_COND suggestions deferred (not zero issues); formula, permanence, nil and strict secret policies remain inferred, not native semantics. Existing spell queries and legacy remain unchanged; row394 bounded, totals 256/92/14 = 362. Production empty metadata returns nil until explicitly supplied; no Blizzard visual/native/all-profile claim.

The later [numeric-instance selector extension](../../specs/secret-selector-aura-duration.md) admits authentic numeric-secret instances locally without widening unit/optional-spell domains or the shared resolver. It preserves existing aura-access checks and ordinary duration output; native aura output restriction and Retail CarryOver remain separate follow-ups.

### Retail 12.0.5 party ping restrictions

`c_api::c_party_info` wires an epoch-gated helper over explicit per-environment `party_ping_restriction: u8`. See [party ping contract](../../specs/party-ping-restrictions.md) for signatures, inferred strict/security policies, corrected compiled seven-fixture RED and [saved batch32 parent proof](../../specs/party-ping-restrictions.md#reconciled-batch32-parent-proof--2026-10-01): seven ping PASS plus 22 controls, startup exit0 `[]` at `77ab2785f`. Independent report accepts bounded saved proof and fresh default fmt/check exit0 with unchanged relevant source hashes despite warning-fixture/docs HEAD advancement; no warning-runtime credit. No ping delivery, permission, event or native `AllowedWhenUntainted` acceptance model is added.

### Retail 12.0.5 party countdown

`c_api::c_party_info::countdown` owns `CountdownRequest` (requested seconds and player GUID/name snapshot); each `SimState` stores an optional record. Epoch-gated `DoCountdown` checks shared lockdown before strict public-duration validation, commits replacement/cancellation before synchronous dispatch, and returns one success boolean. Payload strings remain stack-rooted through callbacks. [Countdown contract](../../specs/party-countdown.md) owns inferred zero-as-cancel, replacement, local no-chat and conservative secret policies plus parent-reported ten-fixture compiled RED at `676e4c25a`. GREEN/acceptance pending. Visual expiry remains with the `GetTime` consumer; no scheduler, native permissions/security/network parity or audit-row closure.

### Retail 12.0.5 party loot method

`c_api::c_party_info::loot_method` translates numeric C enums over existing `SimState.loot_method`; legacy string/raw-index getters and threshold remain unchanged. Earlier epochs retain the static C Group getter. The setter checks shared chat lockdown and public argument types/secrets before resolving modeled party names or the raid player at roster position 1, then commits state and queues a change-only event. See [party loot contract](../../specs/party-loot-method.md) for inferred policies, excluded general raid mapping and saved compiled RED at `1c7af9c03` (0/12). Parent GREEN and acceptance pending; no availability redesign, native security/permissions or audit-row closure.

## FrameRef representation

Current rilua frame representation and identity-slot behavior live in [[frame-surrogate-identity-slot]]. Fixtures should assert frame behavior, not assume mlua-era userdata representation.

## Method Categories (14+ submodules)

| Module | Key methods |
|--------|-------------|
| `methods_core` | GetName, SetSize, GetRect, Show/Hide/IsVisible, SetAlpha, SetFrameStrata, EnableMouse, GetEffectiveScale |
| `methods_anchor` | SetPoint, ClearAllPoints, SetAllPoints, GetNumAnchors, GetPoint |
| `methods_event` | RegisterEvent, UnregisterEvent, RegisterAllEvents, IsEventRegistered |
| `methods_script` | SetScript, GetScript, HookScript, WrapScript, ClearScripts, HasScript |
| `methods_create` | CreateTexture, CreateFontString, CreateFrame, CreateAnimationGroup |
| `methods_texture` | SetTexture, SetAtlas, SetTexCoord, SetVertexColor, SetBlendMode, SetDrawLayer |
| `methods_text` | SetText, GetText, SetFont, SetTextColor, SetJustifyH/V, SetWordWrap |
| `methods_button` | Click, SetNormalTexture, SetPushedTexture, GetFontString, SetButtonState, IsPressed |
| `methods_hierarchy` | GetParent, SetParent, GetChildren, GetNumChildren, GetRegions |
| `methods_meta` | `__index`, `__newindex`, `__len`, `__eq` |

Widget-specific: EditBox (SetMultiLine, SetAutoFocus), Slider (SetMinMaxValues, SetValue, SetOrientation), StatusBar (SetStatusBarColor), Cooldown (SetCooldown), Tooltip (SetOwner, AddLine, AddDoubleLine), MessageFrame (AddMessage), Browser (`NavigateTo`, `NavigateHome`). Browser navigation methods are callable no-result compatibility methods; the simulator does not open external content.

### EditBox programmatic MaxLetters boundary

At `390e560f5`, positive `MaxLetters` truncates programmatic EditBox `SetText` and its shared `SetFormattedText` path to the configured Unicode-scalar prefix before render-cache, cursor/selection, or callback work. The final stored value controls same-value no-op behavior; non-EditBoxes and unlimited limits retain existing behavior. Keyboard overflow still rejects under its separate user-selected policy. Bounded proof covers 51 default-profile cases and 23 Forever-profile cases; totals overlap and are not distinct features. The Forever regression at `tests/editbox_stub_family/max_letters.rs` proves simulator-only clipped secret readout, tainted `GetText`/secret `SetText` denial, atomic failed secret and ordinary-userdata writes, and plain replacement clearing secret origin. `924a44fbc` passes a fresh warning-free Forever check after a `pub(crate)` visibility-only combo-point constant repair. The earlier Forever integration compilation transcript was not retained; linking and Cargo result details are not claimed. The ASCII `hello`/five-letter observation recorded on 2026-02-23 and its installed MaxLetters-five fixture lack exact client-build and historical-hash provenance. Scalar behavior follows the simulator `GetNumLetters` model; native markup/grapheme behavior and `SetText` MaxBytes enforcement remain unverified. No native-game probes ran. [EditBox text position and selection](../../specs/editbox-text-position-selection.md) is the SSOT.

### Scripted Button click lifecycle

At `7b5f40bf3`, public Lua `Button:Click()` rejects `ScriptedInput` before CheckButton mutation or callbacks, then toggles a CheckButton before its enabled/same-button recursion guard. A permitted call dispatches `PreClick`, `OnClick`, then `PostClick` through `get_scripts_for_dispatch`, passing `(self, mouseButton, down)` and defaulting omitted arguments to `LeftButton`, `false`. Handler errors are reported and dispatch continues; the guard is released afterward. Tests-only `8ff05b19a` is RED for six failures, with two new and two existing controls passing; its fixtures cover normal scripts and `HookScript`, not intrinsic-binding order. `/tmp/cross-version-button-click-proof.md` is the bounded evidence, and independent verification is pending. Wowless corroborates Button ordering, arguments, and error continuation only; it has no CheckButton click override. Solarity corroborates toggle-before-guard but differs by propagating handler errors. No native or physical-click parity is claimed. See [Scripted Button clicks](../../specs/button-script-click.md).

### Button enabled-state callbacks

At `1d989b0a3`, public `Enable`, `Disable`, and `SetEnabled` keep committed state visible to callbacks and only dispatch on a state transition. `OnEnable`/`OnDisable` now use `get_scripts_for_dispatch`, which returns registered XML intrinsic precall, normal script/hooks, and intrinsic postcall bindings in that order; errors reach the existing error handler while later bindings continue. Tests-only `960c20b32` is RED in two intrinsic cases; XML `GetScript` queries prove those precall/postcall bindings were registered, while the normal hook-only control passes. Intrinsic `HookScript` restrictions remain unchanged. Independent post-change verification is pending; no native all-profile or vendor/UI behavior is claimed. See [Button enabled-state callbacks](../../specs/button-enabled-callbacks.md).

### XML `OnDoubleClick` script registration

`4d42cb803` includes `OnDoubleClick` in optimized XML method-script collection, so a declaration no longer silently succeeds with no collected handler and bypasses general compilation. Tests-only `0d052b4b2` is RED in three ordinary/runtime method-and-inline cases; its `OnEnter` mixin control passes. `GetScript` and manual handler invocation establish registration and declared side effects, not physical double-click input or native argument conventions. Independent post-change verification remains pending. See [XML double-click script registration](../../specs/xml-double-click-scripts.md).

### ScrollFrame script bindings

`2cc079507` routes changed horizontal scroll, vertical scroll, and range events through registered precall, normal/hooks, then postcall bindings. It removes the normal-only lookup and automatic `*_Intrinsic` property invocation, so unregistered properties do not run. `1c66baffc` registers the three declarations in ordinary and runtime-template creation. Original RED `1e4706e2a` / `c46c6f76d` showed three registration failures and one bogus-property invocation; normal hooks were already covered. Final `c82ed91af` proof validates 60 unique relevant cases, including ordinary XML and cached EventScrollFrame callbacks with zero recorded Lua errors. `0c913d2ed` gives inline XML bodies local `offset`, `xrange`/`yrange`, or `delta` before the body while retaining `...`; it does not change method/function bindings. Historical tests-only `6b63be464` was RED in three wrong-value cases. The [inline-scroll contract](../../specs/xml-scroll-arguments.md) now retains saved three-case PASS, separate from source equivalence and the enclosing suite FAIL. The three new alias cases are error-clean; the prior 46 behavioral passes were not error-clean because five FauxScrollFrame diagnostics came from `function=""` resolving `_G` to a table, not shared environment or ScrollBox state. `3e67e7b6e` has bounded default-profile GREEN proof for ordinary normal and explicit runtime precall/postcall clearing, retaining other bindings, nonempty behavior, and cached FauxScrollFrame behavior across 47 test instances. The pre-fix RED did not independently reach postcall/retained assertions. Intrinsic-default selection, whitespace-only classification, and `method=` precedence are source-inspected only; physical input, native semantics, and full-profile behavior remain unverified. [ScrollFrame script bindings](../../specs/scrollframe-script-bindings.md), [Inline XML scroll arguments](../../specs/xml-scroll-arguments.md), and [XML empty script-function clearing](../../specs/xml-empty-script-clearing.md) are the bounded contracts.

### SetParent cycle rejection

Public Lua `SetParent` runs its existing protected-state and forbidden-aspect guards before the shared hierarchy helper walks the proposed parent's `parent_id` ancestry. It rejects a self or descendant parent before animation reparenting or hierarchy mutation. Commit `818fe8d59` proves self and descendant rejection before mutation, plus four grouped controls: valid reparenting, nil parent, same-parent child-count preservation, and region enumeration. This is not a guarantee for other parent writers or every preexisting malformed hierarchy graph; native error wording is unverified, and the tests require only that the simulator error contains `cycle`. See [SetParent parent cycles](../../specs/set-parent-cycles.md).

### SetParent effective-visibility callbacks

After those existing guards and the hierarchy mutation, public `SetParent` compares effective visibility. Commit `676cda72e` delivers child-first `OnShow`/`OnHide` only on a change, without changing local shown flags; locally hidden descendants remain silent. It suppresses stale callbacks after handler-driven reparenting and continues to the parent binding after a handler error. The targeted public-method batch is GREEN 6/6 in `/tmp/cross-version-reparent-final-targeted.log`; independent verification after `1fcdb52b2` passes 19 scoped cases plus format/check/readability; `/tmp/cross-version-reparent-visibility-proof.md` records exact scope. Wowless `api.lua:106-126` plus `visibility.lua` corroborates the modeled public transition and child-first traversal only, not native-client behavior. Other parent writers are excluded. See [visibility script dispatch](../../specs/visibility-script-dispatch.md).

Model-family widgets (`Model`, `ModelScene`, `PlayerModel`, and related model frames) expose the Lua surface needed by Blizzard code, but 3D rendering is intentionally out of scope. Visual-only calls such as `ClearFog` are callable no-ops; modeled object state and actor methods remain separately documented where supported.

### Region mouse-over presentation boundary

`b6bb2f710` applies the shared ScrollFrame presentation translation to `Region:IsMouseOver` after its logical-rect, visibility, and mouse-enabled guards and before bounds/margin comparison. It changes the bounds checked by that public query for a designated scroll-child subtree; `GetRect` remains a logical-layout query and optional margins remain preserved. This does not add viewport clipping or intersection behavior, and native query semantics remain unverified. Independent verification passes the bounded query scope; [ScrollFrame presentation offsets](../../specs/scrollframe-presentation.md) records the 35-case and format/check evidence, separately from the prior 52-case render/hit ledger. Cached MapCanvas calls query its viewport, not a scrolled child, so they do not demonstrate this mismatch. See [[widget-system]].

### Texture identity

For known WoW texture paths resolved by the bundled texture manifest, `Texture:GetTexture()` and `Texture:GetTextureFileID()` return the numeric fileDataID, while `Texture:GetTextureFilePath()` preserves the source path. Use `GetTextureFilePath()` when an assertion needs the authored path rather than the numeric texture identity. Current proofs include `Interface\\TargetingFrame\\UI-Classes-Circles` → `237669` and `Interface\\ICONS\\INV_Misc_QuestionMark` → `134400`.

## Global Functions

**Explicit unit roles** — Source-inspected 2026-10-12: `globals/real/unit_roles.rs` defines three `UnitRole` values; environment-owned GUID-to-optional-role state backs existing group-role getters and current Retail/PTR enum/string setters in `unit_roles_assignment.rs`. Original VM arguments are authenticated before setter parsing; getter outputs retain existing identity-secrecy finishing. Mutation precedes synchronous notification through [[event-system#Explicit unit role notification]]. [Contract/source/caller SSOT](../../specs/unit-role-assignment.md) owns policies and proof limits: historical 13 genuine missing-raw-setter RED cases; bounded 13/13 GREEN, exit0, at `080833f1d`, including unchanged popup and whole RolePoll accept handlers. No native or full XML/menu/startup acceptance claim. Vendor None-radio behavior unchanged.

**Pending spell confirmations** — `globals/real/spell_confirmation_prompts.rs` copies validated host fields into an empty-default `SimState` map before synchronous dispatch, then returns fresh stack-rooted query snapshots. Accept/decline delete only the numeric spell identity. Mainline 12.0.5+ registration excludes the separately cfg-selected historical/nonmainline inert query. [Contract](../../specs/spell-confirmation-prompts.md) owns mapping, inferred policies and saved missing-surface RED and bounded independent six-case PASS; producer `b07fc61f6` has bounded independent acceptance at compiled/docs snapshot `329eabfbb`, with default fmt/check recorded in the contract. Security/rooting remain source-only; parent startup is separate from independent proof, and combined batch16 test compilation still failed. No native or whole-page completion.

**Party connection input** — Active `admin.rs` registration exposes the shared setter; `PartyMember.connected` feeds party-token and aggregate queries. Mutation precedes synchronous edge dispatch with no state borrow held. Non-party token behavior remains unchanged. [Contract](../../specs/party-connection.md) owns cached payload evidence, inferred semantics, actual six-case RED, eight-case GREEN plus 47 controls, independent bounded acceptance and snapshot-scoped default Rust gates; parent startup is saved evidence, not independently verified, and concurrent unrelated test edits are excluded; no native or source-accounting completion credit.

**Core overrides** — `print` appends to `SimState.console_output`; `ipairs` iterates frame children; `getmetatable` returns a fake metatable exposing all frame methods; `string.format` maps `%F` → `%f` for LuaJIT compatibility.

**Unit GUID presence** — Since `2938de6e1`, public `UnitGUID(unit)` uses the shared existing-identity resolver. It returns one Lua `nil` when the token has no modeled unit presence or resolves only to the internal unknown/empty identity; modeled player, assigned target/focus, and active party identities remain strings. The initial six-case group was RED at tests-only `147a6a776` (four missing-identity failures; two present-identity controls). Independent verification passes all six within 79 unit API cases, 24 targeting controls plus a nested consumer, format/check and readability; `/tmp/cross-version-unit-guid-verification-ledger.md`. The targeting fixture logs 12 missing-dependency Lua errors despite passing assertions; no clean full-UI claim. Wowless's `UnitGUID.lua` supports the bounded modeled rule (`unit and unit.guid or nil`). Cached retail and Mists `Deprecated_ArenaUI.lua` consume GUID truthiness, but its remote-update comment explicitly distinguishes this from `UnitExists`; no native-client behavior or UnitExists equivalence is claimed. See [Unit GUID presence](../../specs/unit-guid-presence.md).

**Unit identity equality** — Since `bfa742675ec489e1bfb3f2a42e0c4d3d4369d555`, `UnitIsUnit` compares resolved existing modeled GUIDs, rather than token text. Player, assigned target/focus, and active party aliases may therefore compare equal; a missing identity never compares equal, including two absent tokens. Pet and vehicle tokens receive no fabricated identities. Tests-only `1787bd5f76007c12132fa7c4f65f5fa9fabc6f7e` is RED 4 failures / 2 controls; bounded independent proof is GREEN: 83 `unit_api::` cases, 24 `targeting_verbs::` cases plus one nested consumer, format, check, and readability. `/tmp/cross-version-unit-identity-verification-ledger.md` records exact scope; authorized source remained unchanged through docs-only `33155da3e`. The targeting fixture still emits 12 Lua dependency errors with unestablished provenance, so this is not clean full-UI proof. Cached retail `Blizzard_UnitFrame/Mainline/TargetFrame.lua` calls `UnitIsUnit("target", "player")` for SELF-menu selection, which is consumer evidence only. Native behavior and same-name distinct-identity fixtures are unverified. See [modeled unit identity equality](../../specs/unit-identity-equality.md).

**Build options** — retail 12.1 `GetBuildOption("RestrictedAuraAPI")` returns `true`, selecting current forbidden aura templates; unknown options return `nil`.

**Aura instance enumeration** — `C_UnitAuras.GetUnitAuraInstanceIDs` returns filtered, optionally sorted/limited IDs from existing public aura state; `C_UnitAurasPrivate.GetAllPrivateAuraInstanceIDs` returns copied IDs from the private list. The matched-filter boolean belongs to Blizzard's source wrapper (public true, private false), not either native return tuple. `UnitAuraSoundTrigger` and metadata are initialized before secure-environment copying. See [contract and native sources](../../specs/unit-aura-instance-enumeration.md); five focused behavioral tests pass, without claiming new aura acquisition or secret-access policy.

**CreateFrame** — Parses type/name/parent/template, registers frame, links parent-child, inherits strata/level, creates widget type defaults, applies templates, returns FrameHandle. `DoesTemplateExist(name, templateType)` queries only the registered XML template registry; it does not load files or infer templates from globals. See [template existence](../../specs/template-existence.md).

**CreateWindow** — Returns a frame-backed `SimpleWindow` for Blizzard external-tool panels. The second argument initializes topmost state; `SetWindowSize`/`SetMinSize` enforce dimensions, `IsTopmost`/`SetTopmost` expose the modeled flag, and `Close` hides the frame. `SetTitle` and `SetFocus` are callable no-ops; popup-style, position, and focus persistence are not modeled. Owner frames use `SetWindow`/`GetWindow` and ordinary anchoring.

**Font system** — `CreateFont()` and standard fonts use Lua tables with `__fontPath`, `__fontHeight`, and `__fontFlags` keys. FontString snapshots prefer those fields to the XML aliases (`__font`, `__height`, `__outline`). A registry table preserves named Font identity independently of `_G`. `Font:GetFontObject()` reads the source without allocating one; `SetFontObject()` rejects a loop without replacing the source. On Retail, Forever, and PTR, a Font's userdata token holds its script-object state; it has no widget ID. This does not establish full native Font access enforcement or exact object-table contents parity.

**Versioned UI strings and enums** — `register_all_ui_strings()` combines generated global strings with static compatibility data. The 12.1 compatibility table registers 70 strings under cumulative `retail-12-1-0`, including PTR: 45 existing strings, 16 Social UI compatibility labels from `cfec8576b`, seven ChatFrame combat-audio format strings from `43075580b`, and two ChatFrame combat-audio command names from `abcfb395b`. None of those compatibility-string groups was captured by the existing 49-candidate live probe. The Social UI labels keep `Blizzard_SocialUIShared` tag/presence tables populated; the seven ChatFrame strings support unconditional `:format(min, max)` calls, and the two command names are passed to `AddCommand` and normalized with `string.lower` during `TextToSpeechCommands.lua` preload. `cfec8576b` also publishes `Enum.SocialUIPresenceType` (`Unknown=0` through `AppearOffline=5`) and metadata (`0..5`, six values); `8f070a410` publishes `Enum.SocialUIBlockType` (`None=0`, `Ignore=1`, `BattleNetInviteBlock=2`) and metadata (`0..2`, three values). `9555a7649` publishes the generated `Enum.CooldownViewerSound` contract (`0..93`, 94 values) and metadata. `4d90beffd` publishes generated `Enum.RaidDispelOverlayType` (`Disabled=0`, `UseDebuffColor=1`, `UseBlack=2`) and metadata for `CompactUnitFrameOptions`; it does not model raid-dispel overlay rendering. `ec0e21537` publishes `Enum.RecentAlliesFriendTag` (`0..5`) with metadata and sparse `Enum.RolodexType.LegacyFriend=23`, preserving `21`/`22` gaps with metadata (`MinValue=0`, `MaxValue=23`, `NumValues=22`) for separate `Blizzard_RecentAllies` preload tables; Recent Allies service/search behavior remains unmodeled. `6eae179ff` publishes generated `Enum.CustomAuraButtonDispelTypeTextureStyle` (`Border=0` through `CustomAsset=4`) with metadata so `Blizzard_Deprecated/Deprecated_12_1_0.lua` can construct AuraButton border-style aliases when deprecation fallbacks load; texture and rendering behavior remain unmodeled. `e3806caba` publishes generated retail-12.1 `Enum.HousingResult` (`0..111`) with metadata (`MinValue=0`, `MaxValue=111`, `NumValues=112`) before the stale missing-enums fallback, allowing `Blizzard_HousingTemplates` to build `HousingResultToErrorText`; housing operations and result strings remain unmodeled, and the 12.0.0 contract is unchanged. `db678a399` publishes the current wowt-global-dataset `Enum.HouseSettingFlags` bitmask (`None=0` through `BlueprintExportParty=16384`) with metadata (`MinValue=0`, `MaxValue=16384`, `NumValues=16`) before that fallback; `Blizzard_HousingData` uses the four non-`Anyone` blueprint-export flags in `HousingAccessTypeStrings`. Housing access/export behavior and strings remain unmodeled, and the pre-12.1 contract is unchanged. `045c9fa19` publishes generated `Enum.HousingBlueprintType` (`None=0` through `Exterior=4`) with metadata (`MinValue=0`, `MaxValue=4`, `NumValues=5`) for current `Blizzard_HousingData` blueprint-type label tables. `432d357a1` publishes generated `Enum.HousingBlueprintUnmetRequirementFlags` (`InsufficientBudget=1` through `HouseSizeLocked=128`, eight members and no `None`) with metadata (`MinValue=1`, `MaxValue=128`, `NumValues=8`) for its blueprint-requirement text table. `665f5a31b` publishes generated `Enum.HousingBlueprintContentType` (`None=0` through `Other=6`) with metadata (`MinValue=0`, `MaxValue=6`, `NumValues=7`) for its final content label table; housing blueprint validation, operations, and strings remain unmodeled. The 12 probe-proven nil globals remain absent rather than receiving placeholders or aliases.

**Profile enum publication and display queries (2026-12-19, lane H)** — `env_init/enums.rs` updates `HousingResult`, `BonusStatIndex`, `Cursormode`, `FragmentID`, and `PhotoSharingUploadStatus` from the active profile's declarations. Forever uses its pinned `PlayerHousingConstantsDocumentation.lua`, `ItemConstantsDocumentation.lua`, `CursorConstDocumentation.lua`, `WowCSConstantsDocumentation.lua`, and `ImageSharingConstantsDocumentation.lua`; the last table is shared with Retail's current cache. Forever declarations agree with Wowless `74352f0` `wowf/enums.yaml`; Retail HousingResult and PhotoSharingUploadStatus also agree with `wow/enums.yaml`. Retail/PTR Wowless additionally lists `FragmentID.RemoteMirrorState = 45`, but the selected Blizzard declarations and consumers omit it, so it remains unpublished. Corrections replace changed members and remove superseded names without discarding existing table identity. These are documented constants, not claims about unknown native runtime transitions. `env_runtime.rs` binds `GetScreenWidth`, `GetScreenHeight`, and `GetPhysicalScreenSize` directly to the live `SimState` screen metrics and `UIParent` effective scale, preserving the upstream native-function contract and the existing scaled-canvas values.

**Object pools** — `CreateFramePool`, `CreateFrameFactory` (multi-template), `CreateObjectPool` (generic acquire/release).

**Utilities** — `wipe()`, `tinsert/tremove()`, `CopyTable()`, `MergeTable()`, `Mixin()`, `CreateFromMixins()`, `getglobal/setglobal()`, `loadstring()`, `strsplit()`. Both `string.split(...)` and string `:split(...)` accept Blizzard's delimiter-receiver form, including empty and equal-length punctuation inputs, while retaining ordinary input-first behavior.

**Security** — `issecure()`, `securecall()`, `securecallfunction()`, `securecallmethod()`, `forceinsecure()`, `hooksecurefunc()` (from Elune or fallback stubs). The read-only `debug.isglobalindex()` query reports whether the active `_G.__index` invocation came from a syntactic global load; its VM-scoped provenance excludes explicit `_G` table reads and restores across nesting, errors, and coroutine swaps. `C_ClickBindings` has a modeled per-environment interaction profile with inferred, not native-proven, unmodified defaults; `ExecuteBinding()` remains inert. The [click-binding interaction profile](../../specs/click-binding-interaction-profile.md) is the current contract and proof SSOT.

**Modeled legacy globals** — `ClearTarget()` clears the current target and returns `true` iff a target existed; it returns `false` when no target was set and preserves the `PLAYER_TARGET_CHANGED` event. `IsTimerunningEnabled()` and `GetRemainingTimerunningSeasonSeconds()` read the simulator's Timerunning season state; the countdown is zero when no season is active. `GetGuildTabardFiles()` is registered on retail as well as classic profiles and returns the modeled guild-tabard file tuple used by Blizzard's guild-bank UI. The temporary `Kiosk` namespace defaults `IsEnabled()` and `IsCompetitiveModeEnabled()` to `false` and `GetKioskLoginInfo()` to three `nil` values while preserving existing members.

**Guild panel toggle ownership** — `ToggleGuildFrame()` remains a simulator fallback on non-retail profiles. Retail leaves the global unpublished by the simulator so `Blizzard_Communities` supplies the canonical implementation after loading; a bare retail environment therefore has no `ToggleGuildFrame`, while reduced fixtures must load that addon before invoking it.

**Settings panel surface** — The post-load temporary workaround in `settings_surface_defaults.rs` reconciles the canonical `_G.SettingsPanel`/`Settings` pair when Blizzard replaces either surface. It adds only absent category IDs and `Settings.OpenToCategory`, preserving existing members; reapplying it is idempotent for the same panel identity. Retail 12.1 also pins the 13 housing Settings labels/tooltips required for the canonical Interface registrant to finish. `C_SettingsUtil.OpenSettingsPanel(categoryID, scrollTarget)` is modeled: it forwards to `SettingsPanelMixin.OpenToCategory(SettingsPanel, categoryID, scrollTarget)`, defaults an absent category ID to `0`, and is a no-op if either required surface is absent. `C_SettingsUtil.NotifySettingsLoaded` remains unsupported; category/element scrolling semantics beyond the supplied target remain unmodeled.

**Focused compatibility boundaries** — `EJ_SetLootFilter()` accepts integer Lua values and numeric strings locally; nil, invalid, and non-integral inputs become zero without changing global argument coercion. Chat startup assigns `DEFAULT_CHAT_FRAME` whenever `ChatFrame1` exists, while `ChatFrame1.editBox` remains conditional on `ChatFrame1EditBox`. Temporary chat-window state also backs `SetChatWindowName()` and `SetChatWindowDocked()` round-trips through `GetChatWindowInfo()`; these fields remain in the compatibility table until saved chat-layout state is modeled.

## Current pet-hover and follower-instance models — bounded runtime proof

`8a2f7daf9` replaces PetJournal hover no-ops with environment-owned selection in [c_pet_journal_hover.rs](../../../src/c_api/c_pet_journal_hover.rs), installed after the existing namespace registration. Original VM argument authentication and strict string extraction precede mutation; [pet-hover spec](../../specs/pet-journal-hover.md) owns policies, consumers and evidence.

`e9f6a81a3` replaces constant-false follower membership with a live read of existing instance ID and dungeon classification in [c_lfg_info.rs](../../../src/c_api/c_lfg_info.rs). The existing [host zone API](../../admin-api/zone.md) supplies the optional current ID; [follower-instance spec](../../specs/in-lfg-follower-dungeon.md) owns replacement policy and bounded cached-caller coverage.

The four-producer pre-fix run at `080833f1d` selected 28 cases: 1 PASS / 27 genuine missing-behavior FAIL. Pet8, texture6 and addon6 all failed; follower had 1 control PASS / 7 FAIL. Downstream assertions were not all reached. Sealed Retail integration compiled at `e3978fd48196f4ee5e2cd5ec54e5ccda8b1a24bd` passes addon6 + follower8 + petAPI2 + petstate6 + texture6 = **28/28 PASS, zero FAIL**, exit0 for each selector. Bounded regressions pass instance outputs3 + LFG membership1 + disabled-loader3 + namespace-freeze1 + atlas10 + empty-clear1 = **19/19 PASS**, exit0 each. Integration runs disable CASC and sound. Separate sealed normal-binary startup ran once under timeout90 with `--no-addons --no-saved-vars`, CASC/sound disabled: exit0, `[]`, zero unique Lua errors and no warning lines reported. This does not claim warning-free compilation: the seal records six dependency-manifest deprecations. Proof excludes later receiver repair `7ec9c049a` and new test scaffolding; no latest-HEAD, native or full-suite acceptance. Public receipt retention remains pending; only revision and scope are cited here. Earlier VertexColor6/role13 GREEN is separate proof, not evidence for these producers. [Texture model](widget-system.md#actual-texture-file-dimensions--bounded-runtime-proof) and [addon namespace model](addon-loading.md#opted-in-addon-namespace-access--bounded-runtime-proof) complete this scope; specs own contracts and native unknowns. No whole-suite or completion claim.

## C_* Namespaces

### Retail GlobalColor catalog

[Retail `C_UIColor.GetColors`](global-color-catalog.md) records the generated Retail DB2 snapshot, dual-environment publication, and native/runtime evidence limits.

### Binary addon encoding

C_EncodingUtil provides Base64, compression and CBOR transformations over raw
Lua string bytes. The reference covers supported formats, resource limits, the
QuestieDB consumer test and migration of the legacy Delves companion CVar.
[Binary encoding](binary-encoding.md)

### Retail 12.0.5 base-spell specialization security

`815456e84` promotes the existing `C_Spell.GetBaseSpell` publication to the common C_Spell query registration under the literal shared Cargo capability `base-spell-relationships`, enabled by `retail-12-0-5` and `client-wowforever`. Existing `BaseSpellRelationships` is an empty-default per-environment host map: omitted/nil/zero specialization selects current specialization, explicit specialization selects its exact relationship, and an absent relationship returns the supplied spell ID under the documented identity contract. Public numeric/name resolution remains unchanged. Shared model/publication does not add a catalog, traversal or alias data; earlier profiles remain default-unpublished (static wiring, not execution proof).

Retail 12.0.5 alone authenticates raw arg2 through actual VM secret metadata and rejects NeverSecret violations before arg1 validation/resolution or model access. Forever retains its old public behavior, conservative arg1 rejection and secret-validation order. Arg1 AllowedWhenTainted parity remains unmodeled; no declassification or annotation credit. [Exact295 spec SSOT](../../specs/base-spell-specialization-security.md) owns requirements and current proof; [existing Forever base SSOT](../../specs/spell-base.md) owns historical focused proof/replay and native-policy limits, not current Forever execution.

Compiled pre-producer RED at `a920153ef` is **0 PASS / 20 FAIL**: fallback returns one nil; public-result cases reach `public numeric base`, security cases reach `secret spec denied`. Downstream relationship/taint/recovery/GC assertions are not RED-proven. Five unused-helper warnings came from the input scaffold's missing registration; producer wiring is expected to consume that chain, but warning clearance is unverified. No producer GREEN, current Forever execution or acceptance claim. Current supplied accounting remains **199 pending / 148 bounded / 14 partial / 1 metadata = 362 IDs; 68 capabilities**; row295 pending. Batch62 exact330/331 final artifact passed, pending main acceptance; no accounting promotion here.

**Base spell aura secrecy** — `C_Secrets.GetSpellAuraSecrecy` uses generated native aura attributes and the existing spell-identifier resolver, not a combat-policy guess. Dual-flag data is retained and rejected explicitly when queried. `UnitIsPlayerControlledOrGroupMember` implements only the documented player/pet/vehicle and bounded party/raid token families used by current aura filtering. Four secrecy and three token-classification focused cases passed; conditional aura secrecy enforcement remains unmodeled. See [secrecy](../../specs/spell-aura-secrecy.md) and [controlled-player tokens](../../specs/unit-player-controlled-or-group-member.md).

**Aura object identity and forbidden aspects** — Duration bindings and scalar/color curves are validated userdata handles. `Assign`/`Copy` copy binding configuration while retaining documented object handles; `securecopy(options)` preserves registered binding/curve handles without accepting copied tables. XML forbidden-aspect names resolve through active enums; creation-time hierarchy/layout propagation applies to literal/runtime templates and new children. Focused duration (6), curve (9), and forbidden-aspect (4) cases passed; dynamic propagation over existing graphs and unsupported curve modes remain unmodeled. See [duration binding](../../specs/duration-text-binding.md), [curve objects](../../specs/curve-objects.md), and [forbidden aspects](../../specs/forbidden-aspect-inheritance.md).

**Action textures** — `041c8235a` routes legacy `GetActionTexture` and `C_ActionBar.GetActionTexture` through shared `c_action_bar::action_texture_path`: an assigned macro reads its nonempty `MacroInfo.icon`; otherwise the spell path is retained. Independent verification covers edit, move, clear, deletion, empty-icon and spell queries: four macro-query/profile cases and 25 inventory controls, plus format/check/readability. Native icon evaluation and rendering remain unclaimed. See [macro action textures](../../specs/macro-action-textures.md).

C_Timer (After, NewTimer, NewTicker), C_Map (stub), C_Item (`IsConsumableItem`, `IsEquippableItem`, and `IsItemInRange` are state-backed; other listed item methods remain mixed implemented/stubbed), C_Container (`GetBagSlotFlag`, `SetBagSlotFlag`, `GetBackpackAutosortDisabled`, and `GetBackpackSellJunkDisabled` share state-backed bag-slot flags), C_Spell (`GetSpellQueueWindow()` reads the current `SpellQueueWindow` CVar and returns its numeric value when parseable), C_System (GetLocale → "enUS"), C_EditMode (GetLayouts), C_CatalogShop (`GetVCProductInfos()` returns a fresh empty table), C_ChromieTime (retail/PTR empty-state queries and no-op actions), C_SettingsUtil (`OpenSettingsPanel` forwards to the current `SettingsPanelMixin.OpenToCategory` surface), C_StringUtil (decimal escaping plus retail-family format/pattern escaping and conditional wrapping), C_Quest, C_AchievementInfo, C_ClassTalents, C_Guild, C_LFGList, C_Mail, C_ActionBar — most return nil/false/0 stubs.

**C_StringUtil boundary** — `EscapeDecimalNonPrintables` preserves valid UTF-8 and replaces ASCII control bytes except tab/newline/carriage return, plus invalid UTF-8 bytes, with decimal escapes. On retail and PTR, `EscapeLuaFormatString(text)` doubles `%`; `EscapeLuaPatterns(text)` prefixes each Lua pattern character (`^`, `$`, `(`, `)`, `%`, `.`, `[`, `]`, `*`, `+`, `-`, `?`) with `%`; and `WrapString(infix, prefix, suffix)` treats missing optional affixes as empty strings and returns `""` for an empty infix. All three preserve other Lua string bytes, including NUL and invalid UTF-8. Local `StringUtilDocumentation.lua` establishes signatures and transformations only, not live-client error, taint, or secret-value behavior.

**Guild management** — `C_GuildInfo.Invite(name)`, `Uninvite(name)`, `Promote(name)`, and `Leave()` share the state-backed handlers used by the deprecated `GuildInvite`, `GuildUninvite`, `GuildPromote`, and `GuildLeave` globals. They update the simulated guild roster/identity and emit the existing roster event behavior. Other `C_GuildInfo` management methods, including `Demote`, `Disband`, `SetLeader`, and `RemoveFromGuild`, remain unsupported because their distinct rank, leadership, disband, or GUID-backed semantics are not modeled.

**Profession specialization boundary** — The temporary `C_ProfSpecs` fixture reports `SkillLineHasSpecialization(164) == true` for the modeled Blacksmithing skill line and `false` for unrelated skill line 165. It does not claim authoritative profession specialization-tree behavior: `GetChildrenForPath()` and the backing path/tree state remain unmodeled. **VERIFIED locally:** the full Professions specialization-panel integration test stays active only under `optional-tests`; do not supply guessed node data.

**Pet-battle breed quality boundary** — Temporary Lua-owned `C_PetBattles` sample state seeds the five displayed pets with `Enum.BattlePetBreedQuality.Rare` (`3`). `GetBreedQuality(owner, petIndex)` returns that numeric seed or `0` for an absent pet, letting current `PetBattleFrame` OnLoad render rarity without a nil value. This is not a pet-battle model: ownership, breeding, capture, combat outcomes, and live battle data remain unmodeled.

**Housing owned-house list boundary** — Retail exposes a supplied `HouseInfo` list through `C_Housing.GetPlayerOwnedHouses`; every call queues its own `PLAYER_HOUSE_LIST_UPDATED` response for a later timer tick. The host input is `A_Admin.SetPlayerOwnedHouses`. Event timing and request behavior are **INFERRED (R88fj; native evidence pending)**; the list and event payload use the pinned API shapes. PTR retains its existing temporary empty-list bridge. Forever does not select the dashboard TOC: it allows only `standard`, while `active_game_types()` admits `camelot` and `mainline` for Forever.

### `C_PlayerChoice` (PTR 12.1)

`C_PlayerChoice` is a state-backed deterministic compatibility model. `GetCurrentPlayerChoiceInfo()` returns nil with the default empty state or a documented `PlayerChoiceInfo` table with nested options, buttons, and currency/item/reputation rewards when `SimState.player_choice.current` is seeded. `GetNumRerolls()`, `GetRemainingTime()`, and `IsWaitingForPlayerChoiceResponse()` expose local query state. `SendPlayerChoiceResponse()`, `RequestRerollPlayerChoice()`, and `OnUIClosed()` record local mutator intent. This does not model retail timing, server validation, reroll economics, or live service values.

**Active voice channel type** — `C_VoiceChat.GetActiveChannelType()` reads `SimState.voice_chat.active_channel_id`, finds the matching channel, and returns its numeric `ChatChannelType`. It returns one `nil` result when no channel is active or the active ID is stale; it does not synthesize a channel type. This documents only the state-backed query, not broader voice-service authentication, push-to-talk, or transcription behavior.

**Speak For Me activity** — The [supplied-input contract](../../specs/voice-speak-for-me-active-input.md) owns state, consumer requirements and [query-only profile publication](../../specs/voice-speak-for-me-active-input.md#documented-profile-publication). [Current voice preservation](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/voice-speak-for-me-active-2026-10-13/README.md#current-preservation-checkpoint--2026-10-13) owns revision-scoped Retail/PTR execution PASS and separate preservation retention status; [profile proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/voice-speak-for-me-active-2026-10-13/README.md#new-profile-green-runtime--2026-10-13) owns Mists/WoW Forever query-only GREEN and bounded profile retention PASS. [Separate performance evidence](../investigations/integrated-source-and-factory-proof-2026-10-09.md#separate-perf2-checkpoint--2026-10-13) does not establish voice/native acceptance.

**Spell queue window** — `C_Spell.GetSpellQueueWindow()` reads the simulator's current `SpellQueueWindow` CVar, so `SetCVar("SpellQueueWindow", value)` changes the returned numeric value. An unavailable or non-numeric CVar value returns `nil`; the deprecated `GetMaxSpellStartRecoveryOffset` and `GetSpellQueueWindow` globals reference the same C API function object.

**Spell descriptions** — `C_Spell.GetSpellDescription()` and `C_TooltipInfo.GetSpellByID()` both route through `src/spell_description_resolver.rs` before text reaches Lua or tooltip lines. The resolver expands Blizzard DB2-style tokens such as `$s1`, `$<damage>`, `$<dmg>`, `$<shield>`, `${...}` arithmetic, `$STR`, `$INT`, `$AP`, `$MHP`, and simple conditional control tokens against `SimState` player stats and the simulator's spell-effect model. AP-scaled Paladin/Demon Hunter formulas are grounded in the local SimulationCraft dump (`~/Repos/simc/SpellDataDump/allspells.txt`): Avenger's Shield uses `1.55 * AP`, Crusader Strike `1.4 * AP`, Shield of the Righteous `0.95 * AP`, Eye Beam `$<dmg>` uses `10 * 0.4026 * AP`, and Shield of Vengeance `$<shield>` uses `30% max health * (1 + versatility damage)`. This keeps spellbook/tooltips from showing raw `$...` placeholders and prevents tooltip-only one-off replacements from drifting away from the C API surface.

### Spell subtext

Retail, PTR and Forever expose `C_Spell.GetSpellSubtext` for queries such as
RXPGuides spell training. The lookup accepts a numeric ID, a spell link, a spell
name or a name qualified by subtext. A known spell returns one string, including
an empty string for a spell without subtext. An unknown spell returns zero values.
Forever rank names are resolved through its profile spell catalog. [Spell subtext
probes](../../../tests/c_spell_probes.rs)

### Forever supplemental spell metadata

The spell lookup facade checks the profile catalog before its supplemental
records. Two Forever-only records supply the native spell names Wowhead Looter
uses as keys in its reputation table.

| Spell ID | Name | Icon file data ID | School mask | First implicit target |
|---|---|---|---|---|
| 24705 | Invocation of the Wickerman | 135462 | 1 | 21 |
| 30754 | Cenarion Favor | 136086 | 1 | 25 |

Both native subtexts are empty. The records come from wowf 1.60.1.70685, build
key `002a8047a7c3a53de5e981936db76cce`. SpellName, Spell, SpellMisc and
SpellEffect layouts are `782EE721`, `E3D134FB`, `434B3607` and `5362E3D4`.
Selection uses difficulty 0 and effect index 0. The pinned DB2 decoder
validates the selected column ranges against zero-filled data.
[Pinned DB2 tables](../../../src/blizzard_ui_sync/forever_spells.rs)

The generator retains these IDs in `ADDON_COMPAT_SPELL_IDS` so future runs
read the records from their input catalogs. The legacy query returns nil for
rank. Set `WOWHEAD_LOOTER_PATH` to also run the selected addon consumer test.
[Supplemental records](../../../src/spell_lookup.rs) and
[spell query probes](../../../tests/c_spell_probes.rs)

## Timer System

`C_Timer.After(seconds, cb)`, `C_Timer.NewTimer(seconds, cb)` and `C_Timer.NewTicker(seconds, cb, iterations)` register native timers in `timer_layout.rs`; callbacks are retained in the Lua registry by timer ID. Container support wraps the original callback in `makeAfterInvoker` or `makeInvoker`. `process_timers()` fires due callbacks each tick; `next_timer_delay()` drives event-loop scheduling.

### Callback timing provenance

The [record contract](../../specs/timer-callback-provenance.md) owns the format and proof scope. With `WOW_SIM_LOG_HANDLER_TIMINGS` enabled, simulator bootstrap creates a weak-key/weak-value (`__mode="kv"`) invoker-to-original table. Neither side is rooted by diagnostics; a live invoker retains its original through its `fn` upvalue. Weak keys alone cannot collect original-to-invoker cycles in pinned rilua, whose collector marks strong table values without ephemerons. The [GC regression](../../specs/timer-callback-provenance.md#tests-asserting-this-spec) isolates diagnostic retention from pre-existing container backing-map ownership. Invoker creation records the captured original without changing the invocation body. `store_timer_callback` reads both functions' source metadata once into `SimState.timer_callback_sources`, keyed by timer ID. This storage holds strings only and is removed alongside the registry callback on completion/cancellation/finalization. Tickers and TimedSignalMap invocations reuse their registration metadata. Every wrapper is associated before native registration with diagnostics enabled. An absent key denotes an unwrapped direct registration, so its own source is authoritative, not a fallback. A non-function association or invalid association table emits `<invalid-association>` instead of silently substituting the invoker's source; callback invocation is unchanged.

Native firing clones diagnostic strings before releasing state borrows and calling Lua, so self-cancellation does not erase the in-flight identity. `[handler-entry]` precedes the call even when the duration threshold is high; `[handler]` preserves its invoker `source` and appends the same ID/original `callback_source` plus `outcome`. Existing error handling is unchanged. Without the opt-in, no provenance table or source strings are populated and firing bypasses diagnostic metadata lookup/formatting. No addon/vendor behavior is patched; missing return records do not establish why execution stopped.

## Five-producer source inventory — 2026-10-12

Implemented and wired through `c490d77f1`: C_Item [exact-link numeric stats/deltas](../../specs/item-stats-supplied.md) and [ordered specialization/item-set spell lists](../../specs/item-set-bonuses-supplied.md); C_Ping [fresh absolute-millisecond interval DTO](../../specs/ping-cooldown-interval.md); non-C global [UnitInPartyIsAI GUID/live-roster membership](../../specs/party-ai-membership.md); existing setters' [seven-name Retail secure-CVar combat policy](../../specs/secure-cvars-10-2-5.md). These are supplied-state projections/policy, not catalog, AI or cooldown generation. Specs own contracts and unknowns.

[Source/proof checkpoint SSOT](../investigations/integrated-source-and-factory-proof-2026-10-09.md#five-producer-and-receiver-source-checkpoint--2026-10-12) separates genuine pre-producer RED, receiver-stage results and later committed fixes. Current bounded GREEN/startup PASS; default check pending, broader gates unrun; earlier e397 proof remains historical.

## Animation System

`CreateAnimationGroup()` returns a group supporting `Play()`, `Stop()`, `Pause()`, `SetLooping()`, and `SetScript("OnFinished")`. Animation types: Alpha, Translation, Scale, Rotation, FlipBook, VertexColor, Path. `fire_on_update()` ticks animation groups after OnUpdate handlers.

### VertexColor animation — bounded runtime proof

The [item 48 contract](../../specs/vertex-color-animation.md) supersedes the historical float interpolation and restoration model. See [widget target state](widget-system.md#vertexcolor-animation-target-state) for the shared setter.

At `7ec9c049a`, `SetStartColor`, `SetEndColor`, `GetStartColor`, and `GetEndColor` are attached as raw methods only to the actual `VertexColor` Lua table during [CreateAnimation](../../../src/lua_api/frame/methods/button_anchor_hierarchy/animations/creation.rs), before template application; XML uses that factory. Their shared widget-index registration is removed. Absence on ordinary Frame/Texture receivers, animation groups and other animation types is intended. Main reports seven receiver-stage PASS; later `a2a9606f9` extracts attachment into a helper, with current bounded 7/7 runtime PASS. Animation/group frames still use `WidgetType::Frame` plus `object_type_name`, not a new widget category. Endpoint state, XML configuration and texture-target tick application remain unchanged. [Contract and evidence SSOT](../../specs/vertex-color-animation.md) owns the literal patch 10.2.5 RGBA-linear/two-second BOUNCE Lua/XML requirement and native limits; the implementation is not native proof.

[Endpoint/application implementation](../../../src/lua_api/frame/methods/button_anchor_hierarchy/animations/vertex_color.rs) snapshots channels, returns independent color objects, smooths time progress and saves/restores target colors. Opaque-white defaults, snapshot/validation policy, smoothing curves and restoration are **modeled inferences**, not established native behavior. [Animation state](../../../src/lua_api/animation.rs), [method registration](../../../src/lua_api/frame/methods/button_anchor_hierarchy/mod.rs), [playback lifecycle](../../../src/lua_api/frame/methods/button_anchor_hierarchy/animations.rs), [tick runtime](../../../src/lua_api/frame/methods/button_anchor_hierarchy/animations/runtime.rs), [XML endpoint types](../../../src/xml/types_animation.rs) and [XML endpoint application](../../../src/loader/helpers_anim.rs) bound the source inventory.

Historical six-test RED reached missing `SetStartColor`; downstream assertions were not reached then. Historical bounded **6/6 GREEN**, exit0, at `080833f1d`, including actual addon XML loading, is unchanged and does not verify the receiver repair. The separate receiver-leak RED at that revision remains **64 extras** (four endpoints × 16 ordinary widget types); its missing-method snapshot passed. Native discovery captures remain untouched. Main reports seven receiver-stage PASS; the separate method comparison still fails on 32 file-getter extra rows. `b003ec183` adds only two intended Texture rows to the default comparison fixture, not a native capture. Current bounded VertexColor7/Texture7/method2 PASS; [current checkpoint](../investigations/integrated-source-and-factory-proof-2026-10-09.md#five-producer-and-receiver-source-checkpoint--2026-10-12) owns the stage boundary. [The spec](../../specs/vertex-color-animation.md#tests-asserting-this-spec) owns that evidence boundary; public packet retention, current-suite acceptance, full compatibility and native parity remain unclaimed.

## Supplied item dressability — input checkpoint

[Owning C API contract](../../specs/item-dressability.md) records approved empty environment-local per-item booleans and missing=false policy. Passive storage and authored direct/security/whole cached PlayerChoice tests are not predicate or consumer acceptance. Catalog, equipment, consumable and mount state do not infer dressability; native classification and rendering remain unproved.

## Supplied item dressability — producer checkpoint

[Owning C API contract](../../specs/item-dressability.md) retains Retail/PTR supplied-input and original PlayerChoice RED. Native registration now publishes the numeric/link predicate only for Retail/PTR, authenticates original secrets before parsing and reads explicit per-environment booleans; misses are false. Uniform empty storage replaces repeated profile cfg lists without publishing an earlier-profile query. GREEN/security/complete state and mount controls remain pending; no native catalog or rendered parity.

## Supplied item cooldowns — passive input checkpoint

Historical `e4caa4899` adds empty-default `SimState.item_cooldowns: HashMap<u32, SpellCooldownState>`, independent of equipment-slot input, and four route tests. Getters were constant at that checkpoint. [Owning status](../../specs/item-cooldowns.md) records subsequent genuine query3 FAIL/legacy1 PASS, first start-value failures with later tuples unreached.

## Supplied item cooldowns — producer checkpoint 2026-10-14

`ee1bc9038` projects supplied pairs unchanged through distinct ItemInfo, item-ID and bag/slot selectors; namespace enable types differ. Missing pairs are an explicit simulator policy, not native parity. Legacy equipment-slot state is unchanged. The [owning contract and bounded proof SSOT](../../specs/item-cooldowns.md#bounded-archived-green--2026-10-14) records independent archived `ffb` Retail/Mists execution, preserving genuine historical RED and later fixture/compile failures. Producer association is not current-HEAD coverage. [Current revision/gate matrix](../../specs/store-product-group-shape.md#seven-profile-saved-runtime-matrix--2026-10-14) owns corrected-fixture/profile runtime status and pending gates; native/full-parent acceptance remains unproved. Historical Store query diagnostics are not a root fix. Trace-environment and intentional visibility-error limits remain with the owning proof.

## Retail/Forever account currency transfer

`SimState.currency_list` also stores supplied account-transfer sources, eligibility rules and readiness state. `src/c_api/item_spell/c_currency.rs` publishes the transfer queries; account-source and amount APIs are gated for Retail and WoW Forever, while Retail owns the richer `CanTransferCurrency` eligibility model. `A_Admin.SetAccountCharacterCurrencyData`, `SetAccountCurrencyTransferEnabled` and `SetCurrencyTransferRules` are simulator inputs, not live native writers. The [contract](../../specs/currency-transfer-eligibility.md) owns tested query behavior and native unknowns; the [admin API](../../admin-api/economy.md) owns input shapes.

## Wrath legacy currency display state

`SimState.wrath_currency` stores supplied `CurrencyCategory` rows and their `CurrencyToken` children. Display indices are recomputed from expansion flags; watch enumeration scans category storage independently of expansion. The [legacy global module](../../../src/lua_api/globals/real/wrath_currency.rs) owns this model, with Wrath-only registration at the currency namespace initialization boundary. `C_CurrencyInfo` continues reading its existing independent state.

The [TokenUI contract](../../specs/wrath-legacy-currency-tokenui.md) owns positional tuples, original-consumer tests and unresolved unused-category ordering. No native currency catalog is inferred. The [minimap/XML contract](../../specs/wrath-minimap-xml-labels.md) separately owns local-ping publication, template trust selection and explicit temporary coordinate/attack policies.

## Wrath single-class spellbook projection

`src/lua_api/globals/real/wrath_spellbook.rs` derives ordered known IDs and compact full-slot indices from the existing `SimState.known_spells` HashSet on demand. No parallel membership or persistent compact store is added. `spell_tabs.rs` selects this producer only for Wrath; other-profile function bodies remain unchanged.

The [owning contract](../../specs/wrath-spellbook-tabs.md) tracks original-consumer/API proof, inferred missing-metadata policy and unmodeled skill-line/level inputs. Cursor ordering is a separate follow-up: the historical back-to-back DebugTools diagnostic does not authenticate synchronous cursor callbacks, and no cursor producer is included.

## Wrath guild rank rights

The legacy global now projects the existing selected rank's supplied rights positionally under `client-wrath`; the existing namespace and other profiles retain their table projection. The [contract](../../specs/wrath-guild-rank-flags.md) owns the authenticated 12340 return shape and evidence limits. F03's original native checkbox consumer reproduced the table mismatch before the correction; the contract now records native-consumer and guild-model GREEN. The contract also records paired Retail preservation and both profiles' empty stock Lua-error arrays; unrelated fixture failures remain explicit. Native unselected-rank reads and separate staged edit rights are not modeled by this bounded projection change.
## Retail unused currency flags

`src/c_api/item_spell/c_currency.rs` resolves `SetCurrencyUnused` through the existing Retail displayed-index projection and changes `CurrencyInfo.is_type_unused`. List and ID queries read the same supplied row; list `discovered` feeds original popup visibility. No second membership store, grouping, sorting or persistence layer was added. The [owning contract](../../specs/currency-unused-mutations.md#bounded-proof) records original checkbox/popup proof and current-Retail native grouping UNKNOWN; existing [displayed-index](../../specs/currency-displayed-indices.md) and [watched](../../specs/currency-watched-mutations.md) models remain separate.

## Wrath legacy friends

`real/wrath_friends.rs` publishes four globals only through Wrath startup registration. Tuple reads and GUID-based selection consume the existing social friend vector; `c_api/c_friend_list.rs` owns the unchanged online-first projection and the refresh handler shared with `C_FriendList.ShowFriends`. The Lua adapter captures the VM's numeric-string conversion. Selection adds only a Wrath-specific optional GUID, not a second friends list.

The [owning contract](../../specs/wrath-friends-legacy.md) records static12340 provenance, original FriendsFrame RED→GREEN, Wrath5/Retail19 bounded passes, both clean stock startups, response timing and unsupported status/sorting boundaries. Retail registration is unchanged; ignore/add/remove behavior is excluded. Retail check and joint F02 integration remain assigned to the merge gate.

## Retail UiMap catalog

`C_Map.GetMapInfo` checks seeded state first and then the Retail UiMap catalog. The [catalog contract](../../specs/ui-map-info-catalog.md) records the profile boundary, seed precedence, and data provenance limits. Other profiles do not use the Retail catalog. The [C_Map user waypoint page](c-map-user-waypoint.md) records the separate session-state model and original WorldMap consumer boundary.

## Sources

- [Cursor model](../../specs/cursor-model.md) — Retail shared modes and PTR R29/R37 transition contract.
- [UiMap information catalog](../../specs/ui-map-info-catalog.md) — profile scope and provenance.
- [Wrath legacy friends contract](../../specs/wrath-friends-legacy.md) — native tuple/selection evidence and simulator-policy limits.
- [Retail unused currency contract](../../specs/currency-unused-mutations.md) — flag scope, original consumers and held grouping.
- [Retail currency tooltip contract](../../specs/tooltip-currency.md) — R84/R84b verified rows, explicit host inputs and UNKNOWNs.
- [c_tooltip_info_currency.rs](../../../src/c_api/c_tooltip_info_currency.rs) — shared Retail currency producer; text-row type restoration keeps verified type-0 rows after color remapping.
- [tooltip_info/builders.rs](../../../src/lua_api/globals/missing_surface/tooltip_info/builders.rs) — shared line builder and color-based type remapping.
- [Round 7 tooltip contract](../../specs/tooltip-r7-getters.md) — native signatures, getter behavior and explicit unknowns.
- [Azerite selector](../../../src/c_api/azerite_essence_spell_selector.rs) — isolated inferred spell-column mapping.
- [Azerite catalog provenance](../../../data/db2/retail-12.1.5.70391/tooltip-azerite-catalog-provenance.json) — exact-build DB2 hashes and row counts.

- [Wrath action callback queries](../../specs/wrath-action-callback-queries.md) — native projections, shared snapshot boundary and bounded proof

- [Wrath spellbook views](../../specs/wrath-spellbook-tabs.md) — bounded one-tab model, native contract and proof limits
- [Wrath supplied objectives](../../specs/wrath-quest-objectives.md) — legacy snapshot reads, bounded consumer proof and native input-model gaps

- [Wrath legacy currency](../../specs/wrath-legacy-currency-tokenui.md) — supplied model and original-consumer contract
- [Container split/use](../../specs/container-split-use.md) — supplied actions and bounded receipts
- [Container quest metadata](../../specs/container-item-quest-metadata.md) — membership authority and bounded receipts
- [Message-frame access history](../../specs/message-frame-access-history.md) — Wrath history/transfer boundary and receipts
- [Animation transforms](../../specs/animation-transforms.md) — supplied Lua/XML configuration, Translation motion and receipts
- [container_default_shapes.rs](../../../src/lua_api/workarounds/temporary/container_default_shapes.rs) — residual no-state defaults

- [Supplied item cooldowns](../../specs/item-cooldowns.md) — supplied-pair producer, bounded archived Retail/Mists GREEN, historical RED and pending corrected-fixture/current-HEAD/PTR acceptance.

- [Item dressability](../../specs/item-dressability.md) — supplied C API model and revision-scoped proof limits.

- [VertexColor animation](../../specs/vertex-color-animation.md) — contract, modeled policies and historical RED/bounded 6/6 GREEN evidence

- [Spell and spellbook cooldown outputs](../../specs/spell-book-cooldown-outputs.md) — EXACT305/322 SSOT; real interval/book provider, VM selector boundary, rooted NUM/public BOOL policy, cached metadata limits, historical RED and independent537+541 bounded output acceptance; native/input/type/profile gaps retained

- [Spell cast and display-count outputs](../../specs/spell-count-outputs.md) — EXACT301/309 SSOT; spell-keyed input, display-only charge priority, shared formatter, unmodeled cast permission, authentic scalar requirements, historical compiled RED and current bounded output acceptance; cast input parity remains UNMODELED

- [Action display and use-count outputs](../../specs/action-count-outputs.md) — EXACT237/241 SSOT; explicit matching slot counts, independent display selection, authentic scalar privacy and saved RED limits; no GREEN/acceptance/credit

- [Action loss-of-control cooldown info](../../specs/action-loss-control-cooldown-info.md) — EXACT239 SSOT, not237; read-only producer, corrected pre-producer RED and NativePrimitiveTypeGap; GREEN/acceptance/credit pending

- [Action cooldown output restriction](../../specs/action-cooldown-output-restriction.md) — exact233 SSOT; bounded producer inventory, inferred policies and pre-producer RED, no GREEN or acceptance credit

- [Item tooltip contexts](../../specs/tooltip-item-context.md) — exact330/331 contract/proof SSOT: empty host map, level-only catalog clone, all-four VM boundary, exact misses and corrected pre-producer RED limits

- [Tooltip aura-instance argument security](../../specs/tooltip-aura-instance-security.md) — three epoch125 namespace producers, all-position VM authentication, narrow host lookup, unchanged builder and pre-producer RED limits; contract/proof SSOT

- [Illusion category queries](../../specs/illusion-category-queries.md) — exact352/353 explicit-input implementation, inferred policies, corrected RED and pending proof

- [Spell-link glyph argument security](../../specs/spell-link-glyph-security.md) — row311 arg2-only contract, saved RED and pending proof

- [c_unit_aura_cooldown_spells.rs](../../../src/c_api/c_unit_aura_cooldown_spells.rs) — explicit association input and sole bounded getter
- [Cooldown aura spell identifiers](../../specs/cooldown-aura-spell-identifiers.md) — row387 contract, corrected RED, saved parent GREEN and native limits

- [c_unit_aura_slot_enumeration.rs](../../../src/c_api/c_unit_aura_slot_enumeration.rs) — authenticated enumeration boundary, unchanged collector/output
- [Unit aura slot enumeration arguments](../../specs/unit-aura-slot-enumeration-arguments.md) — row382 contract, saved RED and proof limits

- [c_unit_aura_slot_query.rs](../../../src/c_api/c_unit_aura_slot_query.rs) — epoch-owned slot argument boundary over unchanged aura lookup/DTO
- [Unit aura slot secret arguments](../../specs/unit-aura-slot-secret-arguments.md) — NeverSecret unit, authenticated slot, inference and parent proof limits

- [spell-confirmation-prompts.md](../../specs/spell-confirmation-prompts.md) — explicit pending model, event mapping and proof boundary

- [lua-api.md](../../lua-api.md) — WowLuaEnv, FrameHandle, method categories, globals, C_* namespaces, timers
- [unit_misc.rs](../../../src/lua_api/globals/unit_misc.rs) — UnitGUID and UnitIsUnit registration through the existing-identity resolver
- [Unit GUID presence](../../specs/unit-guid-presence.md) — bounded GUID-presence contract and exclusions
- [Modeled unit identity equality](../../specs/unit-identity-equality.md) — equality contract, RED evidence, and exclusions
- `<HOME>/Repos/wowless/data/impl/UnitGUID.lua` — modeled nil-on-missing-identity reference
- `Blizzard_Deprecated_ArenaUI/Deprecated_ArenaUI.lua` in cached retail and Mists UI — GUID-truthiness consumer and remote-update boundary
- [spell_base.rs](../../../src/c_api/spell_base.rs) — explicit specialization relationship model and public/secret boundary
- [Base-spell specialization security](../../specs/base-spell-specialization-security.md) — exact295 requirements/proof SSOT, shared capability/publication, Retail-only raw arg2 boundary and unverified producer warning clearance
- [Public base-spell lookup](../../specs/spell-base.md) — existing Forever identity/model SSOT, historical focused proof/replay and unverified native gaps
- `Blizzard_APIDocumentationGenerated/SpellDocumentation.lua` in the pinned Forever cache — `GetBaseSpell` signature and no-override identity
- [spell_description_resolver.rs](../../../src/spell_description_resolver.rs) — shared spell-description token resolver
- [container_portrait_texture.rs](../../../src/lua_api/workarounds/temporary/container_portrait_texture.rs) — retail texture fileDataID proof
- [item_button_helper_defaults.rs](../../../src/lua_api/workarounds/temporary/item_button_helper_defaults.rs) — item-button texture fileDataID proof
- [settings_surface_defaults.rs](../../../src/lua_api/workarounds/temporary/settings_surface_defaults.rs) — additive-only Settings defaults and replacement-surface reconciliation
- [housing_owned_house_requests.rs](../../../src/lua_api/workarounds/temporary/housing_owned_house_requests.rs) — PTR-only empty owned-house response bridge; Retail service model: [owned_houses.rs](../../../src/c_api/c_housing/owned_houses.rs)
- [c_settings_util.rs](../../../src/c_api/c_settings_util.rs) — `C_SettingsUtil.OpenSettingsPanel` forwarding boundary
- [c_string_util.rs](../../../src/c_api/c_string_util.rs) — C_StringUtil helper implementation
- [math_extensions.rs](../../../src/lua_api/globals/real/math_extensions.rs) — PTR 12.1.5 native math registration
- [Lua math extensions](../../specs/lua-math-extensions.md) — owning contract and profile-scoped declaration limits
- [c_chromie_time.rs](../../../src/c_api/c_chromie_time.rs) — retail/PTR empty-state C_ChromieTime surface
- [c_container.rs](../../../src/c_api/item_spell/c_container.rs) — state-backed bag-slot flags and backpack queries
- [guild_control.rs](../../../src/lua_api/globals/guild_control.rs) — selected-rank table and native Wrath positional projections
- [wrath_guild_rank_flags.rs](../../../tests/wrath_guild_rank_flags.rs) — original native checkbox consumer and exact positional-value assertions
- [guild_info.rs](../../../src/lua_api/globals/guild_info.rs) — C_GuildInfo namespace registration and state-backed management methods
- [profession_specs_defaults.rs](../../../src/lua_api/workarounds/temporary/profession_specs_defaults.rs) — temporary seeded profession-specialization fixture and supported skill-line boundary
- [pet_battle_runtime_state.rs](../../../src/lua_api/workarounds/temporary/pet_battle_runtime_state.rs) — temporary seeded pet-battle breed-quality compatibility state
- [c_pet_battles_probes.rs](../../../tests/c_pet_battles_probes.rs) — seeded and absent-pet GetBreedQuality behavior proof
- [test_showuipanel_lod.rs](../../../tests/test_showuipanel_lod.rs) — explicit unsupported Professions path/tree integration boundary
- [guild_verbs.rs](../../../src/lua_api/globals/guild_verbs.rs) — shared guild management handlers
- [blizzard_deprecated_guild_script_loads.rs](../../../tests/blizzard_deprecated_guild_script_loads.rs) — deprecated-global/C_GuildInfo identity and behavior proof
- [voice_chat.rs](../../../src/lua_api/globals/missing_surface/voice_chat.rs) — state-backed active voice-channel queries
- [c_voice_chat_probes.rs](../../../tests/c_voice_chat_probes.rs) — active voice-channel type behavior proofs
- [loader_env.rs](../../../src/lua_api/loader_env.rs) — secure versus public dynamic loader execution
- [c_addons_runtime.rs](../../../src/c_api/c_addons_runtime.rs) — scoped `Blizzard_TransmogShared` loading and environment restoration
- [inventory_slot.rs](../../../src/lua_api/globals/inventory_slot.rs) — retained internal inventory-slot registration
- [blizzard_transmog_shared_loads.rs](../../../tests/blizzard_transmog_shared_loads.rs) — retail public-nil and TransmogUtil regression proof
- [secure_env.rs](../../../src/lua_api/globals/security/secure_env.rs) — isolated secure globals and secure publication tracking
- [precompiled.rs](../../../src/loader/precompiled.rs) — raw `_G.self` lifecycle receiver handling
- [environment_cleanup_restore.rs](../../../src/lua_api/workarounds/temporary/environment_cleanup_restore.rs) — raw `C_StoreSecure` restoration proof
- rilua commits `1a7c9de` and `3630419` — VM-scoped syntactic-global lookup provenance and `debug.isglobalindex()`
- [auth_challenge_frame_parent.rs](../../../src/lua_api/workarounds/temporary/auth_challenge_frame_parent.rs) — addon-specific AuthChallenge public export bridge
- [enums.rs](../../../src/lua_api/env_init/enums.rs) — enum-table reseeding that preserves existing Blizzard extensions
- [strings/mod.rs](../../../src/lua_api/globals/strings/mod.rs) — generated and versioned UI-string registration
- [more_strings.rs](../../../src/lua_api/globals/strings/string_data/more_strings.rs) — live retail 12.1 string data table
- [register.rs](../../../src/lua_api/globals/register.rs) — exact live GlobalStrings contract test
- [timerunning.rs](../../../src/lua_api/globals/real/timerunning.rs) — state-backed legacy Timerunning globals
- [bank_storage_verbs.rs](../../../src/lua_api/globals/bank_storage_verbs.rs) — retail guild-tabard lookup registration
- [c_string_util_decimal.rs](../../../src/c_api/c_string_util_decimal.rs) — decimal escaping for control and invalid UTF-8 bytes
- [font_strings.rs](../../../src/lua_api/frame/methods/button_anchor_hierarchy/font_strings.rs) — canonical Font object field precedence and FontString snapshots
- [buttons.rs](../../../src/lua_api/frame/methods/button_anchor_hierarchy/buttons.rs) — public Button click and enabled-state callback dispatch
- [Scripted Button clicks](../../specs/button-script-click.md) — public click contract and pending verification
- [Button enabled-state callbacks](../../specs/button-enabled-callbacks.md) — transition binding order and pending verification
- [ScrollFrame script bindings](../../specs/scrollframe-script-bindings.md) — XML registration, binding order, and bounded runtime proof
- [Inline XML scroll arguments](../../specs/xml-scroll-arguments.md) — inline callback locals, preserved varargs, and bounded saved proof
- [set-parent-cycles.md](../../specs/set-parent-cycles.md) — public hierarchy cycle-rejection contract and limits
- [chat_window_defaults.rs](../../../src/lua_api/workarounds/temporary/chat_window_defaults.rs) — temporary chat-window name/docking state and public round-trip defaults
- [compat_overrides.rs](../../../src/lua_api/globals/compat_overrides.rs) — table-form `string.split` compatibility
- [formatting_utility_defaults.rs](../../../src/lua_api/workarounds/temporary/formatting_utility_defaults.rs) — string-metatable `:split` compatibility
- [c_click_bindings.rs](../../../src/c_api/c_click_bindings.rs) — modeled per-environment interaction profile
- [click_bindings_defaults.rs](../../../src/lua_api/workarounds/temporary/click_bindings_defaults.rs) — inert `ExecuteBinding` and temporary helpers
- [loot.rs](../../../src/lua_api/globals/missing_surface/encounter_journal/loot.rs) — local Encounter Journal filter coercion
- [chat_init.rs](../../../src/lua_api/chat_init.rs) — default chat-frame initialization
- [browser.rs](../../../src/lua_api/frame/methods/widgets/browser.rs) — no-result Browser navigation methods
- [model.rs](../../../src/lua_api/frame/methods/widgets/model.rs) — model-family Lua surface and intentional 3D visual no-ops
- [widget_methods_model.rs](../../../tests/widget_methods_model.rs) — `ClearFog` publication and no-op behavior proof
- [simple_window.rs](../../../src/lua_api/globals/create_frame/simple_window.rs) — frame-backed `CreateWindow` compatibility contract
- [render_layers.rs](../../../src/lua_api/frame/methods/misc/render_layers.rs) — `SetWindow`/`GetWindow` owner attachment
- [kiosk_namespace_defaults.rs](../../../src/lua_api/workarounds/temporary/kiosk_namespace_defaults.rs) — legacy-profile Kiosk defaults; Retail and Forever use the [Kiosk session model](kiosk-session.md)
- [targeting_verbs.rs](../../../src/lua_api/globals/targeting_verbs.rs) — state-backed targeting globals, including `ClearTarget()`'s boolean result
- [panel_toggle_verbs.rs](../../../src/lua_api/globals/panel_toggle_verbs.rs) — profile-scoped panel toggles, including retail `ToggleGuildFrame()` ownership
- [math_extensions.rs](../../../src/lua_api/globals/real/math_extensions.rs) — PTR 12.1.5 native `math` extensions
- [env_runtime.rs](../../../src/lua_api/env_runtime.rs) — `GetBuildInfo()` runtime identity registration
- [client_profile.rs](../../../src/client_profile.rs) — active PTR interface and pinned build metadata
- [Lua math extensions spec](../../specs/lua-math-extensions.md) — version gate, tested behavior, and evidence limits
- [panel_toggle_verbs.rs tests](../../../tests/panel_toggle_verbs.rs) — bare-environment retail/non-retail registration proof
- [targeting_verbs.rs](../../../tests/targeting_verbs.rs) — targeting global behavior proofs
- [test_showuipanel_toggles.rs](../../../tests/test_showuipanel_toggles.rs) — retail `Blizzard_Communities` load and guild-panel toggle proof
- `<HOME>/Repos/simc/SpellDataDump/allspells.txt` — coefficient and variable formulas used for AP/health-scaled spell text

## See Also

- [[frame-data-flow]] — method lookup order, __index/__newindex, Mixin() application
- [[addon-loading]] — addon execution, idempotent loaded-addon handling, and environment boundaries
- [[taint-system]] — secure/public environments and secure-button publication boundaries
- [[kiosk-session]] — Retail/Forever supplied Kiosk session state
- [[post-load-workaround-audit]] — explicit post-cleanup restoration hooks
- [[event-system]] — fire_event, SetScript, OnUpdate tick mechanism
- [[xml-template-system]] — XML script declaration and optimized installation paths
- [[widget-system]] — `WidgetRegistry` hierarchy storage and public Button/SetParent boundaries
- [[texture-atlas]] — texture path resolution, atlas identity, and rendering consumers
- [[client-profiles]] — cumulative `retail-12-1-5` feature selection for PTR

Exact403/328 bounded acceptance: [combined evidence SSOT](../../specs/private-aura-sound-removal.md#independent-bounded-acceptance--2026-10-02), with [arg2-only space scope](../../specs/string-util-space-limit-security.md). Native and whole-page/goal acceptance excluded.

## TTS preference model (edit-only staging)

`src/c_api/c_tts_settings.rs` restores private Lua upvalue preference tables
before original consumers execute and captures a private Rust persistence function.
Each setter/Mark/reset writes the aggregate account/character tables and saved marker
through `SavedVariablesManager`'s serializer. Its data-only parser restores the table
without global publication or Lua execution. Storage lives under the owning CVar
file's extensionless directory, then active profile cache subdirectory and
`SavedVariables/TTSSettings.lua`; CVar test isolation therefore isolates these files
too. Bootstrap transfer globals are removed after capture. No public preference
CVars or alternate producers exist; ordinary chat channel membership stays separate.

The [TTS contract](../../specs/c-factory-cf2-tts.md#staged-producer-contract-and-evidence-limits)
owns default evidence, supported pairs, selection, UNKNOWN mappings and the approved
non-native fresh=false/Mark=true persistent marker model. The [bounded integration proof](../investigations/cf2-tts-integration.md#bounded-verification) records exact original-consumer GREEN on six registered profiles, the corrected legacy oracle on all seven, stock-map deltas and warning gates. Native parity and full-suite acceptance remain unverified.

## Host-seeded character-customization finalization (R79b/R79c)

Retail and Forever's host-seeded `C_CharacterCreation.GetAvailableCustomizations`
path sorts categories and each category's options by neutral `stored_order_key`
inputs, then publishes 1-based `orderIndex` values per list. R79b/R79c answers on
lt-a912 (#305/#314/#319) verify sorting, numbering and input-order ties for at most
32 records. Larger lists use no extra tie-breaker; their exact tie order and the
native depth-limit fallback are not modeled. Choice ordering and the collector
remain unknown. Unseeded calls still use the unchanged temporary provider, so
this does not unblock the real Create-button test. Icons enter after the gated
lookup, and `currentChoiceIndex` is not assumed to select the first match.

Sources: [character-creation spec](../../specs/character-creation-submit.md#r79br79c-host-finalizer-305-314-319),
`src/c_api/c_character_creation_customizations.rs`, `tests/character_creation_publisher.rs`.

INFERRED source identities (R79b #305; documentary-only plan approved #319):
category keys originate from `OrderIndex`, option keys from `SecondaryOrderIndex`.
These names do not define an implemented DB2 adapter or a verified source claim.


## PTR character-creation evidence boundary

The [character-creation contract](../../specs/character-creation-submit.md)
separates verified PTR Glue CreateCharacter/StopAll registrations from inferred
OnPlayerInteraction/SetPlayerModelHiddenState existence (R78c). No result/list
payload or timing is invented, and host-only call observations do not rename a
player or create a roster entry.

R83 verifies the stored camera-zoom reader's Glue route; its single numeric
return/default policy remains a separate inference. R83b/R83c verify the shared
signed32 setter, 0..100 clamp, and changed-only custom-marker clearing. PTR
setter installation and ordinary zero returns/non-boolean optional truthiness
remain in a separate droppable inferred registration, replacing only its old
zoom no-op. Camera profile/model rendering effects remain unmodeled. The
unseeded customization collector is unchanged pending native evidence, so
camera API progress is not a claim of end-to-end character creation success.


## Host category camera zoom (R83d)

Retail/Forever host categories require an explicit signed32 camera zoom and
always publish it numerically, including zero. The original customization
consumer retains the supplied value and applies the existing setter's 0..100
clamp; default coverage uses original customize-entry and category-selection
methods (#712), stopping short of the unrelated zone-choice API gap. See the [R83d contract](../../specs/character-creation-submit.md#r83d-mandatory-host-category-camera-zoom-679690701).
No DB2 adapter, PTR category publisher, unseeded category change, or pre-choice
nil/empty assertion is included. Native category data remains unmodeled.

## Social restriction observations

**VERIFIED (R88h148):** the Retail 70688 and Forever 70707 social-silence predicates are separate from mute and squelch. **INFERRED:** the simulator supplies an independent flag through `A_Admin.SetSocialSilenced`; the Group Finder reads it before squelch. Do not emit a voice-silence event for a social-state observation. See the [M3 social contract](../../specs/c-factory-m3-social-inputs.md).

## Legacy friend mode

**VERIFIED (R88h148):** both native builds read the `legacyFriendSystemEnabledClient` CVar, default false, and produce zero results if the friend-list manager is absent. FriendsFrame and QuickJoin project the setting into legacy friend rows and the friend count. See the [M3 social contract](../../specs/c-factory-m3-social-inputs.md).

## Player mentorship status

**VERIFIED (R88h148):** Retail and Forever resolve the addressed player and read its status flags; Mentor has priority over Newcomer. **INFERRED:** the simulator accepts local and remote effective enum statuses and resolves unit/GUID identity through its existing player-location model. Unlike the newcomer and restriction policy, status belongs to the addressed player. The Guide UI reads it to select its Stop Guiding button. See the [mentorship contract](../../specs/mentorship-requirements.md).
