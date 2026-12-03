//! Camelot group-finder rows from exact 1.60.1.70707 DB2 exports.
//! See data/db2/wowforever-1.60.1.70707/lfg-catalog-provenance.json.

use super::*;

struct ActivityRow {
    id: u32,
    category: i32,
    group: u32,
    name: &'static str,
    short_name: &'static str,
    min_level: i32,
    max_level: i32,
    max_players: i32,
    item_level: i32,
    order: i32,
    display_type: i32,
    difficulty: i32,
}

#[rustfmt::skip]
static ACTIVITIES: &[ActivityRow] = &[
    ActivityRow { id: 796, category: 2, group: 285, name: "Wailing Caverns", short_name: "Wailing Caverns", min_level: 15, max_level: 24, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 797, category: 2, group: 285, name: "Scholomance", short_name: "Scholomance", min_level: 58, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 798, category: 2, group: 285, name: "Ragefire Chasm", short_name: "Ragefire Chasm", min_level: 13, max_level: 18, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 799, category: 2, group: 285, name: "Deadmines", short_name: "Deadmines", min_level: 17, max_level: 26, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 800, category: 2, group: 285, name: "Shadowfang Keep", short_name: "Shadowfang Keep", min_level: 20, max_level: 30, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 801, category: 2, group: 285, name: "Blackfathom Deeps", short_name: "Blackfathom Deeps", min_level: 24, max_level: 32, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 802, category: 2, group: 285, name: "Stormwind Stockades", short_name: "Stormwind Stockades", min_level: 24, max_level: 32, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 803, category: 2, group: 285, name: "Gnomeregan", short_name: "Gnomeregan", min_level: 29, max_level: 38, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 804, category: 2, group: 285, name: "Razorfen Kraul", short_name: "Razorfen Kraul", min_level: 29, max_level: 38, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 805, category: 2, group: 285, name: "Scarlet Monastery - Graveyard", short_name: "Scarlet Graveyard", min_level: 30, max_level: 38, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 806, category: 2, group: 285, name: "Razorfen Downs", short_name: "Razorfen Downs", min_level: 37, max_level: 46, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 807, category: 2, group: 285, name: "Uldaman", short_name: "Uldaman", min_level: 41, max_level: 51, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 808, category: 2, group: 285, name: "Zul'Farrak", short_name: "Zul'Farrak", min_level: 44, max_level: 54, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 809, category: 2, group: 285, name: "Maraudon", short_name: "Maraudon", min_level: 46, max_level: 55, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 810, category: 2, group: 285, name: "Sunken Temple", short_name: "Sunken Temple", min_level: 50, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 811, category: 2, group: 285, name: "Blackrock Depths", short_name: "Blackrock Depths", min_level: 52, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 812, category: 2, group: 285, name: "Lower Blackrock Spire", short_name: "Lower Blackrock Spire", min_level: 55, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 813, category: 2, group: 285, name: "Dire Maul (East)", short_name: "Dire Maul (East)", min_level: 54, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 814, category: 2, group: 285, name: "Dire Maul (West)", short_name: "Dire Maul (West)", min_level: 56, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 815, category: 2, group: 285, name: "Dire Maul (North)", short_name: "Dire Maul (North)", min_level: 56, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 816, category: 2, group: 285, name: "Stratholme (Main Gate)", short_name: "Stratholme (Main Gate)", min_level: 58, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 827, category: 2, group: 285, name: "Scarlet Monastery - Armory", short_name: "Scarlet Armory", min_level: 36, max_level: 44, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 828, category: 2, group: 285, name: "Scarlet Monastery - Cathedral", short_name: "Scarlet Cathedral", min_level: 38, max_level: 46, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 829, category: 2, group: 285, name: "Scarlet Monastery - Library", short_name: "Scarlet Library", min_level: 33, max_level: 41, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 836, category: 114, group: 290, name: "Zul'Gurub", short_name: "Zul'Gurub", min_level: 60, max_level: 60, max_players: 20, item_level: 0, order: 2, display_type: 0, difficulty: 148 },
    ActivityRow { id: 837, category: 2, group: 285, name: "Upper Blackrock Spire", short_name: "Upper Blackrock Spire", min_level: 59, max_level: 60, max_players: 10, item_level: 0, order: 0, display_type: 0, difficulty: 1 },
    ActivityRow { id: 838, category: 114, group: 290, name: "Onyxia's Lair", short_name: "Onyxia's Lair", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 1, display_type: 0, difficulty: 9 },
    ActivityRow { id: 839, category: 114, group: 290, name: "Molten Core", short_name: "Molten Core", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 0, display_type: 0, difficulty: 9 },
    ActivityRow { id: 840, category: 114, group: 290, name: "Blackwing Lair", short_name: "Blackwing Lair", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 2, display_type: 0, difficulty: 9 },
    ActivityRow { id: 841, category: 114, group: 290, name: "Naxxramas", short_name: "Naxxramas", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 4, display_type: 0, difficulty: 9 },
    ActivityRow { id: 842, category: 114, group: 290, name: "Ahn'Qiraj Ruins", short_name: "Ahn'Qiraj Ruins", min_level: 60, max_level: 60, max_players: 20, item_level: 0, order: 3, display_type: 0, difficulty: 148 },
    ActivityRow { id: 843, category: 114, group: 290, name: "Ahn'Qiraj Temple", short_name: "Ahn'Qiraj Temple", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 3, display_type: 0, difficulty: 9 },
    ActivityRow { id: 853, category: 116, group: 295, name: "Elwynn Forest", short_name: "Elwynn Forest", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 854, category: 116, group: 295, name: "Westfall", short_name: "Westfall", min_level: 8, max_level: 24, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 855, category: 116, group: 295, name: "Duskwood", short_name: "Duskwood", min_level: 18, max_level: 34, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 856, category: 116, group: 295, name: "Dun Morogh", short_name: "Dun Morogh", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 857, category: 116, group: 295, name: "Loch Modan", short_name: "Loch Modan", min_level: 8, max_level: 24, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 858, category: 116, group: 295, name: "Wetlands", short_name: "Wetlands", min_level: 18, max_level: 34, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 859, category: 116, group: 295, name: "Stranglethorn Vale", short_name: "Stranglethorn Vale", min_level: 28, max_level: 50, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 860, category: 116, group: 295, name: "Blasted Lands", short_name: "Blasted Lands", min_level: 43, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 861, category: 116, group: 295, name: "Swamp of Sorrows", short_name: "Swamp of Sorrows", min_level: 33, max_level: 50, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 862, category: 116, group: 295, name: "Redridge Mountains", short_name: "Redridge Mountains", min_level: 13, max_level: 30, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 863, category: 116, group: 295, name: "Burning Steppes", short_name: "Burning Steppes", min_level: 48, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 864, category: 116, group: 295, name: "Searing Gorge", short_name: "Searing Gorge", min_level: 43, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 865, category: 116, group: 295, name: "Badlands", short_name: "Badlands", min_level: 33, max_level: 50, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 866, category: 116, group: 295, name: "Arathi Highlands", short_name: "Arathi Highlands", min_level: 28, max_level: 44, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 867, category: 116, group: 295, name: "Hillsbrad Foothills", short_name: "Hillsbrad Foothills", min_level: 18, max_level: 34, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 868, category: 116, group: 295, name: "Hinterlands", short_name: "Hinterlands", min_level: 38, max_level: 54, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 869, category: 116, group: 295, name: "Western Plaguelands", short_name: "Western Plaguelands", min_level: 48, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 870, category: 116, group: 295, name: "Eastern Plaguelands", short_name: "Eastern Plaguelands", min_level: 53, max_level: 63, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 871, category: 116, group: 295, name: "Tirisfal Glades", short_name: "Tirisfal Glades", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 872, category: 116, group: 295, name: "Silverpine Forest", short_name: "Silverpine Forest", min_level: 8, max_level: 24, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 873, category: 116, group: 295, name: "Alterac Mountains", short_name: "Alterac Mountains", min_level: 28, max_level: 44, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 874, category: 116, group: 296, name: "Durotar", short_name: "Durotar", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 875, category: 116, group: 296, name: "Mulgore", short_name: "Mulgore", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 876, category: 116, group: 296, name: "The Barrens", short_name: "The Barrens", min_level: 8, max_level: 30, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 877, category: 116, group: 296, name: "Stonetalon Mountains", short_name: "Stonetalon Mountains", min_level: 13, max_level: 32, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 878, category: 116, group: 296, name: "Thousand Needles", short_name: "Thousand Needles", min_level: 23, max_level: 40, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 879, category: 116, group: 296, name: "Desolace", short_name: "Desolace", min_level: 28, max_level: 44, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 880, category: 116, group: 296, name: "Feralas", short_name: "Feralas", min_level: 38, max_level: 54, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 881, category: 116, group: 296, name: "Dustwallow Marsh", short_name: "Dustwallow Marsh", min_level: 33, max_level: 50, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 882, category: 116, group: 296, name: "Tanaris", short_name: "Tanaris", min_level: 38, max_level: 54, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 883, category: 116, group: 296, name: "Un'Goro Crater", short_name: "Un'Goro Crater", min_level: 45, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 884, category: 116, group: 296, name: "Silithus", short_name: "Silithus", min_level: 53, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 885, category: 116, group: 296, name: "Teldrassil", short_name: "Teldrassil", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 886, category: 116, group: 296, name: "Darkshore", short_name: "Darkshore", min_level: 8, max_level: 24, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 887, category: 116, group: 296, name: "Ashenvale", short_name: "Ashenvale", min_level: 18, max_level: 34, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 888, category: 116, group: 296, name: "Felwood", short_name: "Felwood", min_level: 46, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 889, category: 116, group: 296, name: "Azshara", short_name: "Azshara", min_level: 43, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 890, category: 116, group: 296, name: "Winterspring", short_name: "Winterspring", min_level: 53, max_level: 63, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 919, category: 118, group: 300, name: "Warsong Gulch", short_name: "Warsong Gulch", min_level: 10, max_level: 19, max_players: 10, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 920, category: 118, group: 300, name: "Warsong Gulch", short_name: "Warsong Gulch", min_level: 20, max_level: 29, max_players: 10, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 921, category: 118, group: 300, name: "Warsong Gulch", short_name: "Warsong Gulch", min_level: 30, max_level: 39, max_players: 10, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 922, category: 118, group: 300, name: "Warsong Gulch", short_name: "Warsong Gulch", min_level: 40, max_level: 49, max_players: 10, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 923, category: 118, group: 300, name: "Warsong Gulch", short_name: "Warsong Gulch", min_level: 50, max_level: 59, max_players: 10, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 924, category: 118, group: 300, name: "Warsong Gulch", short_name: "Warsong Gulch", min_level: 60, max_level: 60, max_players: 10, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 926, category: 118, group: 300, name: "Arathi Basin", short_name: "Arathi Basin", min_level: 20, max_level: 29, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 927, category: 118, group: 300, name: "Arathi Basin", short_name: "Arathi Basin", min_level: 30, max_level: 39, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 928, category: 118, group: 300, name: "Arathi Basin", short_name: "Arathi Basin", min_level: 40, max_level: 49, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 929, category: 118, group: 300, name: "Arathi Basin", short_name: "Arathi Basin", min_level: 50, max_level: 59, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 930, category: 118, group: 300, name: "Arathi Basin", short_name: "Arathi Basin", min_level: 60, max_level: 60, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 932, category: 118, group: 300, name: "Alterac Valley", short_name: "Alterac Valley", min_level: 51, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1064, category: 120, group: 0, name: "Custom", short_name: "Custom", min_level: 0, max_level: 0, max_players: 0, item_level: 0, order: 0, display_type: 5, difficulty: 0 },
    ActivityRow { id: 1603, category: 2, group: 285, name: "Stratholme (Service Gate)", short_name: "Stratholme (Service Gate)", min_level: 58, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1604, category: 114, group: 290, name: "Blackfathom Deeps", short_name: "Blackfathom Deeps", min_level: 25, max_level: 32, max_players: 10, item_level: 0, order: 0, display_type: 0, difficulty: 197 },
    ActivityRow { id: 1605, category: 114, group: 290, name: "Gnomeregan", short_name: "Gnomeregan", min_level: 40, max_level: 49, max_players: 10, item_level: 0, order: 0, display_type: 0, difficulty: 197 },
    ActivityRow { id: 1606, category: 114, group: 290, name: "Sunken Temple", short_name: "Sunken Temple", min_level: 50, max_level: 60, max_players: 20, item_level: 0, order: 0, display_type: 0, difficulty: 215 },
    ActivityRow { id: 1607, category: 2, group: 285, name: "Demon Fall Canyon", short_name: "Demon Fall Canyon", min_level: 60, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1608, category: 114, group: 290, name: "Storm Cliffs", short_name: "Storm Cliffs", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 1, display_type: 0, difficulty: 9 },
    ActivityRow { id: 1609, category: 114, group: 290, name: "The Tainted Scar", short_name: "The Tainted Scar", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 1, display_type: 0, difficulty: 9 },
    ActivityRow { id: 1610, category: 114, group: 290, name: "Nightmare Grove", short_name: "Nightmare Grove", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 3, display_type: 0, difficulty: 9 },
    ActivityRow { id: 1611, category: 114, group: 290, name: "The Crystal Vale", short_name: "The Crystal Vale", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 2, display_type: 0, difficulty: 185 },
    ActivityRow { id: 1612, category: 114, group: 290, name: "Onyxia's Lair", short_name: "Onyxia's Lair", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 1, display_type: 0, difficulty: 186 },
    ActivityRow { id: 1613, category: 114, group: 290, name: "Molten Core", short_name: "Molten Core", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 1, display_type: 0, difficulty: 226 },
    ActivityRow { id: 1614, category: 114, group: 290, name: "Ahn'Qiraj Temple", short_name: "Ahn'Qiraj Temple", min_level: 60, max_level: 60, max_players: 25, item_level: 0, order: 3, display_type: 0, difficulty: 186 },
    ActivityRow { id: 1615, category: 114, group: 290, name: "Ahn'Qiraj Ruins", short_name: "Ahn'Qiraj Ruins", min_level: 60, max_level: 60, max_players: 15, item_level: 0, order: 3, display_type: 0, difficulty: 185 },
    ActivityRow { id: 1693, category: 2, group: 285, name: "Karazhan Crypts", short_name: "Karazhan Crypts", min_level: 60, max_level: 60, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1710, category: 114, group: 290, name: "Scarlet Enclave", short_name: "Scarlet Enclave", min_level: 60, max_level: 60, max_players: 40, item_level: 0, order: 5, display_type: 0, difficulty: 215 },
    ActivityRow { id: 1981, category: 2, group: 285, name: "Excavation Site: Wetlands", short_name: "Excavation Site: Wetlands", min_level: 26, max_level: 33, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1982, category: 2, group: 285, name: "Ruins of Lordaeron", short_name: "Ruins of Lordaeron", min_level: 15, max_level: 22, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1983, category: 2, group: 285, name: "City of Dalaran", short_name: "City of Dalaran", min_level: 28, max_level: 35, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1984, category: 2, group: 285, name: "Hall of Thanes", short_name: "Hall of Thanes", min_level: 13, max_level: 20, max_players: 5, item_level: 0, order: 0, display_type: 1, difficulty: 1 },
    ActivityRow { id: 1989, category: 116, group: 295, name: "Riverglades", short_name: "Riverglades", min_level: 33, max_level: 54, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1990, category: 116, group: 428, name: "Zephras Isle", short_name: "Zephras Isle", min_level: 1, max_level: 14, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1991, category: 116, group: 296, name: "Mount Hyjal", short_name: "Hyjal", min_level: 55, max_level: 60, max_players: 0, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1992, category: 118, group: 300, name: "Darkspear Islands", short_name: "Darkspear Islands", min_level: 60, max_level: 60, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1995, category: 118, group: 300, name: "Darkspear Islands", short_name: "Darkspear Islands", min_level: 30, max_level: 39, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1996, category: 118, group: 300, name: "Darkspear Islands", short_name: "Darkspear Islands", min_level: 40, max_level: 49, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
    ActivityRow { id: 1997, category: 118, group: 300, name: "Darkspear Islands", short_name: "Darkspear Islands", min_level: 50, max_level: 59, max_players: 15, item_level: 0, order: 0, display_type: 4, difficulty: 0 },
];

static CATEGORIES: &[(i32, &str, i32)] = &[
    (2, "Dungeons", 1),
    (114, "Raids", 2),
    (116, "Quests & Zones", 3),
    (118, "Battlegrounds", 4),
    (120, "Custom", 5),
];

static GROUPS: &[(u32, i32, &str, i32)] = &[
    (285, 2, "Dungeons", 20),
    (290, 114, "Raids", 20),
    (295, 116, "Eastern Kingdoms", 15),
    (296, 116, "Kalimdor", 10),
    (300, 118, "Battlegrounds", 1),
    (428, 116, "Skywall", 13),
];

// INFERRED: categories other than Battlegrounds use the modeled PvE filter.
fn filters(category: i32) -> u32 {
    if category == 118 {
        LFG_FILTER_PVP
    } else {
        LFG_FILTER_PVE
    }
}

pub(super) fn category_info() -> std::collections::HashMap<i32, LfgCategoryInfo> {
    CATEGORIES
        .iter()
        .map(|&(id, name, order)| {
            (
                id,
                LfgCategoryInfo {
                    name: name.into(),
                    order,
                    separate_recommended: false,
                    prefer_current_area: false,
                    allow_cross_faction: false,
                    auto_choose_activity: false,
                    show_playstyle_dropdown: false,
                },
            )
        })
        .collect()
}

pub(super) fn groups() -> Vec<LfgActivityGroupInfo> {
    GROUPS
        .iter()
        .map(|&(id, cat, name, index)| lfg_activity_group(id, cat, name, index, filters(cat)))
        .collect()
}

pub(super) fn activities() -> Vec<LfgActivityInfo> {
    ACTIVITIES.iter().map(activity_info).collect()
}

fn activity_info(row: &ActivityRow) -> LfgActivityInfo {
    LfgActivityInfo {
        activity_id: row.id,
        group_id: row.group,
        category_id: row.category,
        full_name: row.name.into(),
        short_name: row.short_name.into(),
        min_level: row.min_level,
        max_level_suggestion: row.max_level,
        max_players: row.max_players,
        item_level: row.item_level,
        filters: filters(row.category),
        display_type: row.display_type,
        order_index: row.order,
        use_honor_level: false,
        difficulty_id: row.difficulty,
        allow_cross_faction: false,
        is_current_raid_activity: false,
        is_current_area: false,
        challenge_map_id: None,
    }
}
