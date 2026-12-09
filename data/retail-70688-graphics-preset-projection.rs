// Retail 12.1.5.70688: exact-case projection of the native component inputs.
// Index 0 starts at step 0. Advance once when any registered component changes.
// An absent component reads as zero. RAIDSSAO vs RAIDssao is INFERRED exact-case.
// Handoff input SHA-256:
// retail-70688-graphics-preset-components.tsv: f9d2b98f85d70cf228b60492bee5f0f2478cc9dd5e53190eba47e2aab62c01f8
// retail-70688-graphics-preset-labels.tsv: 1b3ae3e7c2296fed25a23fe24a3213ab4b51a99af3640996c7727f9d914fc0f8
// retail-70688-graphics-preset-indices.md: edc52571b03eb182dda3d97ef244a85e139d320cd1103240d1b74714a4095c42
&[
    ("graphicsTextureResolution", [0, 1, 1, 1, 2, 2, 2, 2, 2, 2]),
    ("graphicsSpellDensity", [0, 0, 0, 1, 1, 1, 1, 2, 2, 2]),
    ("graphicsProjectedTextures", [0, 1, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("graphicsViewDistance", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ("graphicsGroundClutter", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ("graphicsEnvironmentDetail", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ("graphicsShadowQuality", [0, 0, 0, 1, 2, 3, 3, 4, 5, 5]),
    ("graphicsLiquidDetail", [0, 0, 1, 1, 2, 2, 2, 2, 2, 3]),
    ("graphicsParticleDensity", [0, 1, 1, 2, 3, 4, 4, 5, 5, 5]),
    ("graphicsSSAO", [0, 0, 0, 1, 2, 3, 3, 4, 4, 4]),
    ("graphicsDepthEffects", [0, 0, 0, 1, 2, 3, 3, 3, 3, 3]),
    ("graphicsComputeEffects", [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]),
    ("graphicsOutlineMode", [0, 0, 0, 0, 1, 1, 2, 2, 2, 2]),
    ("raidGraphicsTextureResolution", [0, 1, 1, 1, 2, 2, 2, 2, 2, 2]),
    ("raidGraphicsSpellDensity", [0, 0, 0, 1, 1, 1, 1, 2, 2, 2]),
    ("raidGraphicsProjectedTextures", [0, 1, 1, 1, 1, 1, 1, 1, 1, 1]),
    ("raidGraphicsViewDistance", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ("raidGraphicsGroundClutter", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ("raidGraphicsEnvironmentDetail", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ("raidGraphicsShadowQuality", [0, 0, 0, 1, 2, 3, 3, 4, 5, 5]),
    ("raidGraphicsLiquidDetail", [0, 0, 1, 1, 2, 2, 2, 2, 2, 3]),
    ("raidGraphicsParticleDensity", [0, 1, 1, 2, 3, 4, 4, 5, 5, 5]),
    ("raidGraphicsSSAO", [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ("raidGraphicsDepthEffects", [0, 0, 0, 1, 2, 3, 3, 3, 3, 3]),
    ("raidGraphicsComputeEffects", [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]),
    ("raidGraphicsOutlineMode", [0, 0, 0, 0, 1, 1, 2, 2, 2, 2]),
]
