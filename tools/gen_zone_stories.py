"""Generate data/blizzard/zone_stories.tsv: the story achievement and story map of each zone.

Retail and PTR have the same rows; the table of Forever is empty. A zone has one row for each
faction: 2 is the Alliance and 3 is the Horde.
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/zone_stories.tsv"
COLUMNS = ("PlayerUIMapID", "PlayerFactionGroupID", "DisplayAchievementID", "DisplayUIMapID")


def main():
    tables = Tables("retail", cache_argument(__doc__))
    stories = {tuple(int(row[column]) for column in COLUMNS) for row in tables.rows("ZoneStory")}
    lines = tables.header("Zone stories: map, faction, achievement, story map")
    lines += ["\t".join(map(str, story)) for story in sorted(stories)]
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
