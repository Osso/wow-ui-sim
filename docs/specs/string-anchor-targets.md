# String targets of SetPoint and SetAllPoints

One rule for all client profiles when Lua passes a string as the relative region.

Evidence (clean-room request 180): VERIFIED for Retail and Mists. INFERRED for PTR, Forever, Era and Anniversary. Native Wrath behaviour is UNKNOWN; it has the same rule because no string target that ran in its vendor code was missing at the call.

## What it must do

- [ ] A leading `$parent` becomes the name of the nearest named ancestor. The search starts at the immediate parent and skips unnamed ancestors. The name is `Top` if no ancestor has one. The rest of the string is appended.
- [ ] `UIParent` is a named ancestor here. The names of new frames skip it (`apply_parent_sub`).
- [ ] The result is one global name. `$parent.Title` is the name `Panel.Title`, not a key path. XML `relativeKey` has its own resolver ([XML load order](xml-load-order.md)).
- [ ] The lookup occurs once, during the call.
- [ ] A missing name is a Lua error, `<region>:SetPoint(): Couldn't find region named '<string as written>'`, and the same with `SetAllPoints`. The anchors do not change, the parent is not a substitute, and a region that appears later is not used. That the native diagnostic is a Lua error is INFERRED.

## INFERRED or UNKNOWN

- The match of `$parent` ignores case, as in XML names (INFERRED).
- `<region>` of an unnamed object is its widget type (INFERRED).
- `SetStartPoint` and `SetEndPoint` expand names in the same way (INFERRED). Their native missing-name behaviour is UNKNOWN; the simulator keeps an endpoint without a target. No vendor code passes a string.

## Implementation inventory

- `src/lua_api/frame/methods/button_anchor_hierarchy/shared.rs`: name expansion, lookup and error.
- `src/lua_api/frame/methods/button_anchor_hierarchy/anchors.rs`: `SetPoint` and `SetAllPoints`.

## Tests asserting this spec

- `tests/anchor_string_targets.rs`
- `tests/classic_region_set_all_points.rs` (Wrath)
