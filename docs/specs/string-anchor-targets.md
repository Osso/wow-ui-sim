# `$parent` names and string anchor targets

One rule for all client profiles when a script or XML names an object with `$parent`, or when Lua passes a string as the relative region of an anchor or a line endpoint.

Evidence (clean-room requests 180 and 184): VERIFIED for Retail and Mists. INFERRED for PTR, Forever, Era and Anniversary. Native Wrath behaviour is UNKNOWN; it has the same rule because no string target that ran in its vendor code was missing at the call.

## What it must do

- [ ] A leading `$parent` becomes the name of the nearest named ancestor. The search starts at the immediate parent and skips unnamed ancestors. The name is `Top` if no ancestor has one. The rest of the string is appended as written.
- [ ] Object names (frames, textures, font strings, lines, animations, XML) and anchor targets use the same rule.
- [ ] The match of `$parent` ignores case. A `$parent` that is not at the start stays as written.
- [ ] `UIParent` has no exclusion. The name `UIParentX` for `$parentX` on an explicit child of `UIParent` is INFERRED from that.
- [ ] A frame without a parent argument has no named ancestor, also where the simulator gives it `UIParent` as the default. Its `$parentX` is `TopX`. `SetParent` ends that state.
- [ ] A string target is one global name. `$parent.Title` is the name `Panel.Title`, not a key path. XML `relativeKey` has its own resolver ([XML load order](xml-load-order.md)).
- [ ] The lookup occurs once, during the call.
- [ ] A missing name is a Lua error, `<region>:SetPoint(): Couldn't find region named '<string as written>'`, and the same with `SetAllPoints`. The anchors do not change, the parent is not a substitute, and a region that appears later is not used. That the native diagnostic is a Lua error is INFERRED.
- [ ] `<region>` is the name of the object, or the result of `GetObjectType` for an unnamed object.
- [ ] `SetPoint()` without arguments raises `<region>:SetPoint(): Usage: ("point" [, region or nil] [, "relativePoint"] [, offsetX, offsetY]` on every client but Wrath. The text has no taint line and is cut to 199 bytes. VERIFIED for Retail, PTR, Forever and Mists (clean-room answer 407), INFERRED for Era and Anniversary. In combat the refusal of a protected region comes before this check, thus without an error. Wrath is UNKNOWN and keeps its old error.
- [ ] A wrong point raises `Invalid region point <name>`, a wrong relative point `Unknown region point <name>` (VERIFIED for Retail and Forever, answer 33). The simulator writes the prefix `Frame:SetPoint(): ` for every object; the native prefix is UNKNOWN.
- [ ] `SetStartPoint` and `SetEndPoint` have the same expansion, lookup and error. Their method text has its own parentheses: `Line:SetStartPoint()(): Couldn't find region named '$parentMissing'`. The full text is INFERRED from the verified format strings. That the endpoint does not change after the error is INFERRED.

## Limits

- An unnamed top-level XML frame that keeps `UIParent` (`toplevel` or `setAllPoints`) counts as an explicit child of it. No client has such a frame with `$parent` names.

## Implementation inventory

- `src/lua_api/globals/create_frame/helpers_shared.rs`: `expand_parent_name`, `replace_parent_prefix` and `naming_parent`.
- `src/lua_api/frame/methods/button_anchor_hierarchy/shared.rs`: lookup and error.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/anchors.rs`: `SetPoint`, `SetAllPoints` and the line endpoints.

## Tests asserting this spec

- `tests/anchor_string_targets.rs`
- `tests/parent_sub.rs`
- `tests/classic_region_set_all_points.rs` (Wrath)
