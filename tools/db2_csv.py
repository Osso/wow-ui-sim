#!/usr/bin/env python3
"""Write the rows of a WDC5 file as CSV, with the column names of its WoWDBDefs layout.

Usage: db2_csv.py FILE.db2 TABLE.dbd OUT.csv

Prints a JSON line: layout, rows, encrypted sections without a key. Files with an offset map or an unknown layout are refused.
"""
import csv
import json
import re
import struct
import sys
from pathlib import Path

HEAD = "<9I2H7I"


def layout_columns(text, layout):
    """[(name, type, bits, unsigned, count, flags)] of the block that names LAYOUT."""
    first, *blocks = re.split(r"\n\s*\n", text.replace("\r", "").strip())
    types = dict(reversed(m) for m in re.findall(r"(?m)^(\w+)(?:<[^>]*>)? (\w+)", first))
    for block in blocks:
        lines = block.splitlines()
        hashes = {h.strip() for line in lines if line.startswith("LAYOUT") for h in line[6:].split(",")}
        if layout not in hashes:
            continue
        columns = []
        for line in lines:
            match = re.fullmatch(r"(?:\$([\w,]+)\$)?(\w+)(?:<(u?)(\d+)>)?(?:\[(\d+)\])?(?:\s*//.*)?", line.strip())
            if not match or line.startswith(("LAYOUT", "BUILD", "COMMENT")):
                continue
            flags, name, unsigned, bits, count = match.groups()
            columns.append((name, types[name], int(bits or 32), bool(unsigned), int(count or 1), (flags or "").split(",")))
        return columns
    raise SystemExit(f"layout {layout} is not in the definition")


def signed(value, bits):
    return value - (1 << bits) if value >> (bits - 1) & 1 else value


class Table:
    def __init__(self, data, columns_of):
        if data[:4] != b"WDC5":
            raise SystemExit("not a WDC5 file")
        head = struct.unpack_from(HEAD, data, 136)
        self.data, self.total, self.size = data, head[0], head[2]
        self.layout, self.flags = f"{head[5]:08X}", head[9]
        storage_size, common_size, pallet_size, sections = head[14:18]
        if self.flags & 1:
            raise SystemExit("offset map files are not supported")
        self.columns = columns_of(self.layout)
        at = 136 + struct.calcsize(HEAD)
        self.sections = [struct.unpack_from("<Q8I", data, at + 40 * i) for i in range(sections)]
        at += 40 * sections + 4 * head[11]
        self.storage = [struct.unpack_from("<2H5I", data, at + 24 * i) for i in range(storage_size // 24)]
        at += storage_size
        self.pallet = data[at:at + pallet_size]
        self.common = data[at + pallet_size:at + pallet_size + common_size]
        self.locked = 0

    def raw_values(self, word, row_id, index, bits, count):
        """Unsigned numbers of a field with their width."""
        offset, size, extra, kind, a, b, c = self.storage[index]
        raw = word >> offset & ((1 << size) - 1)
        if kind == 0:
            return [(raw >> bits * i & ((1 << bits) - 1), bits) for i in range(count)]
        if kind in (1, 5):
            return [(signed(raw, size) & 0xFFFFFFFF if kind == 5 else raw, 32)]
        start = sum(s[2] for s in self.storage[:index] if (s[3] == 2) == (kind == 2))
        if kind == 2:
            rows = dict(struct.unpack_from("<2I", self.common, start + 8 * i) for i in range(extra // 8))
            return [(rows.get(row_id, a), 32)]
        number = c if kind == 4 else 1
        return [(struct.unpack_from("<I", self.pallet, start + 4 * (raw * number + i))[0], 32) for i in range(number)]

    def convert(self, value, width, kind, bits, unsigned, place, texts):
        if kind == "float":
            return repr(struct.unpack("<f", struct.pack("<I", value))[0])
        if kind in ("string", "locstring"):
            start = place + value - self.total * self.size
            return texts[start:texts.index(b"\0", start)].decode() if value else ""
        if unsigned:
            return value & ((1 << bits) - 1)
        return signed(value & ((1 << bits) - 1), bits)

    def rows(self):
        texts = b"".join(self.data[s[1] + s[2] * self.size:][:s[3]] for s in self.sections)
        before = 0
        for key, start, records, text_size, _, ids_size, relation_size, _, copies in self.sections:
            body = self.data[start:start + records * self.size]
            at = start + records * self.size + text_size
            ids = struct.unpack_from(f"<{ids_size // 4}I", self.data, at)
            copied = [struct.unpack_from("<2I", self.data, at + ids_size + 8 * i) for i in range(copies)]
            at += ids_size + 8 * copies
            if key and records and not any(body):
                self.locked += records
                before += records
                continue
            relation = {}
            if relation_size:
                number = struct.unpack_from("<I", self.data, at)[0]
                relation = {r: f for f, r in (struct.unpack_from("<2I", self.data, at + 12 + 8 * i) for i in range(number))}
            found = {}
            for index in range(records):
                word = int.from_bytes(body[index * self.size:(index + 1) * self.size], "little")
                row_id, row = self.row(word, ids[index] if ids else None, relation.get(index, 0), before + index, texts)
                found[row_id] = row
            for new, old in copied:
                found[new] = {**found[old], "ID": new}
            yield from found.values()
            before += records

    def row(self, word, row_id, foreign, place, texts):
        row, index = {}, 0
        for name, kind, bits, unsigned, count, flags in self.columns:
            if "noninline" in flags:
                row[name] = row_id if "id" in flags else foreign
                continue
            width = 32 if kind in ("float", "string", "locstring") else bits
            offset = self.storage[index][0] // 8
            values = [self.convert(v, w, kind, bits, unsigned, place * self.size + offset + i * width // 8, texts)
                      for i, (v, w) in enumerate(self.raw_values(word, row_id, index, width, count))]
            index += 1
            if "id" in flags:
                row_id = values[0]
            if count == 1:
                row[name] = values[0]
            else:
                row.update({f"{name}_{i}": v for i, v in enumerate(values)})
        return row_id, row


def main():
    if len(sys.argv) != 4 or sys.argv[1] in ("-h", "--help"):
        print(__doc__)
        return 0 if sys.argv[1:] in (["-h"], ["--help"]) else 2
    source, definition, out = map(Path, sys.argv[1:])
    text = definition.read_text(encoding="utf-8")
    table = Table(source.read_bytes(), lambda layout: layout_columns(text, layout))
    rows = sorted(table.rows(), key=lambda row: row["ID"])
    names = [n if c == 1 else f"{n}_{i}" for n, _, _, _, c, _ in table.columns for i in range(c)]
    with out.open("w", encoding="utf-8", newline="") as target:
        writer = csv.DictWriter(target, names, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    print(json.dumps({"layout": table.layout, "rows": len(rows), "locked": table.locked}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
