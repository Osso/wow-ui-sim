# Texture template anchors

XML texture instances retain template anchors unless the instance declares its own anchors. The resolver lives in `crates/sim-xml/src/template.rs`; see [XML templates](../wiki/systems/xml-template-system.md).

## What it must do

- [x] Preserve template anchors for XML-loaded and runtime-created frame children, including the half-width backgrounds and 51-pixel top inset used by PTR 70493 `Blizzard_PlayerSpells/Mainline/SpellBook/Blizzard_SpellBookTemplates.xml:41-51`.
- [x] Use instance anchors in place of inherited anchors when explicitly supplied.
- [ ] A layer Texture or MaskTexture without a point after its XML load has `TOPLEFT` and `BOTTOMRIGHT` on its parent, also with `useAtlasSize`, `<Size>`, hidden or a parentKey (**VERIFIED**, clean-room 227).
- [ ] `CreateTexture` or `CreateMaskTexture` with a texture template without anchors gives the same two points; without a template it gives none, and `SetAtlas` and `SetSize` add none (**VERIFIED** for Mists; Retail and Forever have one **INFERRED** link, clean-room 229).
- [ ] After those two points, `SetSize` and `SetPoint("CENTER")` without `ClearAllPoints` give three points, and `GetSize` stays the parent size (edges win: **VERIFIED** for Mists, **INFERRED** for Retail and Forever; the size: **INFERRED**).
- [ ] `CreateFontString` with a found font string template without anchors has one point on its parent: `LEFT` for `justifyH` LEFT, `RIGHT` for RIGHT, else `CENTER`. A later `SetPoint` adds or replaces only its own slot (**VERIFIED**, clean-room 229).
- [ ] `CreateFontString` with the name of a Font object gives no point. The Font object also wins over a font string template of the same name (**VERIFIED** Retail and Mists, clean-room 230; **INFERRED** the other clients).
- [ ] A button slot texture with `useAtlasSize="true"` has its atlas size (**INFERRED** from the Forever LFG category), and `Texture:SetAtlas` does not change the shown state of a highlight slot (**INFERRED**, clean-room 229). Shown-flag rules: [button highlight](button-locked-highlight-rendering.md).

## How it works

- [XML template system](../wiki/systems/xml-template-system.md)

## Implementation inventory

- `crates/sim-xml/src/template.rs`: merges anchors with other texture properties.
- `src/loader/xml_texture.rs`: default points of layer textures and masks.
- `src/loader/button.rs`: atlas size of button slot textures.
- `src/lua_api/frame/methods/button_anchor_hierarchy/hierarchy.rs`: default points after a runtime template load.
- `src/lua_api/frame/methods/button_anchor_hierarchy/font_strings.rs`: default point of a runtime font string template.

## Tests asserting this spec

- `tests/spellbook_layout.rs::spellbook_texture_templates_preserve_half_page_anchors`: concrete half-page geometry and explicit instance replacement on both creation paths.
- `tests/spellbook_layout.rs::spellbook_layout_stays_locked`: unchanged original Blizzard spellbook geometry consumer.
- `src/loader/tests/xml_basics_extra.rs`: default points, template creation and button slot atlas size.
- `tests/forever_lfg_vanilla_style_apis.rs::listing_category_buttons_fit_the_original_category_view`: the 418×67 category.

## Known gaps (current cycle)

- [ ] `CreateTexture` with a texture template does not apply the template anchors or `setAllPoints` with a `relativeTo`.
- [ ] `CreateFontString` with a font string template does not apply the template anchors or `setAllPoints`.
- [ ] A region with an edge, the center and a set size keeps its set size. Native takes the size from the two points (**INFERRED**, clean-room 229).
- [ ] Complete merged-tree preservation proof. PTR and Retail original spellbook tests and the synthetic anchor regression pass. The synthetic case also passes on Forever; its Retail-geometry spellbook fixtures still fail and do not establish a resolver regression.

## Out of scope

Native empty-anchor and conflicting `setAllPoints` precedence, recursive texture-template chains, rendering changes, and vendor edits.
