# Widget metatable queries

The native widget metatable queries return simulator widget method tables without allocating live frames. See [widget system](../widget-system.md).

## What it must do

- [x] **INFERRED:** On Retail and Forever, `GetEditBoxMetatable()` returns the shared EditBox metatable. The stock numeric spinner enables and disables its edit box and both buttons without adding an EditBox to `EnumerateFrames`.

- [x] **INFERRED:** On Retail and Forever, `GetButtonMetatable()` returns the shared Button metatable. Loading the original restricted frame module must not create a live Button just to query its methods.

- [ ] On every client, `GetFrameMetatable()`, `GetButtonMetatable()`, `GetEditBoxMetatable()` and `GetFontStringMetatable()` return the widget type's metatable, and calls create no widget. Retail, PTR and Forever also have `GetTextureMetatable()`. PTR, Mists, Wrath, Era and Anniversary behavior is **INFERRED** from the Retail decision.

- [x] The metatable of an object holds no method. Its only key is `__index`, the method table. A method that an addon adds to `__index` reaches the existing objects that share it.

- [ ] An assignment `parent.Key = child` of a new key mirrors the child key to the widget registry, also when an addon replaced the metatable. An own `__newindex` of the addon takes the assignment; `rawset` is not mirrored. The VM tells the simulator about the store (`backed_store_hook`).

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/widget_metatables.rs`: registered metatable getters.
- `src/lua_api/methods.rs`: widget metatable cache lookup.
- `src/lua_api/env_init/frames.rs`: `init_frame_metatable` registers the methods in `__index`.

## Tests asserting this spec

- `tests/widget_metatable_getters.rs`: identity and widget count after ten calls on each client.
- `tests/widget_metatable_getters.rs`: metatable keys and an added `__index` method on Frame, Texture, FontString, AnimationGroup and WorldFrame.
- `tests/workaround_consumer_models.rs`: numeric spinner disabled and enabled states; restricted addon setup with and without a preexisting button.

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Retail native getter arguments, mutable metatable fields and allocation visibility; Forever per-instance identity and restriction policy.

## Out of scope

- Changes to the set of methods exposed by any widget type.

**VERIFIED:** Retail 70688 `data/project/secure-publication/retail-12-1-5-70688.csv:5194,5276` records both registrations. `Blizzard_RestrictedAddOnEnvironment.toc:2–9` selects `RestrictedFrames.lua`, which copies the Button method table at line 55 and uses the captured methods at lines 673–688. No declaration was found in the pinned generated documentation. Retail `Blizzard_SharedXML.toc:201–202` selects `Shared/InputBox/InputBoxTemplates.lua` and `.xml`; `InputBoxTemplates.lua:307–311` calls the EditBox metatable's `SetEnabled` in the spinner method.

**VERIFIED (Forever 70707, R88h219):** `GetEditBoxMetatable()` reads its saved registry key, returns one value, ignores all arguments and allocates no object. The selected `Blizzard_SharedXML.toc:2,212` includes `Shared/InputBox/InputBoxTemplates.lua:315–319`. The original spinner calls the queried methods with disabled and enabled inputs. Per-instance identity and publication restrictions are UNKNOWN.

**VERIFIED (Forever 70707, R88h219):** `GetButtonMetatable()` reads its own saved registry key, returns one value, ignores all arguments and allocates no object. `Blizzard_RestrictedAddOnEnvironment.toc:2–3,9` selects `RestrictedFrames.lua:55,673–689`; the original restricted addon copies the method table and invokes the real Button enable/disable methods. Publication restrictions remain UNKNOWN.

**VERIFIED (R88h219):** The three Forever getter registrations use name/function pairs with no per-entry flags. This does not establish the availability of these globals in every Lua environment (UNKNOWN).
