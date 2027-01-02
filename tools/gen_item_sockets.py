#!/usr/bin/env python3
"""Write the socket types of the items: `crates/sim-data-profile/data/blizzard/item_sockets_<name>.bin`.

Usage: gen_item_sockets.py {retail,mists,wrath} --cache DIR [--out DIR]

Only items with a socket are in a file, sorted by ID: the ID as u32, little endian, and the three socket types of
`ItemSparse` as bytes. Retail and PTR share one file, because an item that both clients have has the same sockets in
both; the program checks this. Era, Anniversary and Forever have no item with a socket, so they have no file.

`crates/sim-data-profile/src/item_socket_table.rs` reads it.
"""

import argparse
import hashlib
import json
import struct
from pathlib import Path

from classic_db2 import Tables
from gen_item_values import DATA, VALUE_BUILDS

SOCKETS = struct.Struct("<I3B")
FILES = {"retail": ("retail", "ptr"), "mists": ("mists",), "wrath": ("wrath",)}


def socket_types(rows):
    """The socket types of each item, also of an item without a socket."""
    return {int(row["ID"]): tuple(int(row[f"SocketType_{place}"]) for place in range(3)) for row in rows}


def merged(clients):
    """One list for clients that agree on each item that they share."""
    types = {}
    for client in clients:
        for item, sockets in client.items():
            if types.setdefault(item, sockets) != sockets:
                raise ValueError(f"item {item}: {types[item]} and {sockets}")
    return {item: sockets for item, sockets in sorted(types.items()) if any(sockets)}


def provenance(tables, data, count):
    return {
        "builds": {table.client: table.build for table in tables},
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_item_sockets.py",
        "csv_sha256": {table.client: dict(sorted(table.used.items())) for table in tables},
        "entries": count,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("name", choices=sorted(FILES))
    parser.add_argument("--cache", required=True)
    parser.add_argument("--out", type=Path, default=DATA)
    options = parser.parse_args()
    tables = [Tables(client, options.cache, VALUE_BUILDS[client]) for client in FILES[options.name]]
    types = merged([socket_types(table.rows("ItemSparse")) for table in tables])
    data = b"".join(SOCKETS.pack(item, *sockets) for item, sockets in types.items())
    (options.out / f"item_sockets_{options.name}.bin").write_bytes(data)
    text = json.dumps(provenance(tables, data, len(types)), indent=2) + "\n"
    (options.out / f"item_sockets_{options.name}.provenance.json").write_text(text)


if __name__ == "__main__":
    main()
