# UiMapPoint original constructor ownership

Retail's original ObjectAPI owns `UiMapPoint.CreateFromCoordinates` and
`CreateFromVector2D`. Temporary constructor removal is a PRESERVATION change,
not a fix for the currently unmodeled waypoint callback.

## Ownership and scope

`Blizzard_ObjectAPI_Mainline.toc` selects `Mainline/UiMapPoint.lua` for Game,
mainline. The original file replaces the `UiMapPoint` table and supplies the
constructors before WorldMap loading. Coordinates produce a real Vector2D;
the vector constructor preserves the supplied object's identity. Both retain
optional z. The old temporary constructors produced flat x/y tables instead.

Retail, PTR and Forever have the original file. Mists, Era and Anniversary have
no `UiMapPoint` and no stock use, so the temporary constructors are deleted on
every client.
No original Blizzard source is changed.

## Proof boundary

`tests/stub_f_uimap_point_ownership.rs` follows ordinary selected game startup
and WorldMap addon loading, checks original source bindings, and verifies
multiple coordinate/map/z inputs and shared-vector identity/mutation. It
asserts unfiltered startup/load errors are empty. These are preservation selectors, not a RED waypoint test.

The earlier runtime diagnostic found the actual WaypointLocation provider,
but `C_Map.SetUserWaypoint`, `GetUserWaypoint`,
`GetUserWaypointPositionForMap`, and `CanSetUserWaypointOnMap` were absent.
Original refresh and click callbacks therefore fail before the relevant
constructor use. Native API modeling is separate work; no fake provider,
manual native state or guessed waypoint implementation belongs in this slice.

## Sources

- [Original ownership selector](../../../tests/stub_f_uimap_point_ownership.rs)
- Runtime cache: `Blizzard_ObjectAPI/Blizzard_ObjectAPI_Mainline.toc` and
  `Blizzard_ObjectAPI/Mainline/UiMapPoint.lua` (Retail).
- Tracker `lt-6c8e`, coordinator dispositions #884 and #895: Retail-only
  preservation permitted; waypoint modeling is a separate prerequisite.

## See Also

- [[consumer-selection-and-red-proof]] — runtime selection and preservation labels.
