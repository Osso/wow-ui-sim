# Character creation template catalog

- VERIFIED (consumer): Retail `Blizzard_GlueXML_Mainline.toc` selects `Mainline/CharacterSelect.lua:1172–1216`. The original update function displays the tool tray frame only when the template count is positive and the server is connected. The dropdown reads name and description for each one-based index. Forever excludes Mainline tool tray templates (`Blizzard_GlueXML.toc:67`), so its template catalog is not changed.
- INFERRED: ordered host-supplied `(name, description)` rows determine `C_CharacterCreation.GetNumCharacterTemplates()` and `GetCharacterTemplateInfo(index)`. An empty catalog returns zero count; an out-of-range index returns no values. PTR and Forever have the same two functions; Classic has none.
- UNKNOWN: native catalog source, missing-index behavior and template application lifecycle. No pinned generated declarations were found. This models discovery and metadata, not creating a character from a template.
