#!/usr/bin/env python3
"""Write data/blizzard/base_mana/<client>.rs: the base mana of each class by level.

Usage: python3 tools/gen_base_mana.py CACHE_DIR [CLIENT...]

The source is a game table of the client from https://wago.tools. CACHE_DIR keeps the downloaded
files as <client>-<table>.txt. Each file has rows `(class ID, &[level 1, level 2, ...])`, sorted by
class ID; a class without mana has no row. provenance.json has the build, the file and its SHA-256.
Era and Anniversary use the file of Forever (INFERRED).
"""

import argparse
import hashlib
import json
import urllib.request
from pathlib import Path

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/base_mana"
URL = "https://wago.tools/api/casc/{file}?version={build}"
BASE_MP, BY_CLASS = ("BaseMp", 1391664), ("OCTBaseMPByClass", 4049853)
# Build, table and FileDataID. VERIFIED (clean room answer 323, E): Mists reads the second table.
CLIENTS = {
    "retail": ("12.1.5.70575", *BASE_MP),
    "ptr": ("12.1.7.70493", *BASE_MP),
    "wowforever": ("1.60.1.71619", *BASE_MP),
    "mists": ("5.5.4.70268", *BY_CLASS),
    "wrath": ("3.4.3.54261", *BY_CLASS),
}
# What the hashes do not show; it goes into provenance.json.
NOTES = {
    "wowforever": {
        "also_used_by": "era, anniversary",
        "also_used_by_label": "INFERRED",
        "also_used_by_evidence": "The Wrath table is equal at each level from 11 to 60 for the 7 classes "
        "with mana. At level 1 https://warcraft.wiki.gg/wiki/Base_mana agrees with this table for the "
        "6 classes it lists: Druid, Mage, Paladin, Priest, Shaman, Warlock. The file 1391664 of Era "
        "1.15.9.70003 has other values (Paladin 2420 at level 60, 1512 in this table and in Wrath).",
    },
}
# ChrClasses.ID by the name of the column; the tables have different orders.
CLASS_IDS = {
    name: number
    for number, name in enumerate(
        "Warrior,Paladin,Hunter,Rogue,Priest,Death Knight,Shaman,Mage,Warlock,Monk,Druid,"
        "Demon Hunter,Evoker".split(","),
        start=1,
    )
}
NOT_PLAYER_CLASSES = {"Adventurer", "Traveler"}


def class_rows(text):
    """`(class ID, values from level 1)`, sorted, without the classes that have no mana."""
    header, *lines = (line.split("\t") for line in text.splitlines() if line)
    levels = [int(line[0]) for line in lines]
    if levels != list(range(1, len(lines) + 1)):
        raise ValueError("the levels are not 1, 2, 3 and so on")
    rows = []
    for place, name in enumerate(header[1:], start=1):
        if name in NOT_PLAYER_CLASSES:
            continue
        if name not in CLASS_IDS:
            raise ValueError(f"unknown class: {name}")
        values = [whole(line[place]) for line in lines]
        if any(values):
            rows.append((CLASS_IDS[name], values))
    return sorted(rows)


def whole(text):
    value = float(text)
    if not value.is_integer():
        raise ValueError(f"not a whole number: {text}")
    return int(value)


def rust_text(rows):
    lines = (f"    ({number}, &{values}),\n" for number, values in rows)
    return f"&[\n{''.join(lines)}]\n"


def fetched(url, path):
    """The bytes of `path`, which keeps the file of `url`."""
    if not path.exists():
        request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim"})
        with urllib.request.urlopen(request, timeout=600) as answer:
            path.write_bytes(answer.read())
    return path.read_bytes()


def source(client, cache):
    """The bytes of the game table and where they come from."""
    build, table, file = CLIENTS[client]
    url = URL.format(file=file, build=build)
    data = fetched(url, Path(cache) / f"{client}-{table}.txt")
    return data, {
        "build": build,
        "table": table,
        "FileDataID": file,
        "url": url,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def write_client(client, cache):
    """Write the file of a client. Returns its provenance."""
    data, origin = source(client, cache)
    rows = class_rows(data.decode("utf-8"))
    (OUTPUT / f"{client}.rs").write_text(rust_text(rows))
    print(client, len(rows), "classes,", len(rows[0][1]), "levels")
    return origin


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("cache", metavar="CACHE_DIR")
    parser.add_argument("clients", metavar="CLIENT", nargs="*", help=", ".join(CLIENTS))
    args = parser.parse_args()
    if unknown := set(args.clients) - set(CLIENTS):
        parser.error(f"unknown client: {', '.join(sorted(unknown))}")
    OUTPUT.mkdir(exist_ok=True)
    path = OUTPUT / "provenance.json"
    provenance = json.loads(path.read_text()) if path.exists() else {}
    for client in args.clients or CLIENTS:
        provenance[client] = write_client(client, args.cache) | NOTES.get(client, {})
    path.write_text(json.dumps(provenance, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
