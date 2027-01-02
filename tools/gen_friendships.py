"""Generate data/blizzard/friendships.tsv: the friendship factions with their ranks, and the Delves companions.

Retail and PTR have the same rows; another build that differs stops the generator. Forever is left out: no faction of build 70707 has a friendship, and it has no PlayerCompanionInfo rows.
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument
from gen_item_use import effect_build

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/friendships.tsv"
CLIENTS = ("retail", "ptr")
COMPANION_COLUMNS = (
    "ID",
    "DelvesSeasonID",
    "TraitTreeID",
    "FactionID",
    "CreatureDisplayInfoID",
    "UiModelSceneID",
    "PlayerDataElementCharacterID",
    "TraitNodeID_DPS",
    "TraitNodeID_Heal",
    "TraitSubTreeID_DPS",
    "TraitSubTreeID_Heal",
    "TraitSubTreeID_Tank",
    "FlavorNodeID",
    "Field_12_1_0_68209_001_lang",
    "UnlockDescription_lang",
)


def text(value):
    return value.replace("\r", "").replace("\n", "\\n").replace("\t", " ")


def friendship_lines(tables):
    friendships = tables.by_id("FriendshipReputation")
    ranks = {}
    for row in tables.rows("FriendshipRepReaction"):
        rank = (int(row["ReactionThreshold"]), int(row["OverrideColor"]), text(row["Reaction_lang"]))
        ranks.setdefault(int(row["FriendshipRepID"]), []).append(rank)
    for faction in sorted(tables.rows("Faction"), key=lambda row: int(row["ID"])):
        number = int(faction["FriendshipRepID"])
        if number not in friendships or number not in ranks:
            continue
        friend = friendships[number]
        names = (text(faction["Name_lang"]), text(faction["Description_lang"]), text(friend["Description_lang"]))
        yield ["friend", faction["ID"], friend["TextureFileID"], friend["Flags"], faction["ReputationMax_0"], *names]
        for rank in sorted(ranks[number]):
            yield ["rank", *rank]


def companion_lines(tables):
    for row in sorted(tables.rows("PlayerCompanionInfo"), key=lambda row: int(row["ID"])):
        yield ["companion", *(text(row[column]) for column in COMPANION_COLUMNS)]


def main():
    cache = cache_argument(__doc__)
    lines = [
        "# Friendships and Delves companions of https://wago.tools/db2",
        "# (Faction, FriendshipReputation, FriendshipRepReaction, PlayerCompanionInfo)",
        "# friend, faction, texture, flags, maximum, name, faction description, text",
        "# rank, threshold, color, name: a rank of the friend above it",
        "# companion, " + ", ".join(COMPANION_COLUMNS),
    ]
    found = []
    for client in CLIENTS:
        tables = Tables(client, cache, effect_build(client))
        found.append([*friendship_lines(tables), *companion_lines(tables)])
        lines += [f"# {client} {tables.build} {name} sha256 {digest}" for name, digest in sorted(tables.used.items())]
    if found[0] != found[1]:
        raise SystemExit("Retail and PTR differ: the table needs a client column")
    lines += ["\t".join(map(str, row)) for row in found[0]]
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
