# Texture template anchors

XML regions keep the points of their templates and add their own. The resolver lives in `crates/sim-xml/src/template.rs`; see [XML templates](../wiki/systems/xml-template-system.md).

## What it must do

- [x] Preserve template anchors for XML-loaded and runtime-created frame children, including the half-width backgrounds and 51-pixel top inset used by PTR 70493 `Blizzard_PlayerSpells/Mainline/SpellBook/Blizzard_SpellBookTemplates.xml:41-51`.
- [ ] The nodes of a layer region or button slot texture give their points in order, templates first. A later anchor replaces only the same point. `setAllPoints="true"` drops the earlier points and fills the parent; a node with `<Anchors>` ignores its own `setAllPoints`; `false` does nothing (**VERIFIED** on Retail, Forever and Mists, clean-room 475 Q1; **INFERRED** on the other clients).
- [ ] A texture node applies its templates first, at every level: file, size, scale, color, gradient, points, mixins, key values, scripts and animation groups. A later value wins; mixins, key values and animation groups of all nodes stay (**VERIFIED** on Retail, Forever and Mists, clean-room 475 Q1 and 477 Q2; alpha **INFERRED**).
- [ ] Each node sets its own `parentKey` and then its own `parentArray` on the parent, templates first; none removes an earlier one, and a later region takes a key from an earlier region (**VERIFIED** on Retail, Forever and Mists, clean-room 475 Q2 and 477 Q3b). The state textures of a button, the bar and thumb textures and the color select textures do the same, from the texture templates of their element (**INFERRED**, 449 6.6 and 7C.2).
- [ ] `snapToPixelGrid` and `texelSnappingBias` of the XML set the values of layer, button state, bar and thumb textures, also from a template. Without them a new texture of any kind has snapping on and a bias of 0.3 in single precision; the setter and the attribute limit the bias to 0..1, and a value that is not a number gives the usage error (clean-room 478 Q2: **VERIFIED** on Retail, Forever and Mists, the usage error and the other clients **INFERRED**). Only the getters use them; drawing does not (simulator limit).
- [ ] `inherits` of a texture is one name. It is not split at commas: a value with a comma finds no template and gives `Couldn't find inherited node` (**VERIFIED** on Retail, Forever and Mists, clean-room 477 Q2).
- [ ] `inherits` of a font string is a comma list. Each name is first a Font object, then a template; only the first Font object of a list counts, and a later one gives a warning (**VERIFIED** on Retail, Forever and Mists, clean-room 477 Q2; "of a list" is **INFERRED**, and the text of the warning is **UNKNOWN**).
- [ ] A font string applies all its template nodes first, at every level: mixins, text, size, points, hidden, alpha, key values, scripts, animation groups, `parentKey` and `parentArray`. The `OnLoad` of a template runs on all clients (**VERIFIED** on Retail, Forever and Mists, clean-room 477 Q2 and Q3; hidden and alpha **INFERRED**; Era, Anniversary and Wrath are an **ASSUMPTION**).
- [ ] Each name of an `inherits` list of a font string or animation group loads completely, from left to right. A base that two names share applies twice: its second load wins over the first name, and its `parentArray` gets the object twice. Only a cycle ends a chain; a mixin applies once (clean-room 478 Q1).
- [ ] `CreateTexture`, `CreateMaskTexture`, `CreateLine` and `CreateFontString` load the content of every template level inside the call, in the order of the XML load; `OnLoad` runs before the call returns. The template argument is one literal name (**VERIFIED** on Retail, Forever and Mists for `CreateTexture` and `CreateFontString`, **INFERRED** for the others, clean-room 477 Q3). The content runs under the source of the addon that declares the template (**INFERRED** from frame templates).
- [ ] The mixins of all levels come first, then their key values, then the attributes and points, then the animation groups, then the scripts and `OnLoad` (mixins and key values first: **VERIFIED** on Retail, **INFERRED** on Forever and Mists, clean-room 477; animation groups before scripts **INFERRED**).
- [ ] The load of a region ends with its `OnLoad`, then its `OnShow` if the region is visible, directly and not queued. `CreateTexture` and `CreateFontString` do this inside the call (**VERIFIED** on Retail, Forever and Mists, clean-room 477 Q3); a region of an XML layer does the same (**INFERRED**).
- [ ] A name that no template has gives `Couldn't find inherited node` at every template level, for layer textures and font strings on Retail and Forever.
- [ ] A layer FontString without a point has one point on its parent, by its final `justifyH`, also from a template or a Font object (**VERIFIED**, clean-room 227).
- [ ] A layer Texture or MaskTexture without a point after its XML load has `TOPLEFT` and `BOTTOMRIGHT` on its parent, also with `useAtlasSize`, `<Size>`, hidden or a parentKey (**VERIFIED**, clean-room 227).
- [ ] `CreateTexture` or `CreateMaskTexture` with a texture template without anchors gives the same two points; without a template it gives none, and `SetAtlas` and `SetSize` add none (**VERIFIED** for Mists; Retail and Forever have one **INFERRED** link, clean-room 229).
- [ ] After those two points, `SetSize` and `SetPoint("CENTER")` without `ClearAllPoints` give three points, and `GetSize` stays the parent size (edges win: **VERIFIED** for Mists, **INFERRED** for Retail and Forever; the size: **INFERRED**).
- [ ] `CreateFontString` with a found font string template without anchors has one point on its parent: `LEFT` for `justifyH` LEFT, `RIGHT` for RIGHT, else `CENTER`. A later `SetPoint` adds or replaces only its own slot (**VERIFIED**, clean-room 229).
- [ ] `CreateFontString` with the name of a Font object gives no point. The Font object also wins over a font string template of the same name (**VERIFIED** Retail and Mists, clean-room 230; **INFERRED** the other clients).
- [ ] A button slot texture with `useAtlasSize="true"` has its atlas size (**INFERRED** from the Forever LFG category), and `Texture:SetAtlas` does not change the shown state of a highlight slot (**INFERRED**, clean-room 229). Shown-flag rules: [button highlight](button-locked-highlight-rendering.md).

## How it works

- [XML template system](../wiki/systems/xml-template-system.md)

## Implementation inventory

- `crates/sim-xml/src/template.rs`: merges the nodes of a texture and of a font string.
- `src/loader/xml_texture.rs`: default points of layer textures and masks.
- `src/loader/button.rs`: atlas size and parent links of button slot textures.
- `src/loader/xml_frame_extras.rs`: parent links of bar, thumb and color select textures.
- `src/loader/region_template.rs`: the template load of the region factories.
- `src/lua_api/frame/methods/button_anchor_hierarchy/{hierarchy,font_strings}.rs`: the region factories.

## Tests asserting this spec

- `tests/spellbook_layout.rs::spellbook_texture_templates_preserve_half_page_anchors`: concrete half-page geometry and replacement of the same point on both creation paths.
- `tests/spellbook_layout.rs::spellbook_layout_stays_locked`: unchanged original Blizzard spellbook geometry consumer.
- `src/loader/tests/xml_basics_extra.rs`: content, parent links and points of several nodes, default points, template creation and button slot atlas size.
- `src/loader/tests/special_texture_natives.rs::slot_textures_set_the_parent_links_of_every_template_level`: keys and array of three levels on each slot kind.
- `src/loader/tests/xml_basics_extra.rs::a_region_of_a_new_frame_gets_on_show_once`: count for a visible, a hidden and a later shown frame, by XML and `CreateFrame`, also in a template child.
- `src/loader/tests/xml_basics_extra.rs::a_visible_region_runs_on_show_after_its_on_load`: order, hidden region and hidden parent, by XML and by both factories.
- `tests/forever_lfg_vanilla_style_apis.rs::listing_category_buttons_fit_the_original_category_view`: the 418×67 category.

## Known gaps (current cycle)

- [ ] A region with an edge, the center and a set size keeps its set size. Native takes the size from the two points (**INFERRED**, clean-room 229).
- [ ] Complete merged-tree preservation proof. PTR and Retail original spellbook tests and the synthetic anchor regression pass. The synthetic case also passes on Forever; its Retail-geometry spellbook fixtures still fail and do not establish a resolver regression.

## Out of scope

Native empty-anchor behavior, rendering changes, and vendor edits.
