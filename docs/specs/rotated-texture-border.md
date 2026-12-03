# Rotated texture corner UVs

VERIFIED: the selected Forever `Blizzard_SharedXML/MixinUtil.lua:8–70` DrawLine consumer creates a non-axis-aligned quad with out-of-range UV coordinates.

INFERRED: For non-axis-aligned explicit corner mappings, sample the texture inside the unit UV square and leave the rest transparent. Preserve interpolated UV mapping and existing axis-aligned/quarter-turn repeating texture behavior. This applies across profiles, not only to TaxiFrame. Native sampler border behavior is unknown.
