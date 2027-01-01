# Tooltip owner lifecycle

## Profile scope

The historical contract below is for Wrath, with Wrath simulator proof. The other
clients follow the newer behavior: **VERIFIED** on Retail (WM63/WM95), Mists and
Forever (clean room answer 343), **INFERRED** on PTR, Era and Anniversary:
`Hide` clears rows and releases ownership; same-owner `SetOwner` clears
without an explicit hide, while changing owners hides first. A non-table
owner is rejected before mutation. Rejected empty/ownerless `Show` also runs
hiding. See the [current timing and admission contract](tooltip-layout-timing.md).
Native execution, callback re-entry and owner-auto-hide remain unverified.
Anchor placement (mode point pairs, default displacements, cursor modes) is
specified separately in [tooltip owner anchors](tooltip-owner-anchors.md).

## Historical legacy-profile contract

`GameTooltip` ownership is separate from its lines and visibility. Explicit tooltip hiding releases ownership; `SetOwner` hides and clears content while retaining its newly assigned owner. This is documented-source corroboration, **not native execution**: [GameTooltip API reference](https://warcraft.wiki.gg/wiki/UIOBJECT_GameTooltip) describes owner, text, and append visibility behavior.

## Current lifecycle (all clients but Wrath)

The WM63 O17 Retail 12.1.5 / 70688 owner/hide contract supersedes the legacy
requirements below for Retail/PTR. The other clients but Wrath share the
content, ownership and visibility rules; they keep their own anchor modes.

- `SetOwner` clears content for the same or a different owner. Same-owner
  assignment does not hide; reassignment hides through the ordinary lifecycle
  before recording the new owner. Retail/PTR anchor modes follow the WM63 path.
- `Hide` clears content even when already hidden and releases the owner. On
  Retail/PTR it also resets the anchor mode and displacements, without removing
  the existing points; the other clients keep them (UNKNOWN).
- Clear notification (WM63 O17 §7, Retail 12.1.5 / 70688): a clear dispatches
  its notification only when the prior line count was nonzero, after the
  per-line resets and before a new owner is recorded. Native `VERIFIED` order;
  the public script name stays inferred, so tests assert dispatch count and
  order rather than the name. The clear also empties and hides the used pooled
  line FontStrings and keeps their allocation for reuse.
- The pinned `Blizzard_GameTooltip/Mainline/GameTooltip.xml` binds that
  notification with an `<OnTooltipCleared>` element to `GameTooltip_ClearMoney`
  and `SharedTooltip_ClearInsertedFrames`. XML tooltip script elements bind for
  a GameTooltip when the client has the name
  ([tooltip script names](tooltip-script-names.md)).
- Forever's original `Blizzard_GameTooltip/Mainline/GameTooltip.xml:27` binds
  `OnHide`; `GameTooltip.lua:395-431` clears handler information.
  `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua:264-270` hides on a
  missing non-appended lookup, and `:353-355` clears `infoList`/`processingInfo`.
  Silently hiding during same-owner `SetOwner` bypasses that later cleanup and
  retains a previous successful tooltip's data.

### Forever ClearLines cached text

- [x] **VERIFIED (Forever 1.60.1.70707, R88n.5):** `ClearLines` clears text on
  cached left and right FontStrings for active rows only, and those rows are
  hidden ([named rows](tooltip-named-rows.md)); it does not visit
  unused cached entries. Cached line arrays remain available for reuse. The
  optional API test checks active and inactive cached text; the original
  `TooltipDataHandler` preservation test checks reprocessing and FontString reuse.

The `tooltip_bag_child` original-consumer regression stays unchanged. It rejects
an unmatched equip slot after two successful distinct item selections; no
fixture `Hide` or replacement consumer masks the lifecycle failure. Sizing,
attachments, other profiles and getter selection are unchanged by this extension.

## Legacy requirements (Wrath)

- [x] `Hide` and `SetShown(false)` on a shown, owned tooltip hide it, release `GetOwner`/`IsOwned` ownership and keep both simulator owner fields synchronized without clearing lines.
- [x] Explicit `Hide`, `SetShown(false)`, and `FadeOut` release ownership even if `SetOwner` already hid the tooltip; public protected-state checks still apply.
- [x] `SetOwner` clears lines and hides without discarding the newly assigned owner or changing its anchor.
- [x] Nonempty `SetText` shows an owned tooltip with replacement text; `AddLine` and `AddDoubleLine` append without showing, until `Show` is called.
- [x] Spell tooltip payloads still show after `SetOwner`; `ClearLines` empties lines while retaining ownership.
- [x] Hiding a normal frame does not release another tooltip's owner.

## How it works

- [Lua API architecture](../lua-api.md)
- [Event dispatch](../event-system.md)

## Implementation inventory

- `src/lua_api/frame/methods/core_state/visibility.rs` — shared explicit visibility transitions and tooltip owner release.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/owner.rs` — tooltip ownership, internal hiding, and `FadeOut` delegation.
- `src/lua_api/frame/methods/text_attribute_event/text.rs` — owned tooltip replacement text visibility.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/line_data.rs` and `content.rs` — append-without-show and payload-driven visibility.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/line_frames.rs` — resolve and record active cached FontString IDs, including existing Forever XML rows.

## Tests asserting this spec

- `tests/tooltip_show_hide.rs` — rejected `Show`, `Hide` and `SetOwner` with their scripts on all clients but Wrath.
- `tests/tooltip_basic.rs` — owner replacement, hidden explicit hide, SetText, append, spell payload, and existing ownership controls.
- `tests/tooltip_lifecycle_owner_lane.rs` — same-owner clear, notification count, and reassignment through the shared tooltip templates.
- `tests/tooltip_owner_clear_consumer.rs` — clear notification count and order through the cached `GameTooltip.xml` handlers and `TooltipDataHandler.lua` reprocessing; the original `OnTooltipCleared` cleanup must release inserted frames; Forever owner-reassignment and optional R88n.5 active-row cache tests on the profile-selected full-UI environment.

## Known gaps (current cycle)

- [ ] Native execution and callback observation order remain unverified: the
      evidence is static native analysis, and no live-client observation exists
      for the notification's registered-callback lifetime.

## Out of scope

- Parent-effective hiding, empty Show, profile conversion, and line-registration changes are not changed by this slice.
