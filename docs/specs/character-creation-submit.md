# Character creation submission

Initial slice: Retail and WoW Forever; the PTR addendum is below. Evidence is coordinator `agent-server-wow-ui-sim`
on tracker task `lt-a912`, especially R78 answers #205, #208, and #210 (Retail 12.1.5.70688 and
Forever 1.60.1.70707). VERIFIED contracts are distinguished from simulator host
inputs and UNKNOWN behavior below.

## Real consumers

The owner-hosted Retail 12.1.5.70575 UI calls
`C_CharacterCreation.CreateCharacter(name, useNPE, raceFaction)` from
`Blizzard_CharacterCreate/Blizzard_CharacterCreate.lua:696–709`.
Its result handler is at line 113 and name validation at line 2119.

Forever 1.60.1.70707 selects the **Camelot** consumer through its TOC `[Game]`
entry (`AllowLoadGameType camelot`); the `[Family]` Mainline entry excludes
Camelot. The active `Blizzard_CharacterCreate/Camelot/Blizzard_CharacterCreate.lua`
calls `CreateCharacter(name, surname, useNPE, raceFaction)` at lines 811–826
and handles results at line 137. Runtime traceback independently confirms this
selection. The tests must use these real edit boxes and inherited button scripts,
not direct mixin invocation or a replacement submit implementation.

## VERIFIED native contracts (R78 #205)

- `C_CharacterCreation.OnPlayerInteraction` reads no arguments, has no Usage
  check, returns zero values, and writes interaction byte `1` even without a
  model. Its body dispatches no named Lua event. The byte's meaning/readers are
  UNKNOWN. The simulator exposes the byte to the host without interpreting it.
- `StopAllSpellVisualKitsOnCharacter` reads no arguments, has no Usage check,
  returns zero values, and clears visual-kit state even without a model. Native
  stop/finish helpers run when a model exists; no Lua-visible effect is established.
- Retail Usage is
  `Usage: C_CharacterCreation.CreateCharacter(name, useNPE [, raceFaction])`.
  Name accepts string or number, with numeric text conversion. `useNPE` uses
  Lua truthiness; optional raceFaction accepts string or number. No surname.
  #241 clarifies useNPE is REQUIRED on both profiles: missing or nil raises Usage;
  truthiness applies only to present non-nil values.
- Forever Usage is
  `Usage: C_CharacterCreation.CreateCharacter(name, surname, useNPE [, raceFaction])`.
  Name and surname are required strings or numbers (numbers convert to text).
  Optional faction accepts strings or numbers; Forever numeric faction conversion
  is only INFERRED (#208), so the simulator must not assert it.
  Neither profile has an explicit exact-arity
  check. Tests match Usage only: the surrounding bad-argument wording is INFERRED.
- `CHARACTER_CREATION_RESULT` has exactly three arguments. Nonempty error text
  gives `(false, errorText, nil)`; null/empty error text gives
  `(true, nil, guidStringOrNil)`. Error text is a string key. A host delivers this
  input explicitly, and the actual Blizzard result handler updates the UI.

## Unknowns and host boundaries

- CreateCharacter return: **INFERRED zero returns on success (R78b Q2/#222)**.
  This preserves the explicit zero-return simulator policy authorized by #208;
  tests do not assert its count. This evidence-label update is a separate,
  droppable INFERRED commit. Request serialization and
  fields remain UNKNOWN; do not invent a network payload.
- Result timing, ordering relative to `CHARACTER_LIST_UPDATE`, and automatic
  roster refresh are UNKNOWN. The submit/result path must not emit that event or
  manufacture a roster entry. Host roster inputs are separate.
- The complete error key set and client name validation rules are UNKNOWN.
  #208 verifies the status-to-key table on both profiles but says the Lua return
  bridge remains UNKNOWN. **IsCharacterNameValid is out of scope for this slice**:
  retain its existing behavior on every profile with the comment
  `guessed; return bridge pending decomp (R78b)`. Do not create a validator or
  configurable validation response, and do not assert the existing guess.
  Submit tests drive the real controls from an allowed-submit UI state.
- Native initialization values and the meaning of interaction/model state are
  not inferred from the simulator's empty host scenario.

## Preservation and merge gate

For the first PR (#56), coordinator #194 required all non-Retail/non-Forever profiles to keep the old
guess and old test bodies unchanged behind explicit profile cfgs, labelled
`guessed; native evidence pending (R78 PTR part)`. PTR evidence is pending.
The old guessed-rename tests are `character_create_action_updates_player_name_without_lua_errors`
and `create_character_wrapper_seeds_state_and_admin_name`.

Coordinator #224 supplied m37 master `ab91e4f92c2fc01c5fc0c96418ee98c1e230fd4b`,
merged without rewriting history in `4ade986593b3269b731ca08775811a3938566c5c`.
The subsequent atomic change excludes the CreateCharacter guess and mixin wrapper
from Retail/Forever and cfg-gates the two old test bodies unchanged. Raw Lua
chunks are recomposed in their original order/scope for every other profile;
initial frame seeding and other workaround functions remain untouched.

## Host call observation (#210)

The last validated call is a **simulator call record; native request fields and
serialization UNKNOWN (R78 Q3)**. It is host-only, never exposed as a Lua API.
It records name and Forever surname after verified numeric-to-text conversion,
useNPE as Lua truthiness, and optional raceFaction as the original string/number
without conversion. Missing/nil faction is absent. It must not affect names,
roster, events, or result delivery. The pass-through spy independently observes
arguments from Blizzard's real Create button.

## Tests and current reachability boundary

- API tests in `tests/glue_character_select.rs` check argument Usage gates,
  numeric name conversion, Lua truthiness, zero-return interaction/model-state
  setters, and the host-only last-call observation. They do not assert the
  unknown CreateCharacter return count.
- `character_creation_host_result_handler_preservation_without_submit` delivers
  failure and both success payload variants to the real, already-loaded handler.
  It checks the actual localized popup text, handler CVar update, and all three
  event arguments. This is **handler preservation**, not end-to-end submit proof.
- The step Customize sends `cameraZoomLevel` of the selected category to the zoom
  setter, which rejects nil. Retail, PTR and Forever supply it from the DB2
  category projection below. The real-button test accepts no Lua error.

## Model visibility prerequisite (R78b Q3, #222)

VERIFIED identically on Retail/Forever: Glue-only
`C_CharacterCreation.SetPlayerModelHiddenState(hiddenState)` requires one non-nil
argument, uses Lua truthiness, returns zero values, and emits no event. Missing
or nil raises `Usage: C_CharacterCreation.SetPlayerModelHiddenState(hiddenState)`.
With a native player model it sets alpha to zero when truthy and 1.0 otherwise.
Without a model it has no effect and stores no hidden flag. The simulator has
no character-create player-model object (the existing dress-state API likewise
models the no-model branch), so only argument validation/zero returns are
observable. No fake model, hidden flag, or alpha storage is introduced. Game
registration remains UNKNOWN and is not added.

#222 also offers an optional INFERRED name-validation bridge. This slice chooses
to leave IsCharacterNameValid unchanged, avoiding unrelated inferred behavior.

## PTR addendum (R78 PTR, #256/#261/#265/#268)

Native evidence targets PTR 12.1.7.70668; tests use the owner-hosted pinned
PTR 12.1.7.70493 UI. Its TOC selects Mainline through `[Family]` excluding Camelot.
The real consumer at `Mainline/Blizzard_CharacterCreate.lua:748` supplies four
arguments, including `GetSelectedSurname()`; the runtime traceback independently
confirms this selection.

VERIFIED required-input behavior (#265): name, surname and useNPE must each be
present and non-nil. Missing/nil raises the Usage substring
`Usage: C_CharacterCreation.CreateCharacter(name, surname, useNPE [, raceFaction])`.
The surrounding error wording is UNKNOWN and is not asserted. Missing/nil
raceFaction advances without error.

PTR uses its own neutral host-only call record, not the RF validated-reader
output. Name, surname and useNPE are owned observations of the supplied inputs;
no native numeric-to-text conversion or truthiness normalization is inferred.
These reader conversions are INFERRED and are not implemented or asserted here.
String/number faction values are preserved. Other non-nil faction types are
**UNKNOWN** and accepted without interpretation as an opaque marker, as explicitly
authorized by #268; there is no type-contract test. Opaque markers retain no VM
references. The record is not a native request, serialized packet, or result.

CreateCharacter retains the existing PTR simulator's no-return convention.
An ordinary native zero-result call is only **INFERRED** (#265 corrects #256);
only a zero-result tail is VERIFIED. No test asserts the public return count.
Neither result nor roster events, roster changes, or player renames are emitted.
The PTR result payload, timing and ordering are UNKNOWN, so the RF host result
adapter is not enabled on PTR.

At the pre-R78c stage, PTR CreateCharacter bootstrap availability was preserved, not taken
as native catalog evidence. OnPlayerInteraction, StopAllSpellVisualKitsOnCharacter
and SetPlayerModelHiddenState were unregistered pending R78c. That historical real-control
RED asserted the exact Mainline line 287 OnPlayerInteraction nil-call and still
fails. No internal interaction byte, visual flags, hidden flag or pending-error
input is invented for PTR. IsCharacterNameValid remains unchanged per #265.

The PTR producer replacement and removal of its guessed namespace/mixin paths
are atomic with gating the two old guessed-rename tests out of PTR. Their bodies
and the guessed Lua chunks remain unchanged for the remaining legacy profiles;
initial-frame seeding remains unchanged everywhere.

### PTR R78c verified registrations (#282)

CreateCharacter and StopAllSpellVisualKitsOnCharacter are VERIFIED members of the
PTR Glue registrar. The Game aggregate does not invoke that registrar; both are
removed on the Game route and restored on Glue routes. StopAll accepts no
arguments and has no Lua-visible effect in the simulator's no-model/no-pending-error
case (#261). No pending-error input, visual flag, or model is invented. Ordinary
return count remains INFERRED and is not asserted. OnPlayerInteraction and
SetPlayerModelHiddenState remain absent at this verified-only stage; the exact
OnPlayerInteraction real-control RED is retained before the separate droppable
inferred-existence change.

### PTR R78c droppable inferred existence (#282)

OnPlayerInteraction and SetPlayerModelHiddenState exist by **INFERRED** unguarded
consumer calls; the native PTR catalog is **UNKNOWN**. Their registration is a
separate droppable commit, not a verified catalog claim. OnPlayerInteraction
VERIFIED writes one to an internal byte; the model exposes that write only as a
neutral host seam. No Lua reader or indirect gameplay effect is invented.
SetPlayerModelHiddenState VERIFIED requires a non-nil first argument, uses Lua
truthiness, and emits no event. With no owner/model it writes nothing. The
simulator has no character-create model, so it stores no hidden flag or alpha.
Its return count is UNKNOWN and is not asserted. Interaction's ordinary zero
return count remains INFERRED and is also not asserted. IsCharacterNameValid
remains unchanged.

The verified-only stage retained the exact OnPlayerInteraction RED (0 passed,
1 failed, 5.44s). After the inferred entries are applied, that boundary is passed;
the next exact first error is Mainline/Blizzard_CharacterCreate.lua:812 attempting
to call nil GetCurrentCameraZoom. No PTR camera behavior is inferred from Retail.
At that stage the real-control test was explicitly RED with that exact-first-error
assertion, gated under optional-tests as directed in #289. The R83 sections below
supersede the camera prerequisite status.

Coordinator #292 confirms retaining the exact PTR `GetCurrentCameraZoom`
line 812 RED behind `optional-tests` for this PR. The native camera question
is filed as R83; no camera API or default is guessed in this addendum.

### PTR R83 verified zoom reader (#298)

GetCurrentCameraZoom is VERIFIED registered through Glue only. It reads no
arguments, has no Usage text, and reads stored zoom state rather than model
distance. The verified-only commit registers that route and reads the existing
shared character_create_camera_zoom storage, while deferring the Lua return
bridge to a separate INFERRED commit. This scaffold is not a claim of zero native
return values. Tests cover only Glue/Game routing and unused arguments at this
stage. SetCameraZoomLevel remains unchanged pending its argument-reader evidence.

## R79 host-seeded customization publisher (#275, #281)

This separate slice implements only publication for Retail and Forever. The
collector, selection, DB2 joins, requirement filters, eligibility/lock rules and
native source ordering remain **UNKNOWN**. The verified R79b/R79c finalizer below supersedes the original no-sort boundary.

`SimState.character_customizations` is an optional host-owned input. `None`
selects the DB2 category projection below on Retail, PTR and Forever;
`Some(records)` replaces it, including `Some([])` returning an empty table. The Mark functions
and `SaveSeenChoices` work on the selected provider; the barber uses the same set of seen choices.

VERIFIED publication contract (#275):

- Categories: `id`, `orderIndex`, `name`, `icon`, `selectedIcon`, `undressModel`,
  `subcategory`, `cameraZoomLevel`, `cameraDistanceOffset`, `spellShapeshiftFormID`,
  `chrModelID`, `options`, `hasNewChoices`, `needsNativeFormCategory`.
- Options: `id`, `name`, `orderIndex`, `optionType`, `choices`,
  `currentChoiceIndex`, `hasNewChoices`, `isSound`.
- Choices: `id`, `name`, `ineligibleChoice`, `isNew`, `swatchColor1`,
  `swatchColor2`, `soundKit`, `isLocked`, `lockedText`.
- Fields are published in these sequences. The publisher's literal field lists
  and loops are the insertion-order proof; tests do not assert Lua hash iteration
  order. The publisher traverses the finalized category/option vectors; choice
  vectors remain host-supplied.
- Icon ID zero publishes nil; a nonzero unresolved ID publishes an empty string.
  Resolved bytes come from the host, not an invented asset resolver.
- `cameraZoomLevel` publishes an explicit signed32 host input on every category
  (R83d, #679/#690/#701); numeric zero is not omitted. `cameraDistanceOffset`
  publishes an unscaled floating-point host input. No source truncation or
  implicit scaling is inferred.
- One table is returned, including for explicitly seeded empty input. #275
  separately labels the final native return bridge UNKNOWN.

All other field conversions and nil/omission rules remain **UNKNOWN**. Per #281,
these fields accept already-published owned host values: nil, numeric, boolean,
text, nested objects or arrays. The publisher does not coerce them, infer swatch
shape, or translate a source index for `currentChoiceIndex`. Host fixtures use
already-one-based values where appropriate. Nil fields are absent under ordinary
Lua table semantics. Unknown input field names are not added to the native field
set. Host values retain no VM references, and every table is rooted while nested
values allocate.

Tests: `tests/character_creation_publisher.rs` covers field sets, host-value
passthrough, finalized order and positions, icon cases, zoom/distance,
seeded-empty versus unseeded behavior, and existing SaveSeenChoices semantics.
Arbitrary host-value shapes in tests are seam fixtures, not native type claims.

R79 delta #285 (Retail 12.1.5.70688, VERIFIED) applies a return policy to
finished options/choices tables, never to selection or filtering. Disabled
policy returns one result; nil/userdata and tables at policy value 1 are never
marked. Other marking depends on unmodeled frame-policy checks. Per #285 this
slice continues returning one plain table and adds no secret/marking behavior;
field order is unchanged; category/option ordering is corrected below.


## R79b/R79c host finalizer (#305, #314, #319)

VERIFIED on Retail and Forever: categories and each category's options are
sorted by their stored order keys. Their published `orderIndex` is then rewritten
to 1..n independently for each list, not copied from raw source data. Equal keys
retain input order for lists of at most 32 records. For 33 or more records native
ordering is unstable: the simulator uses an unstable key sort without an ID or
input-order tie-breaker, and tests make no equal-key order claim. The native
depth-limit fallback algorithm remains UNKNOWN; the Rust sort is not a claim
about that algorithm. Choice ordering remains UNKNOWN and is left host-supplied.

`stored_order_key` is a neutral host input on `Category` and `OptionRecord`. The
finalizer works on the publisher's owned snapshot, replaces any host `orderIndex`,
and does not mutate the original host records. It adds no filtering or
eligibility logic.

Icon IDs are host inputs taken after the gated lookup; failed gates/lookups
provide zero. `currentChoiceIndex` remains an already-published host input; native
matching choices may overwrite it, and this is not a first-match contract.

The three `host_customization_finalizer_*` tests use neutral stored keys to
reject unsorted/no-op output and raw index passthrough. They cover per-category
numbering, stable small ties (1, 2, 31, 32), and 33-record distinct-key sorting.
These are host-seam/API tests, not a claim that the real Create-button path is
unblocked; that remains behind its exact known optional-tests RED.

### INFERRED source-key identities (R79b #305, approved #319)

The category stored key is inferred to originate from `OrderIndex`; the option
stored key is inferred to originate from `SecondaryOrderIndex`, not the option's
`OrderIndex`. These names are documentary only. No DB2 adapter or key-source test
is added, and dropping this paragraph does not change the verified neutral-key
finalizer or its tests. The collector remains unmodeled.


### PTR R83 droppable getter return bridge

A separate **INFERRED (R83)** commit enables the single-number Lua return and
labels the existing shared zero initialization as INFERRED for PTR. No test
asserts the initial value or return count. Tests seed nonzero host zoom values
and check only the VERIFIED stored-value identity. Existing RF initialization
and all setter behavior were unchanged in that commit; the later R83b/R83c
sections below supply the setter evidence. This commit alone is not a modeled
setter claim.


### PTR R83b/R83c shared setter core (#305, #318, #320)

The verified setter body is shared with Retail and Forever. Argument 1 is
required/non-nil signed int32, fractions truncate toward zero, and the stored
zoom clamps to 0..100. Its missing-input Usage and int32 range message are those
in #305. No camera-profile/model-distance effects are modeled.

R83c supersedes the interim #318 marker uncertainty: a changed zoom clears the
custom marker; an unchanged clamped zoom leaves it untouched. Explicit true for
keepCustomZoom skips the update while the marker is set. Tests cover all three
cases and the verified reader/clamp, not registration or return counts.

The existing shared body needs no semantic change. Its visibility is widened
only for the separately droppable PTR Lua registration. PTR installation is
UNKNOWN; ordinary zero returns and non-boolean second-argument truthiness are
INFERRED, not verified by these tests.


### PTR R83b droppable setter registration

The separately droppable **INFERRED** commit installs SetCameraZoomLevel only
in Glue, replacing its temporary no-op atomically. The pinned PTR Mainline
Blizzard_CharacterCreate.lua:548 calls the wrapper at :791 with zoom 0;
Blizzard_CustomizationUI.lua:664 calls it with category.cameraZoomLevel.
The native Glue catalog is UNKNOWN (#305/#320), not asserted by tests.

This bridge reuses the existing RF body: ordinary zero returns and truthiness
for non-boolean non-nil keepCustomZoom are INFERRED on PTR. Tests assert neither.
The R83b reader and R83c changed-only marker clearing remain VERIFIED. Wider
camera-profile effects are unmodeled. Getter initial zero and single numeric
return remain the earlier separate R83 inferred policy, never count/default
assertions.


## R83d mandatory host category camera zoom (#679/#690/#701)

**VERIFIED:** every published category has a numeric signed32 `cameraZoomLevel`,
including explicit zero. An empty category list contains no category records;
this is not a nil-field rule. The existing zoom setter clamps to 0..100.
The RF host publisher therefore requires `Category::new(camera_zoom_level: i32)`
or a complete explicitly populated record and never publishes nil for this field.
This R83d host-publisher change did not include a collector, a default category, or a PTR category publisher. The later DB2 projection below is separate.

The default Retail/Forever regression enters via the original SetSelectedData and
UpdateCharCustomizationFrame calls (bounded entry approved #712), retrieves the
categories retained by the original consumer,
and selects the supplied categories through its unmodified selection methods.
Explicit host values -1, 0, 37, 101, 73 publish unchanged and yield camera states
0, 0, 37, 100, 73, with original zoom-button enabled states. This is an explicit
host scenario, not a claim about native category IDs or race defaults. Its first
RED (8a918aa42) exercised the old optional field's omitted value and failed the
numeric-field assertion after the explicit-value clamp checks.

Consumer sources: Retail `Blizzard_CharacterCreate.lua:540-544`,
`Blizzard_CustomizationUI.lua:581-600`; Forever Camelot
`Blizzard_CharacterCreate.lua:637-641`, `Blizzard_CustomizationUI.lua:662-686`.
R83d was forwarded from `pr46-49-decomp-answers.md` (PTR70668); #690/#701 approve
application to the existing RF host publisher only.

### DB2 category projection (Retail, PTR, Forever)

**VERIFIED (Retail 70688, R88h192):** the native collector follows the category key from `ChrCustomizationOption` to `ChrCustomizationCategory`; the publisher sends the stored signed camera zoom without scaling. The 70688 exports identify `CameraZoomLevel`, including Human face category 2 = 100 and Dwarf face category 16 = 88.

**VERIFIED (Forever, DB2 build 1.60.1.70707):** races 1-8 use the categories 74 "Main" and 75 "Appearance", both with zoom 100; Undead also uses 1 "Body" with zoom 20. Goblin uses only category 1. No category has a nil zoom.

**INFERRED (Retail, PTR, Forever; R88h207):** the collector uses the first `ChrRaceXChrModel` relationship of the chosen race and sex. A host-supplied list (also an empty one) replaces the catalog.

Rules of the list, **VERIFIED (Forever, Retail; answer 351)** unless a line says otherwise. On PTR the requirement test, the choice order and the first selection are VERIFIED; the hide/lock branches, the "fewer than two" rule and `isNew` are INFERRED from Retail.

- A `ChrCustomizationReq` row passes only when all its parts pass: `ReqType` bit 0 is set; `OverrideArchive` is -1 or equal to the CVar `overrideArchive`; the class mask is 0 or has the class; the race mask is 0 or has the race; the achievement and the quest are done; and each option in `ChrCustomizationReqChoice` has one of its named choices selected. No row is a pass.
- **INFERRED:** a race mask bit is `ChrRaces.PlayableRaceBit`. With it, the masks 12261800583900083122 and 6130900294268439629 give exactly the Horde and the Alliance races.
- A choice that passes is shown. A choice that fails is shown locked and ineligible, with `lockedText` = `ReqSource`, when its Flags have 0x40. If not, and the option has Flags 0x40 and only the other choices are missing, it is shown as ineligible. All other failed choices are hidden.
- A failed requirement of an option hides the option. An option with fewer than two listed choices and a category without options are not returned.
- Categories are in `OrderIndex` order, options in `SecondaryOrderIndex` order, choices in `UiOrderIndex` order. `orderIndex` is the position, from 1.
- The first selection of a race and sex is random for each option, from the choices that pass and do not have Flags 8. It is kept for that race and sex. When the list is read, a choice that is no longer valid is replaced by a random valid one.
- `isNew`: this client patch added the choice, or its achievement or quest is now done; and the player has not seen it. `hasNewChoices` follows from the listed choices. The pinned exports have no choice of their own patch, and Forever has no unlock choice, so there it is always false.
- The barber uses the same list for the player when `current_character` is set, and returns no values without it. `BARBER_SHOP_OPEN` from the host sets it to the race, sex and icon of the player before the listeners run; `BARBER_SHOP_CLOSE` clears it after them (INFERRED simulator rule: the server seats the player). A character that the host supplied stays. Known gap: the other form of a Worgen or Dracthyr is not given.

The catalog does not have all rows of the exports. The generator leaves out a choice whose requirement has `ReqType` bit 0 clear when the choice does not have Flags 0x40, and an option whose requirement has `ReqType` bit 0 clear: no player can ever see them. This is not a data fault. The generator stops when a used requirement has a region or an item appearance, because the reader has no rule for them. Retail and PTR have separate files because their exports of `ChrRaces` and `UiTextureAtlasElement` differ.

Not modeled: option Flags 0x80 (a conflict with other choices makes a choice ineligible; the exact test is UNKNOWN), the first-choice rule for a restricted new account, color swatches, and shapeshift or alternate models. The exports have no option with Flags 4 and no listed choice with Flags 0x80, so these two rules of answer 351 have no code. No category of these models has a shapeshift form, so the creation filter has no code.

Tests: `tests/character_creation_customization_rules.rs`, `customize_step_of_*` in `tests/glue_character_select.rs`, `barber_offers_the_choices_of_the_player` in `tests/retail_visible_ui_5.rs`.

#### Set, Preview, Randomize and the seen choices

**VERIFIED (Forever, Retail; PTR for most rules; answer 356)** unless a line says otherwise. These functions return nothing and fire no event; the stock UI reads the list again.

- IDs are required int32 values; a numeric string is accepted and a fraction is cut. An unknown option or choice writes nothing and gives no error. That a choice of another option also writes nothing is INFERRED.
- `SetCustomizationChoice` writes the choice, then goes once through the other options in ascending ID. A choice that is no longer valid is replaced by the first of these that is valid: the remembered checkbox state, the last choice of the player, the newest of the 6 recent choices, the choice at the same position when the number of valid choices is equal, a random choice.
- With option Flags 0x40, a choice that fails only because of a required choice first selects a random valid required choice.
- `PreviewCustomizationChoice` changes the live selection with the same rules and keeps one snapshot. A second preview restores the snapshot first, except when a choice of the snapshot in another option directly requires choices of the new option and the new choice is not one of them. Then the snapshot stays and the new preview is applied to the live look (answer 518, VERIFIED for Retail, PTR and Forever). The requirement of the new choice and the live choices do not count. UNKNOWN: whether the barber shop has this rule.
- `ClearPreviewChoices(clearSavedChoices)` restores the snapshot. A true argument also forgets the last, recent and checkbox choices. `SetCustomizationChoice` drops the snapshot without a restore, so a preview of another option stays.
- **INFERRED:** the snapshot belongs to the race and sex of the preview. After a race or sex change it restores only that look. Answer 356 does not cover this case.
- `RandomizeCharCustomization` rolls all options from their valid choices without Flags 8, forgets the checkbox states and keeps the snapshot.
- The Mark functions mark only choices that are new now. A marked choice stays new until `SaveSeenChoices`. `SaveSeenChoices` also writes them to `flagged-cache-account.txt` in the session directory, and the next start reads them. An empty line in the file has no choice; a file with other text is never overwritten. The client uses this file name, but writes at the end of the session (answer 356, 5).

#### Camera steps, paid service and auxiliary models

**VERIFIED (answer 357)** unless a line says otherwise. The members exist only on the glue screens.

- `ZoomCamera(amount, time, force)` cuts the amount to an integer. The getter gives the target at once. Without `force` the zoom stays in 0..100 and a changed zoom counts as a zoom of the player; with `force` it has no limit and does not count as one. An equal zoom changes nothing.
- `SetPaidService` stores its flag. The simulator has no race or class limits that it could lift.
- `CreateAuxModel` returns the lowest free index, from 0. `DestroyAuxModel` frees the index at the next timer pass. A changed race, an accepted class (also the same one) and each sex call remove all models. The models are not rendered (permanent gap). A display ID that the client does not have gives one nil and no model (VERIFIED, clean room answer 717; `data/blizzard/creature_displays/`).

#### Barber choices

**VERIFIED (answer 356)** unless a line says otherwise. `C_BarberShop` uses the rules above and the same choice memory. Its look is the worn look plus the choices made in the chair. These are the differences:

- `SetCustomizationChoice` keeps the previewed look only when the preview is of exactly this option and choice. It restores every other preview first. A choice that is not valid is not set. **INFERRED:** a choice that only waits for a required choice counts as valid; `BARBER_SHOP_COST_UPDATE` also comes after a choice that was not set.
- The random function is `RandomizeCustomizationChoices`. It sends `BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE`.
- `ClearPreviewChoices(true)` forgets the choice memory. It does not remove the choices made in the chair.
- Clients without a catalog, and a chair without a character, store each choice without a test.
- **VERIFIED (answer 692 E):** the list also has one category for each form of a druid and each demon of a warlock, when `ConditionalChrModel` allows it: the class and, for a druid, the condition of the form. `chrModelID` is the model of the form, `spellShapeshiftFormID` comes from the category, and `subcategory` is false. `SetViewingShapeshiftForm` and `SetViewingChrModel` set the viewed model. The list then has the options of this model in the categories of the tables, and the category of the form is first. **VERIFIED (answer 695):** the category of a form has no options and is not merged, so a category of the tables that has options is in the list a second time, without `chrModelID`.
- **VERIFIED (answer 694):** a model that `ChrModel` does not have keeps the viewed one; the player does not need to have the form or the model. nil and an unknown form clear the viewed model. Nothing occurs without a character in the chair or when the model stays the same. `BARBER_SHOP_CAMERA_VALUES_UPDATED` comes before `BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE`.
- Known gaps: the client can refresh when the same form is set again; here nothing occurs. A viewed model that is no form and no body of a race has an empty list.
- **INFERRED:** the condition of a druid form is the known spell or the level of its `PlayerCondition`. `BARBER_SHOP_CLOSE` clears the viewed model. The server message that opens the barber gives the mask of `HasCustomizationFeature`; `needsNativeFormCategory` is its bit 6, `Players` (VERIFIED, answers 695 and 696). The mask of an ordinary chair is `Summons`, `Forms` and `Players`: it shows forms, and only the button of `Players` clears the viewed form in the stock UI. The camera event comes in the call and the other one after it.
- A choice that needs an appearance is open when the player has collected it (`ReqItemModifiedAppearanceID`).
- `ApplyCustomizationChoices` keeps the choices. `Cancel`, `ResetCustomizationChoices` and `BARBER_SHOP_CLOSE` go back to the choices of the last Apply (INFERRED).

Tests: `tests/c_barber_shop.rs`, `barber_shows_the_body_types_and_categories_of_the_player` in `tests/retail_visible_ui_5.rs`.

#### Random names

**VERIFIED (answer 357)** unless a line says otherwise. The members exist only on the glue screens. The Classic clients keep their own random name code.

- `GenerateRandomName` joins overlapping three-letter pieces of all name rows of the selected race and sex, on Forever also of the surname rows. A piece that occurs more often has more weight. It tries again until the name passes the local name check and has 4 to 10 letters. The first letter is upper case.
- **INFERRED:** the end of a row is a piece too, and it ends the new name. The simulator stops after 1000 tries and returns ""; no limit of the client is known. A race without rows gives "".
- `GenerateRandomSurname` exists on Forever and PTR. It returns one whole row. **INFERRED:** the type 1 rows are the surname list, chosen by race and sex. **INFERRED:** PTR returns "", because its table has only type 0 rows.
- `RequestRandomName` returns nothing. `RANDOM_CHARACTER_NAME_RESULT` comes at the next timer pass with `true, name` on Retail and `true, name, surname` on PTR and Forever. The surname is "" while regional unique names are off.

`tools/gen_character_names.py` writes `character-names.json` in `data/blizzard/db2/{retail-12.1.5.70961,wowforever-1.60.1.71139}` from the table NameGen. The rows of PTR 12.1.7.71087 are equal to the Retail rows, so PTR reads the Retail file. These builds are newer than the pinned builds of the other tables; the provenance files record this.

Tests: `tests/character_creation_customization_rules.rs`, `tests/character_creation_modern_glue.rs`, `tests/character_creation_random_names.rs`; in `tests/glue_character_select.rs` `customize_step_buttons_change_the_look_and_the_zoom`, `random_name_button_fills_the_name_box_after_the_event` and `retail_druid_animation_creates_and_destroys_its_auxiliary_model`.

The original Retail call is in `Blizzard_CharacterCreate.toc:2–6` → `Blizzard_CharacterCreate.lua:426`; the result schema is `CharacterCustomizationSharedDocumentation.lua:80–97`. Forever uses `Camelot/Blizzard_CharacterCreate.lua:523` → `Blizzard_CustomizationUI.lua:664`. Mists, Era, Anniversary and Wrath have no stock caller of `C_CharacterCreation.GetAvailableCustomizations`.

`tools/gen_character_customization_catalog.py` writes `character-creation-catalog.json` in `data/blizzard/db2/{retail-12.1.5.70688,ptr-12.1.7.70493,wowforever-1.60.1.70707}` and records the build and the SHA-256 of each export in it. Icon names come from `UiTextureAtlasElement`: on Forever the member table has other names (`...-c60`) for the same element.

The full ForwardButton continues beyond the R83d consumer into zone-choice
setup, whose `GetStartingZoneChoices` API is missing. #712 keeps that separate
(R88 pending evidence), rather than weakening the zero-new-errors assertion or
inventing zone data. The bounded test does not claim full navigation success.

### Separate INFERRED host convenience

`Category::with_inferred_zero_zoom()` explicitly opts a host caller into a
zero-zoom record (#690/#701). It is not a `Default` implementation, not selected
by a collector or unseeded fallback, and not asserted by the default tests.
Native no-data behavior remains UNKNOWN. This constructor is independently
droppable without changing the verified numeric publication contract.
