#!/usr/bin/env python3
"""Generate the name rows of character creation from a NameGen DB2 file.

Reads NameGen (FDID 1122117, WDC5) and writes `character-names.json`: under "first" (name type 0)
and "surnames" (name type 1) race ID to the names for male and female, in record order. Extract
the file with `wow-cli casc extract-fdid 1122117 NameGen.db2`.
"""

import argparse
import hashlib
import json
from pathlib import Path
import struct

FDID = 1122117
HEADER = "<9I2H7I"
HEADER_AT = 136
LAYOUTS = {0x3CA45193, 0x584300FA}
PALLET = 3
SIGNED = 5


def field_storage(data, at, size):
    return [struct.unpack_from("<2H5I", data, at + 24 * i) for i in range(size // 24)]


def field_values(record, storage, pallets):
    values, pallet_at = [], 0
    word = int.from_bytes(record, "little")
    for offset, bits, extra, kind, *_ in storage:
        value = word >> offset & ((1 << bits) - 1)
        if kind == PALLET:
            value = struct.unpack_from("<I", pallets, pallet_at + 4 * value)[0]
            pallet_at += extra
        elif kind == SIGNED and value >> (bits - 1):
            value -= 1 << bits
        values.append(value)
    return values


def decode(data):
    """Rows of (ID, name, race, sex, name type); a layout without a type has first names only."""
    head = struct.unpack_from(HEADER, data, HEADER_AT)
    count, fields, size = head[:3]
    storage_size, common, pallet_size, sections = head[14:18]
    if data[:4] != b"WDC5" or head[5] not in LAYOUTS or common or sections != 1:
        raise ValueError("not a NameGen file of a known layout")
    at = HEADER_AT + struct.calcsize(HEADER)
    section = struct.unpack_from("<Q8I", data, at)
    _, start, records, text_size, _, ids_size, _, _, copies = section
    at += 40 + 4 * fields
    storage = field_storage(data, at, storage_size)
    pallets = data[at + storage_size : at + storage_size + pallet_size]
    text_at = start + records * size
    ids_at = text_at + text_size
    ids = struct.unpack_from(f"<{records}I", data, ids_at)
    rows = {}
    for index in range(count):
        record_at = start + index * size
        text, race, sex, *kind = field_values(data[record_at : record_at + size], storage, pallets)
        name_at = record_at + text
        name = data[name_at : data.index(b"\0", name_at)].decode()
        rows[ids[index]] = (name, race, sex, kind[0] if kind else 0)
    for index in range(copies):
        new, source = struct.unpack_from("<2I", data, ids_at + ids_size + 8 * index)
        rows[new] = rows[source]
    return rows


def names_of_type(rows, wanted):
    names = {}
    for name, race, sex, kind in rows.values():
        if kind == wanted:
            names.setdefault(race, [[], []])[sex].append(name)
    return dict(sorted(names.items()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("db2", type=Path, help="extracted NameGen.db2")
    parser.add_argument("output", type=Path, help="character-names.json to write")
    args = parser.parse_args()
    data = args.db2.read_bytes()
    rows = decode(data)
    names = {"first": names_of_type(rows, 0), "surnames": names_of_type(rows, 1)}
    text = json.dumps(names, ensure_ascii=False, separators=(",", ":"))
    args.output.write_text(text + "\n", encoding="utf-8")
    print(f"FDID {FDID} sha256 {hashlib.sha256(data).hexdigest()} rows {len(rows)}")


if __name__ == "__main__":
    main()
