# Duplicate Named Region Binding

The first object that publishes a name keeps the global. A later texture, mask, line or font string with the same name stays a separate object, and `GetName` returns its own name.

## Native rule

- The publisher writes `_G[name]` only when the value is nil; `false` also stays. VERIFIED for regions on Retail and Forever (clean-room item 64c). VERIFIED for frames on PTR and Mists (item 66a), INFERRED for regions there. INFERRED on Wrath, Era and Anniversary.
- XML creates special textures (status bar, slider thumb, button states, color select) with internal constructors and setters. It does not call the public `Create*` or `Set*Texture` methods. VERIFIED on Retail and Forever (item 64a, 64b). INFERRED: `hooksecurefunc` hooks on these methods do not run.
- `GetName` of the later region: INFERRED.

## Symptoms of the old rule

- `Blizzard_GMChatUI.xml` defines two `GMChatTabBG` textures, and the second anchors to `$parentBG`. When the second texture took the name, it anchored to itself, `SetPoint` rejected the cycle and `GMChatStatusFrame` was not created. An exception for textures and font strings with the same parent fixed only this case.
- `FriendsFrameTitleText` was the title of the nested `IgnoreListWindow`, so the Friends frame wrote its title there.

## Fix

- `global_owns_name` is the rule: any non-nil global except a simulator placeholder. `register_region` keeps the widget-name index on the owner, and `bind_named_region_global` publishes with the same function as frames.
- Generated XML code gets the functions behind the special-texture methods as native arguments (`XmlLuaArgs::bind_special_texture_method`).
- Animation groups, animations and control points keep their earlier publication; their native rule is UNKNOWN on Mists.

- Bootstrap tables that took a vendor name were removed: `UIFrameManager` (all clients), `ContainerFrameContainer` (all except Retail, which had none), and on Mists `UIWidgetManager`, `ChatAlertFrame`, `MiniMapTrackingBackground`, `MiniMapTrackingIcon` and the `CharacterFrame` preload, and on Wrath `MiniMapTrackingIcon`. `bootstrap_leaves_vendor_xml_names_vacant` checks the main ones.

## Coverage

- `duplicate_named_textures_keep_first_global_binding`: siblings and the anchor to the first texture.
- `named_regions`: four region types, different parents, existing table, string and `false`.
- `special_texture_natives`: replaced public methods are not called, from XML and from `CreateFrame` templates; existing globals stay.
- `blizzard_gm_chat_ui_publishes_gm_chat_frame_global`: both GMChat XML roots publish.

## Sources

- [helpers_shared.rs](../../../src/lua_api/globals/create_frame/helpers_shared.rs) — rule and publication
- [shared.rs](../../../src/lua_api/frame/methods/button_anchor_hierarchy/shared.rs) — region binding
- [xml_lua_args.rs](../../../src/loader/xml_lua_args.rs) — native functions for generated XML code
- [addon-loading-pipeline.md](../../addon-loading-pipeline.md) — XML/addon loading context

## See Also

- [[global-frame-index]] — named frame and region lookup
- [[xml-template-system]] — XML frame/template creation pipeline
