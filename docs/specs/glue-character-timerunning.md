# Glue character timerunning membership

VERIFIED: Retail `Blizzard_GlueXML_Mainline.toc:32` includes `Mainline/CharacterSelect/CharacterSelectUI.xml:13`, with `CharacterSelectHeaderMixin.Initialize` at `CharacterSelectUI.lua:675–710`. The original header queries `IsCharacterTimerunning(guid)` for the icon. No declaration for this exact API was found in either pinned generated documentation directory.

INFERRED: The requested GUID resolves to the existing host roster record. A nonzero supplied season denotes timerunning membership. Missing, unresolved and zero season records are false. UNKNOWN: native argument validation, season conversion states, and screen-specific registration.
