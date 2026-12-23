# Anonymous XML frame bindings

- [x] VERIFIED (W23, Retail 70688 and Forever 70707): Retail and Forever must not publish simulator-generated frame names for unnamed XML children, template children, or bar, thumb and color selector textures. Keep named children public even if their names resemble internal names.
- [x] VERIFIED: `$parent` skips unnamed ancestors and uses the nearest named ancestor or `Top` if none is named. Keep parent keys and scripts attached to the actual owner. A template anchor `relativeTo="$parentTarget"` under an unnamed owner resolves to that sibling whether it precedes or follows the declaration.
- [x] VERIFIED (clean-room items 60 and R88t.t2, Retail 70688 / Forever 70707): a frame name is published only when `rawget(destination, name)` is nil (`CreateFrame`, XML frames, `$parent` names). The second frame's `GetName()` still returns the name; name lookups find the first. An XML `UIParent` or `WorldFrame` definition configures the built-in frame. Other frames that the simulator creates before the XML are placeholders, which the XML frame replaces.
- [x] VERIFIED (item 63, Retail 70688 / Forever 70707): the parent is published before its XML children exist, and a `Browser` child named like its parent has no exception. INFERRED: `PhotoSharingBrowserPopup` is therefore the outer frame.
- VERIFIED (item 63, same builds): no native Frame or Browser method `NavigateTo` exists; `SetFocus` exists on Browser only. INFERRED, not executed: `PhotoSharingBrowserPopupMixin:OnEvent` calls `NavigateTo` on the outer frame and fails on `SIMPLE_BROWSER_POPUP` unless other Lua supplies it. UNKNOWN: whether these lines run on a live client. `Browser:NavigateTo` in the simulator is not native in these images (supplier UNKNOWN); it stays because `Blizzard_PhotoSharingBrowser.lua` calls it on `PhotoSharingBrowser`.
- [x] `NavigateHome` and `NavigateTo` are visible on `Browser` only. `SetFocus` is visible on `EditBox`, `Browser` and `Checkout` only: VERIFIED for Frame and Browser (item 63), INFERRED for `Checkout` from wowless data and `Blizzard_SimpleCheckout.lua`.
- [x] Regions follow the same rule, and any non-nil value (a table, a string, `false`) keeps the name ([labels](../wiki/investigations/duplicate-named-region-binding.md)).
- [ ] AnimationGroups, animations and new Font objects.
- [x] VERIFIED: `GetName()` returns nil for null names. INFERRED: anonymous objects store a null name.
- [x] VERIFIED (wowless errorhandler suite): top-level unnamed XML frames are instantiated and run their lifecycle scripts; they keep a nil name and no public alias.
- [x] Do not forward descendant keys through anonymous frames created by Lua inside a template handler. Bind SimpleHTML fonts and empty button slots even if the owner is unnamed.
- [x] The first frame keeps the global name on every client: VERIFIED on PTR 12.1.7 and Mists 5.5.4 (item 66a); INFERRED on Era, Anniversary and Wrath, for which no client image exists. `global_owns_name` is the rule for frames and regions.
- [x] No simulator bootstrap table may take a name that vendor XML creates, because it would keep the vendor object out of the global. Frames from the bootstrap are placeholders and give way.
- [x] The unnamed-object rules above are checked on Retail and Forever only.

`tests/wowless_anonymous_frames.rs` checks object identity and global enumeration, including the runtime template path. This contract concerns child creation, not root XML lifecycle order.
