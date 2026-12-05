# Character-create service restrictions

- VERIFIED: Retail and Forever `Blizzard_GlueXML/Mainline/CharacterServices.lua:246–252` reject trial boost availability when either `C_CharacterCreation.IsNewPlayerRestricted()` or `IsTrialAccountRestricted()` is true. The Glue TOCs include this family file.
- INFERRED: each Glue query reports its independent host-supplied creation restriction, without substituting the general account type or tutorial decision. Both default false solely to preserve the former offline scenario. Other profiles retain their prior fallbacks.
- UNKNOWN: native account criteria, update lifecycle, and the native relationship with the general account type. Neither pinned generated catalog declares these exact queries. The trial-boost service feature-table decision is separate and not modeled by these inputs.
