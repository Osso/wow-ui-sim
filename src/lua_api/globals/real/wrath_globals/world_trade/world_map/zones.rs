//! Wrath continents and zones in `GetMapZones` order (INFERRED: alphabetical).
//!
//! `file` is the `Interface\WorldMap` folder. `area_id` is the `GetCurrentMapAreaID` value
//! (INFERRED: the 3.3.5 `WorldMapArea` ID plus one). `ui_map` keys the rectangles;
//! Retail has none for the Alterac Mountains.

pub(super) struct Zone {
    pub name: &'static str,
    pub file: &'static str,
    pub area_id: i32,
    pub ui_map: u32,
}

pub(super) struct Continent {
    pub map: Zone,
    /// `Map.db2` number of the world that the continent map shows.
    pub world_map: i32,
    pub zones: &'static [Zone],
}

const fn zone(name: &'static str, file: &'static str, area_id: i32, ui_map: u32) -> Zone {
    Zone {
        name,
        file,
        area_id,
        ui_map,
    }
}

pub(super) static CONTINENTS: [Continent; 4] = [
    Continent {
        map: zone("Kalimdor", "Kalimdor", 14, 12),
        world_map: 1,
        zones: KALIMDOR,
    },
    Continent {
        map: zone("Eastern Kingdoms", "Azeroth", 15, 13),
        world_map: 0,
        zones: EASTERN_KINGDOMS,
    },
    Continent {
        map: zone("Outland", "Expansion01", 467, 101),
        world_map: 530,
        zones: OUTLAND,
    },
    Continent {
        map: zone("Northrend", "Northrend", 486, 113),
        world_map: 571,
        zones: NORTHREND,
    },
];

const KALIMDOR: &[Zone] = &[
    zone("Ashenvale", "Ashenvale", 44, 63),
    zone("Azshara", "Aszhara", 182, 76),
    zone("Azuremyst Isle", "AzuremystIsle", 465, 97),
    zone("Bloodmyst Isle", "BloodmystIsle", 477, 106),
    zone("Darkshore", "Darkshore", 43, 62),
    zone("Darnassus", "Darnassis", 382, 89),
    zone("Desolace", "Desolace", 102, 66),
    zone("Durotar", "Durotar", 5, 1),
    zone("Dustwallow Marsh", "Dustwallow", 142, 70),
    zone("Felwood", "Felwood", 183, 77),
    zone("Feralas", "Feralas", 122, 69),
    zone("Moonglade", "Moonglade", 242, 80),
    zone("Mulgore", "Mulgore", 10, 7),
    zone("Orgrimmar", "Ogrimmar", 322, 85),
    zone("Silithus", "Silithus", 262, 81),
    zone("Stonetalon Mountains", "StonetalonMountains", 82, 65),
    zone("Tanaris", "Tanaris", 162, 71),
    zone("Teldrassil", "Teldrassil", 42, 57),
    zone("The Barrens", "Barrens", 12, 10),
    zone("The Exodar", "TheExodar", 472, 103),
    zone("Thousand Needles", "ThousandNeedles", 62, 64),
    zone("Thunder Bluff", "ThunderBluff", 363, 88),
    zone("Un'Goro Crater", "UngoroCrater", 202, 78),
    zone("Winterspring", "Winterspring", 282, 83),
];

const EASTERN_KINGDOMS: &[Zone] = &[
    zone("Alterac Mountains", "Alterac", 16, 1416),
    zone("Arathi Highlands", "Arathi", 17, 14),
    zone("Badlands", "Badlands", 18, 15),
    zone("Blasted Lands", "BlastedLands", 20, 17),
    zone("Burning Steppes", "BurningSteppes", 30, 36),
    zone("Deadwind Pass", "DeadwindPass", 33, 42),
    zone("Dun Morogh", "DunMorogh", 28, 27),
    zone("Duskwood", "Duskwood", 35, 47),
    zone("Eastern Plaguelands", "EasternPlaguelands", 24, 23),
    zone("Elwynn Forest", "Elwynn", 31, 37),
    zone("Eversong Woods", "EversongWoods", 463, 94),
    zone("Ghostlands", "Ghostlands", 464, 95),
    zone("Hillsbrad Foothills", "Hilsbrad", 25, 25),
    zone("Ironforge", "Ironforge", 342, 87),
    zone("Isle of Quel'Danas", "Sunwell", 500, 122),
    zone("Loch Modan", "LochModan", 36, 48),
    zone("Redridge Mountains", "Redridge", 37, 49),
    zone("Searing Gorge", "SearingGorge", 29, 32),
    zone("Silvermoon City", "SilvermoonCity", 481, 110),
    zone("Silverpine Forest", "Silverpine", 22, 21),
    zone("Stormwind City", "Stormwind", 302, 84),
    zone("Stranglethorn Vale", "Stranglethorn", 38, 224),
    zone("Swamp of Sorrows", "SwampOfSorrows", 39, 51),
    zone("The Hinterlands", "Hinterlands", 27, 26),
    zone("Tirisfal Glades", "Tirisfal", 21, 18),
    zone("Undercity", "Undercity", 383, 90),
    zone("Western Plaguelands", "WesternPlaguelands", 23, 22),
    zone("Westfall", "Westfall", 40, 52),
    zone("Wetlands", "Wetlands", 41, 56),
];

const OUTLAND: &[Zone] = &[
    zone("Blade's Edge Mountains", "BladesEdgeMountains", 476, 105),
    zone("Hellfire Peninsula", "Hellfire", 466, 100),
    zone("Nagrand", "Nagrand", 478, 107),
    zone("Netherstorm", "Netherstorm", 480, 109),
    zone("Shadowmoon Valley", "ShadowmoonValley", 474, 104),
    zone("Shattrath City", "ShattrathCity", 482, 111),
    zone("Terokkar Forest", "TerokkarForest", 479, 108),
    zone("Zangarmarsh", "Zangarmarsh", 468, 102),
];

const NORTHREND: &[Zone] = &[
    zone("Borean Tundra", "BoreanTundra", 487, 114),
    zone("Crystalsong Forest", "CrystalsongForest", 511, 127),
    zone("Dalaran", "Dalaran", 505, 125),
    zone("Dragonblight", "Dragonblight", 489, 115),
    zone("Grizzly Hills", "GrizzlyHills", 491, 116),
    zone("Howling Fjord", "HowlingFjord", 492, 117),
    zone("Hrothgar's Landing", "HrothgarsLanding", 542, 170),
    zone("Icecrown", "IcecrownGlacier", 493, 118),
    zone("Sholazar Basin", "SholazarBasin", 494, 119),
    zone("The Storm Peaks", "TheStormPeaks", 496, 120),
    zone("Wintergrasp", "LakeWintergrasp", 502, 123),
    zone("Zul'Drak", "ZulDrak", 497, 121),
];
