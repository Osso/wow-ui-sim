"""Generate data/blizzard/creature_displays/<client>.bin from CreatureDisplayInfo.

One bit for each display ID, set for an ID of the client; bit 0 of byte 0 is ID 0.
`C_CharacterCreation.CreateAuxModel` gives nil for the other IDs.
"""

import argparse
import json
from pathlib import Path

from classic_db2 import Tables

FOLDER = Path(__file__).resolve().parent.parent / "data/blizzard/creature_displays"
CLIENTS = ("ptr", "retail", "wowforever")


def write_client(client, cache):
    tables = Tables(client, cache)
    displays = [int(row["ID"]) for row in tables.rows("CreatureDisplayInfo")]
    bits = bytearray(max(displays) // 8 + 1)
    for display in displays:
        bits[display // 8] |= 1 << display % 8
    (FOLDER / f"{client}.bin").write_bytes(bits)
    sources = {f"{name} sha256": digest for name, digest in tables.used.items()}
    return {"build": tables.build, "displays": len(displays), **sources}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cache", type=Path, required=True, help="folder for the downloaded CSV exports")
    cache = parser.parse_args().cache
    FOLDER.mkdir(parents=True, exist_ok=True)
    provenance = {client: write_client(client, cache) for client in CLIENTS}
    (FOLDER / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    main()
